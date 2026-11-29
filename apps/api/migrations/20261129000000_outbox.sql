-- Job outbox (ADR-007). api writes a row in the same transaction as the change that needs the
-- job; worker's relay moves unsent rows to the Redis queue and sets sent_at. Jobs must be
-- idempotent, because the relay may deliver a row twice (if it stops between pushing to Redis
-- and committing sent_at).
CREATE TABLE outbox (
    id uuid PRIMARY KEY,
    job_type text NOT NULL,
    payload jsonb NOT NULL DEFAULT '{}'::jsonb,
    run_at timestamptz NOT NULL DEFAULT now(),
    created_at timestamptz NOT NULL DEFAULT now(),
    sent_at timestamptz
);

-- The relay's query: unsent rows that are due, oldest first.
CREATE INDEX outbox_unsent ON outbox (created_at) WHERE sent_at IS NULL;
