use std::{net::SocketAddr, sync::Arc};
use wingman_service::{Auth, Result, ServiceError, Store, init_tracing, router, shutdown_signal};

#[tokio::main]
async fn main() {
    init_tracing();
    if let Err(error) = run().await {
        tracing::error!(error=%error,"Wingman API stopped");
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    let command = std::env::args().nth(1);
    let store = Store::from_env().await?;
    match command.as_deref() {
        Some("check") => {
            store.status().await?;
            return Ok(());
        }
        Some("migrate") => {
            store.migrate().await?;
            return Ok(());
        }
        Some("rotate-sync-epoch") => {
            store.status().await?;
            let epoch = store.rotate_sync_epoch().await?;
            println!("{epoch}");
            return Ok(());
        }
        Some(_) => return Err(ServiceError::Config),
        None => {}
    }
    let auth = Auth::from_env()?;
    store.migrate().await?;
    let bind: SocketAddr = std::env::var("WINGMAN_BIND")
        .unwrap_or_else(|_| "127.0.0.1:8080".into())
        .parse()
        .map_err(|_| ServiceError::Config)?;
    if !bind.ip().is_loopback()
        && std::env::var("WINGMAN_PRIVATE_PLAINTEXT_LISTENER").as_deref() != Ok("true")
    {
        return Err(ServiceError::Config);
    }
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .map_err(|_| ServiceError::Config)?;
    tracing::info!("Authenticated single-owner reminder API started");
    axum::serve(listener, router(Arc::new(store), auth))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|_| ServiceError::Config)
}
