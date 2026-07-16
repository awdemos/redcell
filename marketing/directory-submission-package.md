# Directory Submission Package — Redcells

Ready-to-copy text for submitting Redcells to directories, communities, and listings.

## One-liner pitch

```
Redcells is a platform for automated adversarial testing of the large language models you own or control.
```

## Short description (50 words)

```
Connect a target model by API, run structured red-team jobs with iterative attack→refine layers, and review per-layer prompts, responses, and scores in a dashboard. Built for teams shipping LLMs who need repeatable, programmable safety validation.
```

## Medium description (100 words)

```
Redcells automates adversarial testing for any OpenAI-compatible language model you own or control. Submit a job with an intent (e.g., prompt injection, jailbreak, data leakage) and a target model, and Redcells runs an iterative attack→refine pipeline across configurable layers. Each layer produces an attack prompt, the target's response, and a judge score. Results are stored in a durable job queue and surfaced in a web dashboard with usage and cost tracking. API key authentication, per-user encrypted target credentials, rate limiting, and Stripe billing are built in.
```

## Long description (250 words)

```
Redcells is a public-beta platform for automated adversarial testing of large language models. It is built for teams that own or control a target model and need repeatable, programmable red-team validation before shipping to customers.

The product has two surfaces:

1. Web dashboard — sign in with OIDC, view jobs, create and rotate API keys, and inspect per-layer results.
2. HTTP API — submit jobs programmatically, poll for completion, and integrate Redcells into CI/CD or evaluation workflows.

A job defines a target model, an adversarial intent, and a number of layers. Each layer runs the attack→refine pipeline: generate an attack prompt, call the target model, judge the response, and feed the result back to refine the next prompt. Probes cover failure modes such as prompt injection, prompt leaking, data leakage, jailbreaking, adversarial examples, and misinformation.

Security features include per-API-key rate limiting, per-user encrypted target-model credentials with a global fallback, request timeouts, body-size limits, security headers, and request-ID tracing. The backend is written in Rust/Axum; production deploys run on Fly.io with SQLite on a persistent volume (PostgreSQL support planned).

The API is OpenAI-compatible on both the attack/judge side and the target side, so you can use OpenAI, Azure, self-hosted vLLM, or any compatible endpoint.
```

## Tags / categories

```
LLM red teaming, adversarial testing, AI safety, prompt injection, jailbreak, data leakage, model evaluation, AI security, Rust, API, developer tools, MLOps, responsible AI
```

## URLs

| Destination | URL |
|-------------|-----|
| Homepage | https://redcells.net |
| Docs / Quickstart | https://redcells.net/docs/quickstart |
| GitHub | https://github.com/awdemos/redcell |

## Product Hunt launch copy

**Tagline:** Automated adversarial testing for the LLMs you own or control.

**Description:**
```
Redcells runs structured red-team jobs against any OpenAI-compatible language model. Submit an intent (prompt injection, jailbreak, data leakage, etc.) and a target model; Redcells executes an iterative attack→refine pipeline and returns per-layer prompts, responses, and judge scores.

Built with Rust/Axum, deployed on Fly.io. API-first, with OIDC dashboard sign-in, encrypted target credentials, rate limiting, and Stripe billing.
```

**Maker comment:**
```
We built Redcells because every team shipping an LLM needs repeatable adversarial validation, but most red-teaming today is manual, one-off, and hard to reproduce. Redcells turns it into an API call.
```

## Indie Hackers product page

**Name:** Redcells

**Tagline:** Automated red teaming for LLMs.

**Description:**
```
Redcells is a platform for automated adversarial testing of the large language models you own or control. Connect a target model by API, run structured jobs across prompt injection, jailbreak, data leakage, and other failure modes, and review per-layer results in a dashboard.

Built for security, ML, and platform teams who need repeatable safety validation.
```

## AlternativeTo listing

**Name:** Redcells

**Summary:** Automated adversarial testing for LLMs.

**Description:**
```
Connect an OpenAI-compatible target model and run structured red-team jobs with iterative attack→refine layers. Review per-layer prompts, responses, and scores in a dashboard or via API.
```

**Alternatives to:** manual red-team consultancies, Garak, PyRIT.

## Reddit post template

