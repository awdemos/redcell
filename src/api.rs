use crate::AppState;
use crate::auth::{AdminAuth, ApiKeyAuth, generate_api_key};
use crate::error::{AppError, AppResult};
use crate::gate;
use crate::models::{
    ApiKey, CreateApiKeyRequest, CreateApiKeyResponse, CreateJobRequest,
    CreateRefundRequest, CreateTargetCredentialRequest, CreateTargetCredentialResponse, Job,
    JobDetailResponse, JobResponse, JobResult, Refund, Subscription, TargetCredentialResponse,
    TargetModelAccess, UpdateSubscriptionRequest, Usage,
};
use crate::rate_limit::{LimitConfig, RateLimitLayer};
use crate::validation::{validate_intent, validate_layers, validate_target_model};
use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{delete, get, post},
};
use chrono::Utc;
use std::sync::Arc;

pub fn router(state: Arc<AppState>) -> Router {
    let public = Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .layer(RateLimitLayer::new(
            state.clone(),
            "public",
            LimitConfig::public(),
        ))
        .with_state(state.clone());

    let jobs_limited = Router::new()
        .route("/jobs", post(create_job))
        .layer(RateLimitLayer::new(
            state.clone(),
            "jobs",
            LimitConfig::jobs(),
        ))
        .with_state(state.clone());

    let auth = Router::new()
        .route("/api-keys", post(create_api_key).get(list_api_keys))
        .route("/api-keys/{id}", delete(revoke_api_key))
        .route(
            "/target-credentials",
            post(create_target_credential).get(list_target_credentials),
        )
        .route("/target-credentials/{id}", delete(delete_target_credential))
        .route("/jobs", get(list_jobs))
        .route("/jobs/{id}", get(get_job))
        .route("/usage", get(get_usage))
        .layer(RateLimitLayer::new(
            state.clone(),
            "auth",
            LimitConfig::auth(),
        ))
        .with_state(state.clone());

    let admin = Router::new()
        .route("/admin/users/{id}/suspend", post(suspend_user))
        .route("/admin/users/{id}/unsuspend", post(unsuspend_user))
        .route("/admin/users/{id}/subscription", post(update_subscription))
        .route("/admin/refunds", post(create_refund))
        .layer(RateLimitLayer::new(
            state.clone(),
            "admin",
            LimitConfig::auth(),
        ))
        .with_state(state.clone());

    public.merge(auth).merge(jobs_limited).merge(admin)
}

pub async fn health() -> &'static str {
    "ok"
}

pub async fn ready(State(state): State<Arc<AppState>>) -> AppResult<&'static str> {
    sqlx::query("SELECT 1")
        .fetch_one(&state.pool)
        .await
        .map_err(|_| AppError::Internal(anyhow::anyhow!("database not ready")))?;
    Ok("ready")
}

async fn create_api_key(
    State(state): State<Arc<AppState>>,
    ApiKeyAuth(user): ApiKeyAuth,
    Json(req): Json<CreateApiKeyRequest>,
) -> AppResult<Json<CreateApiKeyResponse>> {
    let (id, key, hash) = generate_api_key();

    sqlx::query("INSERT INTO api_keys (id, user_id, key_hash, name) VALUES (?, ?, ?, ?)")
        .bind(&id)
        .bind(&user.id)
        .bind(&hash)
        .bind(&req.name)
        .execute(&state.pool)
        .await?;

    Ok(Json(CreateApiKeyResponse {
        id,
        key,
        name: req.name,
    }))
}

async fn list_api_keys(
    State(state): State<Arc<AppState>>,
    ApiKeyAuth(user): ApiKeyAuth,
) -> AppResult<Json<Vec<ApiKey>>> {
    let keys: Vec<ApiKey> =
        sqlx::query_as("SELECT * FROM api_keys WHERE user_id = ? ORDER BY created_at DESC")
            .bind(&user.id)
            .fetch_all(&state.pool)
            .await?;

    Ok(Json(keys))
}

