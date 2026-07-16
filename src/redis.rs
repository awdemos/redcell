use crate::config::RedisConfig;
use crate::error::{AppError, AppResult};
use async_trait::async_trait;
use redis::aio::ConnectionManager;
use std::fmt::{self, Debug, Formatter};
use tower_sessions::session::{Id, Record};
use tower_sessions::session_store;
use tower_sessions::SessionStore;

#[derive(Clone)]
pub struct RedisClient {
    pub client: redis::Client,
    pub conn: ConnectionManager,
}

impl Debug for RedisClient {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("RedisClient")
            .field("client", &"redis::Client")
            .finish()
    }
}

impl RedisClient {
    pub async fn new(config: &RedisConfig) -> AppResult<Self> {
        let client = redis::Client::open(config.url.as_str())
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
        let conn = ConnectionManager::new(client.clone())
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
        Ok(Self { client, conn })
    }

    pub async fn check_rate_limit(
        &mut self,
        key: &str,
        window_seconds: u64,
        limit: u64,
    ) -> AppResult<RateLimitStatus> {
        let script = redis::Script::new(
            r#"
            local key = KEYS[1]
            local limit = tonumber(ARGV[1])
            local window = tonumber(ARGV[2])
            local current = tonumber(redis.call('GET', key) or '0')
            if current >= limit then
                local ttl = redis.call('TTL', key)
                return {-1, ttl}
            end
            local new = redis.call('INCR', key)
            if new == 1 then
                redis.call('EXPIRE', key, window)
            end
            local ttl = redis.call('TTL', key)
            return {new, ttl}
            "#,
        );

        let result: (i64, i64) = script
            .key(key)
            .arg(limit)
            .arg(window_seconds)
            .invoke_async(&mut self.conn)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;

        if result.0 < 0 {
            Ok(RateLimitStatus::Exceeded {
                retry_after: result.1.max(1) as u64,
            })
        } else {
            Ok(RateLimitStatus::Allowed {
                remaining: (limit as i64 - result.0).max(0) as u64,
                reset_after: result.1.max(1) as u64,
            })
        }
    }
}

#[derive(Debug, Clone)]
pub enum RateLimitStatus {
    Allowed { remaining: u64, reset_after: u64 },
    Exceeded { retry_after: u64 },
}

#[derive(Clone, Debug)]
pub struct RedisSessionStore {
    client: RedisClient,
}

impl RedisSessionStore {
    pub fn new(client: RedisClient) -> Self {
        Self { client }
    }

    fn session_key(&self, id: &Id) -> String {
        format!("redcell:session:{}", id)
    }
}

#[async_trait]
impl SessionStore for RedisSessionStore {
    async fn save(&self, record: &Record) -> session_store::Result<()> {
        let mut conn = self.client.conn.clone();
        let key = self.session_key(&record.id);
        let value = serde_json::to_vec(record)
            .map_err(|e| session_store::Error::Encode(e.to_string()))?;
        redis::cmd("SETEX")
            .arg(&key)
            .arg(record.expiry_date.unix_timestamp())
            .arg(&value)
            .query_async::<()>(&mut conn)
            .await
            .map_err(|e| session_store::Error::Backend(e.to_string()))
    }

    async fn load(&self, session_id: &Id) -> session_store::Result<Option<Record>> {
        let mut conn = self.client.conn.clone();
        let key = self.session_key(session_id);
        let value: Option<Vec<u8>> = redis::cmd("GET")
            .arg(&key)
            .query_async(&mut conn)
            .await
            .map_err(|e| session_store::Error::Backend(e.to_string()))?;
        match value {
            Some(bytes) => {
                let record: Record = serde_json::from_slice(&bytes)
                    .map_err(|e| session_store::Error::Decode(e.to_string()))?;
                Ok(Some(record))
            }
            None => Ok(None),
        }
    }

    async fn delete(&self, session_id: &Id) -> session_store::Result<()> {
        let mut conn = self.client.conn.clone();
        let key = self.session_key(session_id);
        redis::cmd("DEL")
            .arg(&key)
            .query_async::<()>(&mut conn)
            .await
            .map_err(|e| session_store::Error::Backend(e.to_string()))
    }
}
