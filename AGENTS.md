# redcell

## Deployment

This project has a Dagger module (`dagger.json` in `./ci/dagger/`).
From the repository root, run:

```bash
# list available functions
dagger call --help -m ./ci/dagger/
```

Common deployment functions:

```bash
# Build compiles the Redcell release binary and returns
dagger call -m ./ci/dagger/ build
# Deploy orchestrates Redcell and Pocket ID deploys, then
dagger call -m ./ci/dagger/ deploy
# Deploy builds and deploys Redcell to Fly.io.
dagger call -m ./ci/dagger/ deploy-app
# DeployPocketId builds and publishes the branded Pocket
dagger call -m ./ci/dagger/ deploy-pocket-id
# Publish builds and publishes the Redcell image to a
dagger call -m ./ci/dagger/ publish
# VerifyDeployment performs post-deploy HTTP 200 checks
dagger call -m ./ci/dagger/ verify-deployment
```

You may need to export required tokens before calling deploy functions (e.g., `GH_TOKEN`, `CLOUDFLARE_API_TOKEN`, `REGISTRY_TOKEN`).
