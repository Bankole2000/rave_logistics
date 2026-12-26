//! The outbox relay against the local database and Redis (`docker compose up -d`).

use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use apalis::prelude::{BoxDynError, Data, WorkerBuilder};
use sqlx::PgPool;
use uuid::Uuid;
use worker::{
    jobs::{self, Ping},
    outbox::{Enqueue, relay_batch},
};

fn redis_url() -> String {
    std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:16382".to_owned())
}

/// Adds an outbox row and returns its id.
async fn add(db: &PgPool, job_type: &str, run_in_secs: i64) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO outbox (id, job_type, run_at) VALUES ($1, $2, now() + make_interval(secs => $3))",
    )
    .bind(id)
    .bind(job_type)
    .bind(run_in_secs as f64)
    .execute(db)
    .await
    .unwrap();
    id
}

async fn unsent(db: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM outbox WHERE sent_at IS NULL")
        .fetch_one(db)
        .await
        .unwrap()
}

/// Records jobs instead of sending them; fails on the job after `fail_after` jobs.
#[derive(Default)]
struct Recorder {
    jobs: Vec<Ping>,
    fail_after: Option<usize>,
}

impl Enqueue for Recorder {
    async fn ping(&mut self, job: Ping) -> anyhow::Result<()> {
        if self.fail_after == Some(self.jobs.len()) {
            anyhow::bail!("Redis is down");
        }
        self.jobs.push(job);
        Ok(())
    }
}

async fn count(_job: Ping, counter: Data<Arc<AtomicUsize>>) -> Result<(), BoxDynError> {
    counter.fetch_add(1, Ordering::SeqCst);
    Ok(())
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_batch_is_sent_once_and_the_worker_runs_each_job(db: PgPool) {
    for _ in 0..3 {
        add(&db, jobs::PING, 0).await;
    }
    // A queue of its own, so tests don't see each other's jobs.
    let queue = format!("test-ping-{}", Uuid::new_v4());
    let conn = apalis_redis::connect(redis_url()).await.unwrap();
    let mut storage = jobs::ping_storage(conn, &queue);

    assert_eq!(relay_batch(&db, &mut storage, 100).await.unwrap(), 3);
    assert_eq!(relay_batch(&db, &mut storage, 100).await.unwrap(), 0);
    assert_eq!(unsent(&db).await, 0);

    let counter = Arc::new(AtomicUsize::new(0));
    let worker = WorkerBuilder::new(queue.as_str())
        .backend(storage)
        .data(counter.clone())
        .build(count);
    let running = tokio::spawn(async move {
        let _ = worker.run().await;
    });
    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    while counter.load(Ordering::SeqCst) < 3 && tokio::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    running.abort();
    assert_eq!(
        counter.load(Ordering::SeqCst),
        3,
        "the worker runs each job once"
    );
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn rows_another_relay_holds_are_skipped(db: PgPool) {
    let held = add(&db, jobs::PING, 0).await;
    let free = add(&db, jobs::PING, 0).await;

    let mut other = db.begin().await.unwrap();
    sqlx::query("SELECT id FROM outbox WHERE id = $1 FOR UPDATE")
        .bind(held)
        .execute(&mut *other)
        .await
        .unwrap();

    let mut queue = Recorder::default();
    assert_eq!(relay_batch(&db, &mut queue, 100).await.unwrap(), 1);
    assert_eq!(queue.jobs, vec![Ping { outbox_id: free }]);

    other.rollback().await.unwrap();
    assert_eq!(relay_batch(&db, &mut queue, 100).await.unwrap(), 1);
    assert_eq!(queue.jobs[1], Ping { outbox_id: held });
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_redis_failure_leaves_every_row_of_the_batch_unsent(db: PgPool) {
    for _ in 0..3 {
        add(&db, jobs::PING, 0).await;
    }
    let mut queue = Recorder {
        fail_after: Some(1),
        ..Recorder::default()
    };
    assert!(relay_batch(&db, &mut queue, 100).await.is_err());
    assert_eq!(unsent(&db).await, 3, "the batch rolled back");

    // Redis is back: every row goes out, including the one pushed before the failure (jobs are
    // idempotent, so delivering it twice is safe).
    let mut queue = Recorder::default();
    assert_eq!(relay_batch(&db, &mut queue, 100).await.unwrap(), 3);
    assert_eq!(unsent(&db).await, 0);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn unknown_and_future_rows_stay_unsent(db: PgPool) {
    add(&db, "no_such_job", 0).await;
    add(&db, jobs::PING, 3600).await;
    let due = add(&db, jobs::PING, 0).await;

    let mut queue = Recorder::default();
    assert_eq!(relay_batch(&db, &mut queue, 100).await.unwrap(), 1);
    assert_eq!(queue.jobs, vec![Ping { outbox_id: due }]);
    assert_eq!(unsent(&db).await, 2);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_batch_takes_at_most_the_batch_size(db: PgPool) {
    for _ in 0..5 {
        add(&db, jobs::PING, 0).await;
    }
    let mut queue = Recorder::default();
    assert_eq!(relay_batch(&db, &mut queue, 2).await.unwrap(), 2);
    assert_eq!(unsent(&db).await, 3);
}
