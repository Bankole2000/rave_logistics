# AGENTS.md — partners-api

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this app is
- Purpose: the public REST API for e-commerce partners (S-14), which also serves the developer docs (S-15). It owns no data: it authenticates partners (from M4) and calls api with service credentials, so business rules stay in api.
- Kind: server/API
- Stack: Rust (pinned in the root `rust-toolchain.toml`), axum on tokio, reqwest for calls to api, OpenAPI generated with utoipa. Details in docs/TECHNICAL.md, Components (ADR-003, ADR-006).
- Depends on: api (`API_URL`). Its contract is packages/partners-api-contract.

## Commands
Use this app's block in the README [Commands](../../README.md#commands) section (`just partners-api <recipe>` from the repo root).

## Rules for this app
- Configuration: every variable is read in `src/config.rs` and documented in `.env.example`. Secrets (partner keys, service credentials) come from the secret store named in docs/DEPLOYMENT.md and are never logged.
- Errors: every error response uses the `ErrorBody` shape from `src/error.rs` (the same as api's), with a stable `code`. Internal errors are logged and shown only as `internal_error`.
- Routes: register every handler through `api_router()` in `src/lib.rs` with `routes!(…)` and a `#[utoipa::path]` annotation, so the OpenAPI document can't drift from the code. Partner endpoints go under `/v1`; `/health`, `/docs` and `/openapi.json` stay unversioned.
- Contract: after changing a route or schema, run `just partners-api contract` and commit `packages/partners-api-contract/openapi.json` in the same PR. Partners can't be updated by us, so changes are additive within `/v1` (docs/TECHNICAL.md, API compatibility).
- Request IDs: every response has `x-request-id`, and a partner's own ID is kept; pass it on to api on every call.
- Tests: `tests/` runs the whole app (`partners_api::app`) with `tower::ServiceExt::oneshot` against a stub api on a local port. No database is needed.
- Directories not to edit by hand: none. `packages/partners-api-contract/openapi.json` is generated.

## Release
Versioned separately; tags are `partners-api-vX.Y.Z`. Record user-visible changes in this folder's CHANGELOG.md. Release steps are in docs/DEPLOYMENT.md.
