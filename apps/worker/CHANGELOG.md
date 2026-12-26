# Changelog — worker

All notable changes to this app are recorded here. Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org/) and are tagged `worker-vX.Y.Z`.

## [Unreleased]
### Added
- worker skeleton on Redis (ADR-007): a job queue per job type, run with apalis, and a `ping` job that proves the path end to end.
- Outbox relay: moves due, unsent `outbox` rows to Redis in batches (`OUTBOX_BATCH_SIZE`, every `OUTBOX_POLL_MS` when idle) with `FOR UPDATE SKIP LOCKED`, and sets `sent_at`. If Redis fails, the batch rolls back and its rows wait in the outbox.
- `GET /health` reporting database and Redis status (200 when both are ok, 503 otherwise), in the same shape as api's.
- Jobs dashboard (apalis-board) at the worker's address, showing queues, jobs and workers; on by default only in debug builds (`WORKER_DASHBOARD`).
### Changed
### Fixed
### Removed
