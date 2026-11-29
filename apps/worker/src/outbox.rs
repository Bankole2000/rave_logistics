//! The outbox relay (ADR-007): moves unsent `outbox` rows to their Redis queues.
//!
//! api writes a row in the same transaction as the change that needs the job, so no job is
//! lost and none exists for a change that rolled back. The relay locks a batch of unsent rows
//! (`FOR UPDATE SKIP LOCKED`, so several relays never take the same row), pushes each to Redis,
//! then sets `sent_at` and commits. If Redis fails, the transaction rolls back and the rows stay
//! unsent; jobs already pushed from that batch are pushed again next time, which is why jobs
//! must be idempotent.

use std::time::Duration;

use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::jobs::{self, Ping, PingStorage};

/// Where the relay sends jobs. Implemented by the Redis queues; tests use their own.
pub trait Enqueue: Send {
    fn ping(&mut self, job: Ping) -> impl Future<Output = anyhow::Result<()>> + Send;
}

impl Enqueue for PingStorage {
    async fn ping(&mut self, job: Ping) -> anyhow::Result<()> {
        use apalis::prelude::TaskSink;
        self.push(job)
            .await
            .map_err(|e| anyhow::anyhow!("pushing a ping job to Redis: {e:?}"))
    }
}

/// Moves one batch of due, unsent rows to Redis. Returns how many rows it marked sent.
/// Rows with an unknown `job_type` are left unsent and logged.
pub async fn relay_batch(
    db: &PgPool,
    queue: &mut impl Enqueue,
    batch: i64,
) -> anyhow::Result<usize> {
    let mut tx = db.begin().await?;
    let rows = sqlx::query(
        "SELECT id, job_type FROM outbox
         WHERE sent_at IS NULL AND run_at <= now()
         ORDER BY created_at
         LIMIT $1
         FOR UPDATE SKIP LOCKED",
    )
    .bind(batch)
    .fetch_all(&mut *tx)
    .await?;

    let mut sent: Vec<Uuid> = Vec::with_capacity(rows.len());
    for row in rows {
        let id: Uuid = row.try_get("id")?;
        let job_type: String = row.try_get("job_type")?;
        match job_type.as_str() {
            jobs::PING => {
                queue.ping(Ping { outbox_id: id }).await?;
                sent.push(id);
            }
            other => tracing::error!(%id, job_type = other, "unknown outbox job type; left unsent"),
        }
    }
    if !sent.is_empty() {
        sqlx::query("UPDATE outbox SET sent_at = now() WHERE id = ANY($1)")
            .bind(&sent)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(sent.len())
}

/// Runs the relay until the task is dropped: a full batch is followed at once by the next one,
/// otherwise it waits `poll`. Errors (database or Redis down) are logged and retried after
/// `poll`, so rows wait in the outbox until both are back.
pub async fn run_relay(db: PgPool, mut queue: impl Enqueue, poll: Duration, batch: i64) {
    loop {
        match relay_batch(&db, &mut queue, batch).await {
            Ok(n) if n as i64 >= batch => continue,
            Ok(n) => {
                if n > 0 {
                    tracing::debug!(sent = n, "outbox relayed");
                }
            }
            Err(err) => {
                tracing::warn!(error = %format!("{err:#}"), "outbox relay failed; retrying")
            }
        }
        tokio::time::sleep(poll).await;
    }
}
