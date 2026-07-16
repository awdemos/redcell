# Deployment Guide

## Prerequisites

- A server with Docker and docker-compose installed, or a Kubernetes cluster.
- `REDTEAM__LLM__API_KEY` for the attack/judge provider.
- Stripe account with `REDTEAM__STRIPE__SECRET_KEY`, `REDTEAM__STRIPE__PUBLISHABLE_KEY`, `REDTEAM__STRIPE__WEBHOOK_SECRET`, and `REDTEAM__STRIPE__PRICE_ID`.
- A 64-character hex `REDTEAM__CREDENTIALS__MASTER_KEY` for target credential encryption.
- A Redis instance for shared rate limiting across replicas.
- SQLite is the supported database in this release. PostgreSQL support is planned.

## Docker Compose

```bash
cp .env.example .env
# Edit .env with production values
# Keep REDTEAM__DATABASE__URL as a SQLite file URL
docker compose up -d
```

## Environment Checklist

```bash
REDTEAM__ENV=production
REDTEAM__LLM__API_KEY=<your-provider-key>
REDTEAM__LLM__BASE_URL=https://api.openai.com/v1
REDTEAM__LLM__TARGET_BASE_URL=https://api.openai.com/v1
REDTEAM__LLM__TARGET_API_KEY=<optional-default-target-key>
REDTEAM__STRIPE__SECRET_KEY=sk_live_...
REDTEAM__STRIPE__PUBLISHABLE_KEY=pk_live_...
REDTEAM__STRIPE__WEBHOOK_SECRET=whsec_...
REDTEAM__STRIPE__PRICE_ID=price_...
REDTEAM__CREDENTIALS__MASTER_KEY=<64-character hex>
REDTEAM__REDIS__URL=redis://redis:6379
REDTEAM__MODE=server
REDTEAM__DATABASE__URL=sqlite:///app/data/redcell.db
REDTEAM__CORS__ALLOWED_ORIGINS=https://app.example.com
REDTEAM__SERVER__HOST=0.0.0.0
REDTEAM__SERVER__PORT=3000
```

## Reverse Proxy

Place the service behind nginx, traefik, or another TLS-terminating proxy. Forward the `X-Forwarded-For` header so per-IP rate limiting works behind a proxy.

Example nginx snippet:

```nginx
server {
    listen 443 ssl http2;
    server_name api.example.com;

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

## Health Checks

- `GET /health` — liveness probe, returns `ok`.
- `GET /ready` — readiness probe, verifies database connectivity.

## Database Migrations

Migrations run automatically on startup via `sqlx::migrate!`. For controlled deployments, run migrations separately:

```bash
# With sqlx-cli installed
cd migrations
DATABASE_URL=$REDTEAM__DATABASE__URL sqlx migrate run
```

## Scaling Notes

- Rate limiting is in-memory by default. For multiple replicas, deploy a Redis-backed rate limiter or external gateway rate limiting.
- Background jobs run in Tokio tasks. For horizontal scaling, run separate worker processes with `REDTEAM__MODE=worker` and use a shared SQLite database on a persistent volume (or wait for PostgreSQL support).

## Security

- Never commit `.env` or secrets.
- Run the container as a non-root user (already configured in Dockerfile).
- Keep the image updated: `docker compose pull && docker compose up -d`.
