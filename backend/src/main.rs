//! The server: renders all pages, and serves everything that belongs to them.
//!
//! Settings come from the environment: `LEPTOS_SITE_ADDR` and
//! `LEPTOS_SITE_ROOT`, the folder that `cargo leptos build` creates, as well as
//! `RUST_LOG`. `cargo leptos` sets those that it needs. `VERSION` is the commit,
//! for `/api/version`. The ones for the database are in `database.rs`,
//! and those for logging in are in `login.rs`.

mod accounts;
mod activity;
mod cards;
mod database;
mod login;
mod plan;
mod progress;
mod schedule;
mod site;

use database::Database;
use leptos::config::{Env, get_configuration};
use login::Logins;
use tokio::{net::TcpListener, signal};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let options = get_configuration(None).expect("settings").leptos_options;
    let address = options.site_addr;
    let database = prepare_database(options.env == Env::PROD).await;
    let local = format!("http://localhost:{}", address.port());
    let logins = Logins::from_environment(database, local);
    let listener = TcpListener::bind(address).await.expect("a free address");
    tracing::info!("listening on http://{address}");
    axum::serve(listener, site::router(options, logins))
        .with_graceful_shutdown(stopped())
        .await
        .expect("a running server");
}

/// Updates the tables in the background, because lessons don't have to wait for
/// that. If it fails, the next request that needs the database tries again.
async fn prepare_database(production: bool) -> Option<Database> {
    match Database::from_environment(production).await {
        Ok(Some(database)) => {
            let result = database.clone();
            tokio::spawn(async move {
                match database.connect().await {
                    Ok(_) => tracing::info!("the database is ready"),
                    Err(error) => tracing::error!("no database: {error}"),
                }
            });
            return Some(result);
        }
        Ok(None) => tracing::warn!("no database: BUNNY_DATABASE_URL is not set"),
        Err(error) => tracing::error!("no database: {error}"),
    }
    None
}

/// Containers are stopped with a signal, and get some time to finish.
async fn stopped() {
    let mut terminated =
        signal::unix::signal(signal::unix::SignalKind::terminate()).expect("a signal handler");
    tokio::select! {
        _ = signal::ctrl_c() => {}
        _ = terminated.recv() => {}
    }
}