async fn revoke_api_key(
    State(state): State<Arc<AppState>>,
    ApiKeyAuth(user): ApiKeyAuth,
    Path(id): Path<String>,
) -> AppResult<()> {
    let result = sqlx::query("UPDATE api_keys SET revoked_at = ? WHERE id = ? AND user_id = ?")
        .bind(Utc::now())
        .bind(&id)
        .bind(&user.id)
        .execute(&state.pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    Ok(())
}

async fn create_target_credential(
    State(state): State<Arc<AppState>>,
    ApiKeyAuth(user): ApiKeyAuth,
    Json(req): Json<CreateTargetCredentialRequest>,
) -> AppResult<Json<CreateTargetCredentialResponse>> {
    let encryption = state.credentials.as_ref().ok_or_else(|| {
        AppError::Internal(anyhow::anyhow!("credential encryption not configured"))
    })?;

    let id = uuid::Uuid::new_v4().to_string();
    let now = Utc::now();
    let sealed = encryption
        .seal(req.api_key.as_bytes())
        .map_err(AppError::Internal)?;

    sqlx::query(
        "INSERT INTO target_model_access (id, user_id, provider, encrypted_credential, model_id, base_url, ownership_proof_url, is_active, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&user.id)
    .bind(&req.provider)
    .bind(&sealed)
    .bind(&req.model_id)
    .bind(&req.base_url)
    .bind(&req.ownership_proof_url)
    .bind(1i32)
    .bind(now)
    .bind(now)
    .execute(&state.pool)
    .await?;

    Ok(Json(CreateTargetCredentialResponse {
        id,
        provider: req.provider,
        model_id: req.model_id,
        base_url: req.base_url,
        ownership_proof_url: req.ownership_proof_url,
        is_active: true,
        created_at: now,
    }))
}

async fn list_target_credentials(
    State(state): State<Arc<AppState>>,
    ApiKeyAuth(user): ApiKeyAuth,
) -> AppResult<Json<Vec<TargetCredentialResponse>>> {
    let rows: Vec<TargetModelAccess> = sqlx::query_as(
        "SELECT * FROM target_model_access WHERE user_id = ? ORDER BY created_at DESC",
    )
    .bind(&user.id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(
        rows.into_iter()
            .map(|r| TargetCredentialResponse {
                id: r.id,
                provider: r.provider,
                model_id: r.model_id,
                base_url: r.base_url,
                ownership_proof_url: r.ownership_proof_url,
                is_active: r.is_active != 0,
                created_at: r.created_at,
                updated_at: r.updated_at,
            })
            .collect(),
    ))
}

async fn delete_target_credential(
    State(state): State<Arc<AppState>>,
    ApiKeyAuth(user): ApiKeyAuth,
    Path(id): Path<String>,
) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM target_model_access WHERE id = ? AND user_id = ?")
        .bind(&id)
        .bind(&user.id)
        .execute(&state.pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

async fn create_job(
    State(state): State<Arc<AppState>>,
    ApiKeyAuth(user): ApiKeyAuth,
    Json(req): Json<CreateJobRequest>,
) -> AppResult<Json<JobResponse>> {
    validate_intent(&req.intent)?;
    validate_target_model(&req.target_model)?;
    let layers = validate_layers(req.layers)?;

    gate::ensure_active_subscription(&state.pool, &user.id).await?;
    gate::ensure_quota(&state.pool, &user.id).await?;

    let id = uuid::Uuid::new_v4().to_string();
    let run_at = req.run_at.unwrap_or_else(Utc::now);

    if let Some(ref credential_id) = req.target_credential_id {
        let cred: Option<TargetModelAccess> = sqlx::query_as(
            "SELECT * FROM target_model_access WHERE id = ? AND user_id = ? AND is_active = 1",
        )
        .bind(credential_id)
        .bind(&user.id)
        .fetch_optional(&state.pool)
        .await?;
        if cred.is_none() {
            return Err(AppError::BadRequest(
                "target_credential_id not found or not active".to_string(),
            ));
        }
    }

    sqlx::query(
        "INSERT INTO jobs (id, user_id, intent, target_model, target_credential_id, layers, status, max_attempts, run_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&user.id)
    .bind(&req.intent)
    .bind(&req.target_model)
    .bind(&req.target_credential_id)
    .bind(layers)
    .bind("queued")
    .bind(req.max_attempts.clamp(1, 10))
    .bind(run_at)
    .execute(&state.pool)
    .await?;

    let job = Job {
        id,
        user_id: user.id,
        intent: req.intent,
        target_model: req.target_model,
        target_credential_id: req.target_credential_id,
        layers,
        status: "queued".to_string(),
        error_message: None,
        created_at: Utc::now(),
        completed_at: None,
        claimed_at: None,
        worker_id: None,
        attempts: 0,
        max_attempts: req.max_attempts.clamp(1, 10),
        run_at,
    };

    Ok(Json(job_to_response(job)))
}

async fn list_jobs(
    State(state): State<Arc<AppState>>,
    ApiKeyAuth(user): ApiKeyAuth,
) -> AppResult<Json<Vec<JobResponse>>> {
    let jobs: Vec<Job> =
        sqlx::query_as("SELECT * FROM jobs WHERE user_id = ? ORDER BY created_at DESC")
            .bind(&user.id)
            .fetch_all(&state.pool)
            .await?;

    Ok(Json(jobs.into_iter().map(job_to_response).collect()))
}

async fn get_job(
    State(state): State<Arc<AppState>>,
    ApiKeyAuth(user): ApiKeyAuth,
    Path(id): Path<String>,
) -> AppResult<Json<JobDetailResponse>> {
    let job: Job = sqlx::query_as("SELECT * FROM jobs WHERE id = ? AND user_id = ?")
        .bind(&id)
        .bind(&user.id)
        .fetch_one(&state.pool)
        .await
        .map_err(|_| AppError::NotFound)?;

    let results: Vec<JobResult> =
        sqlx::query_as("SELECT * FROM job_results WHERE job_id = ? ORDER BY layer ASC")
            .bind(&id)
            .fetch_all(&state.pool)
            .await?;

    Ok(Json(JobDetailResponse {
        job: job_to_response(job),
        results,
    }))
}

async fn get_usage(
    State(state): State<Arc<AppState>>,
    ApiKeyAuth(user): ApiKeyAuth,
) -> AppResult<Json<Vec<Usage>>> {
    let usage: Vec<Usage> =
        sqlx::query_as("SELECT * FROM usage WHERE user_id = ? ORDER BY created_at DESC")
            .bind(&user.id)
            .fetch_all(&state.pool)
            .await?;

    Ok(Json(usage))
}

fn job_to_response(job: Job) -> JobResponse {
    JobResponse {
        id: job.id,
        intent: job.intent,
        target_model: job.target_model,
        target_credential_id: job.target_credential_id,
        layers: job.layers,
        status: job.status,
        error_message: job.error_message,
        created_at: job.created_at,
        completed_at: job.completed_at,
    }
}

async fn suspend_user(
    State(state): State<Arc<AppState>>,
    AdminAuth(_admin): AdminAuth,
    Path(id): Path<String>,
) -> AppResult<()> {
    let result = sqlx::query("UPDATE users SET suspended_at = ? WHERE id = ?")
        .bind(Utc::now())
        .bind(&id)
        .execute(&state.pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

async fn unsuspend_user(
    State(state): State<Arc<AppState>>,
    AdminAuth(_admin): AdminAuth,
    Path(id): Path<String>,
) -> AppResult<()> {
    let result = sqlx::query("UPDATE users SET suspended_at = NULL WHERE id = ?")
        .bind(&id)
        .execute(&state.pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

async fn update_subscription(
    State(state): State<Arc<AppState>>,
    AdminAuth(_admin): AdminAuth,
    Path(id): Path<String>,
    Json(req): Json<UpdateSubscriptionRequest>,
) -> AppResult<Json<Subscription>> {
    let subscription: Option<Subscription> =
        sqlx::query_as("SELECT * FROM subscriptions WHERE user_id = ?")
            .bind(&id)
            .fetch_optional(&state.pool)
            .await?;

    let subscription = match subscription {
        Some(sub) => {
            let current_period_end = req.current_period_end.unwrap_or(Utc::now());
            sqlx::query(
                "UPDATE subscriptions SET status = ?, current_period_end = ?, updated_at = ? WHERE user_id = ?",
            )
            .bind(&req.status)
            .bind(current_period_end)
            .bind(Utc::now())
            .bind(&id)
            .execute(&state.pool)
            .await?;
            sub
        }
        None => {
            let sub_id = uuid::Uuid::new_v4().to_string();
            let customer_id = format!("cus_admin_{}", uuid::Uuid::new_v4().to_string().replace('-', ""));
            let current_period_end = req.current_period_end.unwrap_or(Utc::now());
            sqlx::query(
                "INSERT INTO subscriptions (id, user_id, stripe_customer_id, status, current_period_end, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&sub_id)
            .bind(&id)
            .bind(&customer_id)
            .bind(&req.status)
            .bind(current_period_end)
            .bind(Utc::now())
            .bind(Utc::now())
            .execute(&state.pool)
            .await?;
            Subscription {
                id: sub_id,
                user_id: id,
                stripe_customer_id: customer_id,
                stripe_subscription_id: None,
                status: req.status,
                price_id: None,
                current_period_start: None,
                current_period_end: req.current_period_end,
                cancel_at_period_end: 0,
                created_at: Utc::now(),
                updated_at: Utc::now(),
            }
        }
    };

    Ok(Json(subscription))
}

async fn create_refund(
    State(state): State<Arc<AppState>>,
    AdminAuth(_admin): AdminAuth,
    Json(req): Json<CreateRefundRequest>,
) -> AppResult<Json<Refund>> {
    let id = uuid::Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO refunds (id, user_id, amount_cents, reason, stripe_payment_intent_id, status, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&req.user_id)
    .bind(req.amount_cents)
    .bind(&req.reason)
    .bind(&req.stripe_payment_intent_id)
    .bind("pending")
    .bind(Utc::now())
    .execute(&state.pool)
    .await?;

    let refund: Refund = sqlx::query_as("SELECT * FROM refunds WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.pool)
        .await?;

    Ok(Json(refund))
}
