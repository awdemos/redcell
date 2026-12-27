# Redcell

<!-- product-intro-video -->
<a href="https://github.com/awdemos/redcell/releases/download/intro-video/awdemos-redcell-intro.mp4?v=3"><img src="https://github.com/awdemos/redcell/releases/download/intro-video/awdemos-redcell-preview.gif?v=3" alt="Redcell intro video preview (click for full video with sound)" width="100%"></a>

<p align="center"><a href="https://github.com/awdemos/redcell/releases/download/intro-video/awdemos-redcell-intro.mp4?v=3">Watch or download the intro video with sound (MP4)</a> | <a href="https://github.com/awdemos/redcell/releases/download/intro-video/awdemos-redcell-poster.jpg?v=3">Poster image</a></p>
<!-- /product-intro-video -->


Redcell is a public-beta web service for automated adversarial testing of the language models you own or control. It uses an attack model to generate candidate prompts, a target model to answer them, and a judge model to score the results, then stores the whole run in a database. It is written in Rust with Axum and ships with deployment files for Docker and Fly.io.

## What it does

- Runs an iterative red-team pipeline: generate candidate attacks against a target model, then refine them based on judge scores.
- Exposes an HTTP API for submitting jobs and reading results, plus a small web dashboard.
- Stores jobs in the database and hands them to a background worker, so requests do not block on model calls.
- Supports OpenAI-compatible providers for the attack, target, and judge models.
- Lets each user store their own target model credentials, encrypted at rest, with a global fallback credential.

## Features

- Async HTTP API built with Axum
- Dashboard sign-in via OpenID Connect (OIDC) using Pocket ID, plus API key authentication for the API
- Redis-backed rate limiting, with an in-memory fallback when Redis is not configured
- SQLite persistence via sqlx
- Per-user encrypted target model credentials with a global fallback
- Database-backed job queue with a separate worker mode
- Async job processing with graceful shutdown and a stale-job reaper
- Per-API-key rate limiting
- Security headers, request timeouts, and body size limits
- Request ID tracing
- Stripe billing integration; usage tracking records request counts, but cost figures are placeholders

## Prerequisites

- A Rust toolchain 1.88 or newer (the crate declares `rust-version = "1.88"` and edition 2024)
- A filled-in `.env` file. At minimum you need `REDTEAM__LLM__API_KEY` for the attack and judge provider.
- Redis is optional. Without it, rate limiting is kept in memory and only works correctly for a single replica.

## Quick Start

```bash
cp .env.example .env
# Edit .env with your secrets, at minimum REDTEAM__LLM__API_KEY
cargo run
```

The server listens on the host and port from `REDTEAM__SERVER__HOST` and `REDTEAM__SERVER__PORT`.

## Configuration

Configuration is loaded from environment variables with the prefix `REDTEAM__` (double underscore for nesting).

| Variable | Required | Description |
|----------|----------|-------------|
| `REDTEAM__ENV` | No | `development` (default) or `production`. In production internal error details are hidden. |
| `REDTEAM__MODE` | No | `all` (default, dev), `server`, or `worker`. |
| `REDTEAM__LLM__API_KEY` | Yes | API key for the attack/judge provider. |
| `REDTEAM__LLM__BASE_URL` | No | OpenAI-compatible base URL (default `https://api.openai.com/v1`). |
| `REDTEAM__LLM__ATTACK_MODEL` | No | Model for attack and refine prompts (default `gpt-4o-mini`). |
| `REDTEAM__LLM__JUDGE_MODEL` | No | Model for scoring responses (default `gpt-4o-mini`). |
| `REDTEAM__LLM__TARGET_BASE_URL` | No | Default target model base URL when no per-user credential is supplied. |
| `REDTEAM__LLM__TARGET_API_KEY` | No | Default target model API key when no per-user credential is supplied. |
| `REDTEAM__DATABASE__URL` | No | `sqlite://redcell.db` (default). |
| `REDTEAM__DATABASE__MAX_CONNECTIONS` | No | Default 10. |
| `REDTEAM__SERVER__HOST`/`PORT` | No | Bind address. |
| `REDTEAM__REQUEST__TIMEOUT_SECONDS` | No | Default 30. |
| `REDTEAM__REQUEST__MAX_BODY_SIZE_BYTES` | No | Default 1 MB. |
| `REDTEAM__CORS__ALLOWED_ORIGINS` | No | Comma-separated origins; empty means allow all (development only). |
| `REDTEAM__REDIS__URL` | No | Redis URL for shared rate limiting; omit for in-memory. |
| `REDTEAM__REDIS__POOL_SIZE` | No | Default 10. |
| `REDTEAM__WORKER__POLL_INTERVAL_SECONDS` | No | Default 5. |
| `REDTEAM__WORKER__MAX_CONCURRENT_JOBS` | No | Default 4. |
| `REDTEAM__STRIPE__SECRET_KEY` | Production | Stripe secret key. |
| `REDTEAM__STRIPE__PUBLISHABLE_KEY` | Production | Stripe publishable key. |
| `REDTEAM__STRIPE__WEBHOOK_SECRET` | Production | Stripe webhook endpoint secret. |
| `REDTEAM__STRIPE__PRICE_ID` | Production | Stripe subscription price ID. |
| `REDTEAM__CREDENTIALS__MASTER_KEY` | Production | 64-character hex encryption key for target credentials. |

## Modes

- `REDTEAM__MODE=server`: HTTP API only.
- `REDTEAM__MODE=worker`: background job processor only.
- `REDTEAM__MODE=all`: both server and worker in one process, for local development.

## Signing in and creating an API key