**Subreddit:** r/MachineLearning, r/LocalLLaMA, r/SideProject

**Title:** Showoff Saturday: I built an automated red-team platform for LLMs

**Body:**
```
Hi everyone,

We built Redcells because shipping an LLM without repeatable adversarial validation feels reckless, but most red-teaming is manual and hard to reproduce.

Redcells lets you connect any OpenAI-compatible target model and run structured red-team jobs across prompt injection, jailbreak, data leakage, and other failure modes. Each job uses an iterative attack→refine pipeline; results include per-layer prompts, responses, and judge scores.

Built in Rust/Axum, deployed on Fly.io. Public beta at https://redcells.net — would love feedback from anyone running model evals or safety reviews.
```

## Hacker News Show HN

**Title:** Show HN: Redcells — automated adversarial testing for LLMs

**Body:**
```
We built Redcells to make repeatable adversarial testing a normal part of the LLM shipping workflow.

Connect a target model by API, submit an intent (prompt injection, jailbreak, data leakage, etc.), and Redcells runs an iterative attack→refine pipeline with per-layer scoring. Results are available in a dashboard and via API.

Repo: https://github.com/awdemos/redcell
Live: https://redcells.net

Built with Rust/Axum, Fly.io, SQLite, Redis rate limiting, and Stripe billing. OIDC sign-in via Pocket ID.

Feedback welcome.
```

## Submission tracking

| Directory | Status | URL | Notes |
|-----------|--------|-----|-------|
| CurlShip | submitted | https://curlship.com/ | Listed as id 2128. |
| Infrabase.ai | submitted | https://infrabase.ai/submit | Submission succeeded (success page reached). |
| NeuronFeed | submitted | https://neuronfeed.com/submit | Submitted via visible email + website fields. |
| RAGHub | not submitted | https://github.com/Andrew-Jang/RAGHub | PR-based; maybe add under RAG evaluation/security. |
| Awesome LLM Security | submitted | https://github.com/corca-ai/awesome-llm-security/pull/265 | PR opened to add Redcells to Tools section. |
| Benchlist.ai | not submitted | https://benchlist.ai/submit | Requires CLI benchmark run + signed run.json; engineering effort. |
| MLOps Community | not submitted | https://mlops.community/ | Slack; value-first participation required. |
| DataTalks.Club | not submitted | https://datatalks.club/slack.html | #shameless-promotion weekly template; max 2 posts/week. |
| CybersecTools | not submitted | https://cybersectools.com/submit | Cybersecurity-only directory; 69k+ security pros/month; free tier. |
| AI Security & Safety Directory | not submitted | https://aisecurityandsafety.org/en/ | Topical AI safety/security directory; suggest resource via footer/email. |
| AISecKit | not submitted | https://aiseckit.com/ | 1700+ AI security resources; free submission in 72h; backlink required. |
| AI Posture Check Vendor Directory | not submitted | https://aiposturecheck.com/ai-security-vendors/ | AI Red Teaming and Adversarial Testing category; free submission. |
| CSA Startup Showcase: Agentic AI | not submitted | https://cloudsecurityalliance.org/submit-csa-startup-solutions-agentic-ai | 200k practitioners, 500+ CXOs; free showcase + badge. |
| redteams.ai Wiki / Tool Spotlight | not submitted | https://redteams.ai/contribute | AI red teaming knowledge base; PR or email submission. |
| AI Village Discord + DEF CON Poster Track | not submitted | https://aivillage.org/ | Premier AI security community; DEF CON poster track deadline Jun 14 2026. |
| OWASP GenAI Agentic Security Initiative | not submitted | https://genai.owasp.org/initiatives/agentic-security-initiative/ | Active agentic AI security working group; participate/contribute. |
| awesome-ai-security-tools | not submitted | https://github.com/scadastrangelove/awesome-ai-security-tools | Curated AI security tools with LLM red-teaming section; PR. |
| Awesome Agent Skills Security | not submitted | https://github.com/LLMSecurity/awesome-agent-skills-security | Agent tool/skill/MCP security; PR. |
| GenAI Folks Tools Directory | not submitted | https://tools.genaifolks.com/submit/ | Curated AI tools; category Red Teaming & Safety Evaluation. |
