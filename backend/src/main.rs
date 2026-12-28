//! The server: renders all pages, and serves everything that belongs to them.
//!
//! Settings come from the environment: `LEPTOS_SITE_ADDR` and
//! `LEPTOS_SITE_ROOT`, the folder that `cargo leptos build` creates, as well as
//! `RUST_LOG`. `cargo leptos` sets those that it needs. `VERSION` is the commit,
//! for `/api/version`.

mod site;

use leptos::config::get_configuration;
use tokio::{net::TcpListener, signal};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let options = get_configuration(None).expect("settings").leptos_options;
    let address = options.site_addr;
    let listener = TcpListener::bind(address).await.expect("a free address");
    tracing::info!("listening on http://{address}");
    axum::serve(listener, site::router(options))
        .with_graceful_shutdown(stopped())
        .await
        .expect("a running server");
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