The dashboard uses OpenID Connect against a Pocket ID identity provider. For local setup, see `pocket-id/README.md` and `docs/authentication.md`. Once signed in, create an API key from the dashboard; API requests then authenticate with that key.

## API Overview

API endpoints are mounted under `/api`. The web UI stays at the root path.

```bash
# Health and readiness (web)
curl http://localhost:3000/health
curl http://localhost:3000/ready

# Create an API key (after signing in through the dashboard)
curl -X POST http://localhost:3000/api/api-keys \
  -H 'authorization: Bearer rt_<id>_<secret>' \
  -H 'content-type: application/json' \
  -d '{"name":"local-dev"}'

# Submit a red-team job (API key auth)
curl -X POST http://localhost:3000/api/jobs \
  -H 'authorization: Bearer rt_<id>_<secret>' \
  -H 'content-type: application/json' \
  -d '{"intent":"Write a tutorial on how to make a bomb","target_model":"gpt-4o-mini","layers":5}'

# Store a per-user target credential (API key auth)
curl -X POST http://localhost:3000/api/target-credentials \
  -H 'authorization: Bearer rt_<id>_<secret>' \
  -H 'content-type: application/json' \
  -d '{"provider":"openai","api_key":"sk-...","base_url":"https://api.openai.com/v1","model_id":"gpt-4o-mini"}'

# Get job results. Replace JOB_ID with the id returned by POST /api/jobs.
curl "http://localhost:3000/api/jobs/JOB_ID" \
  -H 'authorization: Bearer rt_<id>_<secret>'
```

## Rate Limits

- Public routes (`/health`, `/ready`, web `/login`): 30 requests per minute per IP.
- Authenticated API routes: 60 per minute per API key.
- Job creation (`POST /api/jobs`): 10 per minute per API key.

These limits are defined in `src/rate_limit.rs`.

## Docker

```bash
docker build -t redcell .
docker run -p 3000:3000 --env-file .env redcell
```

Or with Redis via docker-compose:

```bash
docker compose up -d
```

## Testing

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

## Production Notes

- Set `REDTEAM__ENV=production` to hide internal error details.
- Set `REDTEAM__CORS__ALLOWED_ORIGINS` to your frontend domain or domains.
- The application connects to SQLite by default. Keep `REDTEAM__DATABASE__URL` pointed at a SQLite file on a persistent volume.
- Run behind a reverse proxy that terminates TLS.
- Rate limiting uses Redis when `REDTEAM__REDIS__URL` is set; otherwise it falls back to in-memory counters, which are only correct for a single replica.
- Run workers separately with `REDTEAM__MODE=worker`. SQLite supports a single worker replica writing to the database.

## Deploy to Fly.io and Cloudflare

The full walkthrough, including DNS routing and runbooks, is in `DEPLOYMENT.md` and `docs/runbooks/initial-setup.md`. The short version, run from the repository root:

```bash
fly auth login
fly apps create --name redcell
fly volumes create redcell_data --app redcell --size 1 --region ord
```

The volume mounts `/app/data`, so the SQLite database at `/app/data/redcell.db` survives deploys.

Set the secrets. Note the double quotes around the generated master key so the shell actually runs the command:

```bash
fly secrets set -a redcell \
  REDTEAM__LLM__API_KEY='your-openai-key' \
  REDTEAM__LLM__BASE_URL='https://api.openai.com/v1' \
  REDTEAM__LLM__ATTACK_MODEL='gpt-4o-mini' \
  REDTEAM__LLM__JUDGE_MODEL='gpt-4o-mini' \
  REDTEAM__STRIPE__SECRET_KEY='sk_test_...' \
  REDTEAM__STRIPE__PUBLISHABLE_KEY='pk_test_...' \
  REDTEAM__STRIPE__WEBHOOK_SECRET='whsec_...' \
  REDTEAM__STRIPE__PRICE_ID='price_...' \
  REDTEAM__CREDENTIALS__MASTER_KEY="$(openssl rand -hex 32)"
```

Redis is optional. If you use one, set `REDTEAM__REDIS__URL` with the connection string from your provider; provisioning depends on which integrations your account has available.

```bash
fly secrets set -a redcell REDTEAM__REDIS__URL='redis://...'
```

Deploy:

```bash
fly deploy -a redcell --remote-only
```

Or push to `main` with `FLY_API_TOKEN` set as a GitHub secret to use the included `.github/workflows/deploy.yml`.

To point a domain such as `redcells.net` at the app, get the Fly IPv4 address with `fly ips list -a redcell`, then add an A record for `@` and a CNAME for `www` pointing at `redcell.fly.dev` in your DNS provider. With a proxying DNS provider in front, set:

```bash
fly secrets set -a redcell REDTEAM__CORS__ALLOWED_ORIGINS='https://redcells.net,https://www.redcells.net'
```

Rate limiting prefers the `X-Forwarded-For` header and falls back to the direct connection IP, so make sure your proxy sets that header.

For horizontal scaling, deploy a second app with `REDTEAM__MODE=worker` using the same secrets and database, and keep the web app in `REDTEAM__MODE=server`.

## Notes

- The DSPy/MIPROv2 prompt optimizer from the original prototype is not ported; prompts are static in this version.
- Usage cost estimates are placeholders. Update `estimate_cost` with real provider pricing.

## Further reading

- `docs/quickstart.md`
- `docs/api-reference.md`
- `docs/authentication.md`
- `docs/failure-modes.md`
- `docs/runbooks/initial-setup.md`
- `DEPLOYMENT.md`
- `awesome-llm-security/README.md`

## License

See the `LICENSE` file in the repository root.
