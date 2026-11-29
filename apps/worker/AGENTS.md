# AGENTS.md — worker

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this app is
- Purpose: runs background jobs (timeouts, notifications, payout calculation, partner webhooks) from Redis queues, fed by the PostgreSQL outbox (ADR-007). Serves `GET /health` and, locally, the jobs dashboard.
- Kind: worker
- Stack: Rust (pinned in the root `rust-toolchain.toml`), tokio, apalis with its Redis backend, apalis-board for the dashboard, axum, sqlx. Details in docs/TECHNICAL.md, Components (ADR-003, ADR-007).
- Depends on: PostgreSQL (api owns the schema, including `outbox`) and Redis, both in the root `docker-compose.yml` for local use.

## Commands
Use this app's block in the README [Commands](../../README.md#commands) section (`just worker <recipe>` from the repo root). Tests need `docker compose up -d` (PostgreSQL and Redis) and `DATABASE_URL`.

## Rules for this app
- Configuration: every variable is read in `src/config.rs` and documented in `.env.example`. Secrets come from the secret store named in docs/DEPLOYMENT.md and are never logged.
- Jobs: api never enqueues directly. It writes an `outbox` row (`job_type`, `payload`, `run_at`) in the same transaction as the change that needs it; the relay in `src/outbox.rs` moves due rows to the Redis queue named after `job_type`. A new job type adds a struct and handler in `src/jobs.rs`, a branch in `relay_batch`, a method on `Enqueue` and a worker in `main.rs`.
- Handlers must be idempotent: the relay may deliver a job twice.
- The database schema belongs to api: add tables and columns with a migration in `apps/api/migrations/`, never from worker. Tests apply api's migrations through its public `api::MIGRATOR` (a dev-dependency), not by reading api's folder.
- The jobs dashboard has no sign-in and can push jobs. It is on by default only in debug builds (`WORKER_DASHBOARD`); a deployed environment keeps it off or reachable only from a private network.
- Tests: `tests/` uses `#[sqlx::test(migrator = "api::MIGRATOR")]` for a temporary database per test, and a Redis queue of its own per test (`jobs::ping_storage(conn, "test-…")`), so tests don't see each other's jobs.
- Directories not to edit by hand: none.

## Release
Versioned separately; tags are `worker-vX.Y.Z`. Record user-visible changes in this folder's CHANGELOG.md. Release steps are in docs/DEPLOYMENT.md.
