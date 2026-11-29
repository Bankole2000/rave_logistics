use std::time::Duration;

use anyhow::Context;
use apalis::prelude::{Monitor, WorkerBuilder};
use sqlx::postgres::PgPoolOptions;
use tokio::{net::TcpListener, sync::watch};
use worker::{AppState, config::Config, jobs, outbox};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    load_dotenv();
    let config = Config::from_env()?;
    worker::init_telemetry(config.log_format);

    let db = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect_lazy(&config.database_url)
        .context("parsing DATABASE_URL")?;
    let redis = redis::Client::open(config.redis_url.as_str()).context("parsing REDIS_URL")?;
    let conn = apalis_redis::connect(config.redis_url.as_str())
        .await
        .context("connecting to Redis (is it up? `docker compose up -d`)")?;
    let ping = jobs::ping_storage(conn, jobs::PING);

    // One shutdown signal for the HTTP server, the job workers and the relay.
    let (stop, stopped) = watch::channel(false);
    tokio::spawn(async move {
        shutdown_signal().await;
        let _ = stop.send(true);
    });

    let relay = tokio::spawn(outbox::run_relay(
        db.clone(),
        ping.clone(),
        config.outbox_poll,
        config.outbox_batch_size,
    ));

    let worker_ping = ping.clone();
    let monitor = Monitor::new()
        .register(move |_| {
            WorkerBuilder::new(jobs::PING)
                .backend(worker_ping.clone())
                .build(jobs::ping)
        })
        .run_with_signal(wait_for(stopped.clone()));

    let app = worker::app(AppState { db, redis }, config.dashboard.then_some(ping));
    let listener = TcpListener::bind(config.bind_addr)
        .await
        .with_context(|| format!("binding {}", config.bind_addr))?;
    tracing::info!(
        addr = %config.bind_addr,
        dashboard = config.dashboard,
        "worker listening"
    );
    let server = async {
        axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                let _ = wait_for(stopped).await;
            })
            .await
    };

    let (served, monitored) = tokio::join!(server, monitor);
    relay.abort();
    served.context("HTTP server")?;
    monitored.context("job workers")?;
    Ok(())
}

/// Resolves when the shutdown signal has been sent.
async fn wait_for(mut stopped: watch::Receiver<bool>) -> std::io::Result<()> {
    while !*stopped.borrow_and_update() {
        if stopped.changed().await.is_err() {
            break;
        }
    }
    Ok(())
}

/// Loads a local `.env`; real environments set variables directly. Variables already set win,
/// and a missing file is ignored. Looks in the current directory, then (in debug builds only)
/// in `apps/worker/`, so `cargo run -p worker` works from the repo root too.
fn load_dotenv() {
    dotenvy::dotenv().ok();
    #[cfg(debug_assertions)]
    dotenvy::from_path(concat!(env!("CARGO_MANIFEST_DIR"), "/.env")).ok();
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.ok();
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutting down");
}
