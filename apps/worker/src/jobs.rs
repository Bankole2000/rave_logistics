//! Job types worker runs. Each job type has its own Redis queue, named after its outbox
//! `job_type`, and a handler. Handlers must be idempotent: the outbox relay may deliver a job
//! twice (ADR-007).

use apalis::prelude::BoxDynError;
use apalis_redis::{ConnectionManager, RedisStorage};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// `job_type` and queue name of [`Ping`].
pub const PING: &str = "ping";

/// A job that does nothing but log itself: proves the outbox → Redis → worker path end to end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ping {
    /// The outbox row the job came from.
    pub outbox_id: Uuid,
}

pub type PingStorage = RedisStorage<Ping, ConnectionManager>;

/// The Redis queue for [`Ping`] jobs, in `queue` (normally [`PING`]; tests use their own).
pub fn ping_storage(conn: ConnectionManager, queue: &str) -> PingStorage {
    RedisStorage::new(conn).with_config(apalis_redis::Config::default().queue(queue))
}

pub async fn ping(job: Ping) -> Result<(), BoxDynError> {
    tracing::info!(outbox_id = %job.outbox_id, "ping job ran");
    Ok(())
}
