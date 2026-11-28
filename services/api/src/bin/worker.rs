use std::time::Duration;
use wingman_service::{Result, ServiceError, Store, init_tracing, shutdown_signal};

#[tokio::main]
async fn main() {
    init_tracing();
    if let Err(error) = run().await {
        tracing::error!(error=%error,"Wingman reminder worker stopped");
        std::process::exit(1);
    }
}

fn setting(name: &str, default: u64, min: u64, max: u64) -> Result<u64> {
    let value = std::env::var(name)
        .ok()
        .map(|s| s.parse::<u64>())
        .transpose()
        .map_err(|_| ServiceError::Config)?
        .unwrap_or(default);
    if !(min..=max).contains(&value) {
        return Err(ServiceError::Config);
    }
    Ok(value)
}

async fn run() -> Result<()> {
    let poll = setting("WINGMAN_POLL_SECONDS", 2, 1, 60)?;
    let lease = setting("WINGMAN_LEASE_SECONDS", 30, 5, 300)? as i64;
    let store = Store::from_env().await?;
    store.migrate().await?;
    tracing::info!("Single-owner reminder worker started; no external tools enabled");
    let shutdown = shutdown_signal();
    tokio::pin!(shutdown);
    loop {
        let outcome = tokio::select! {
            biased;
            _ = &mut shutdown => return Ok(()),
            outcome = cycle(&store, lease) => outcome,
        };
        if let Err(error) = outcome {
            // Safe local error text only. No task titles, content, DSNs or tokens.
            tracing::warn!(error=%error,"Reminder cycle incomplete; durable state retained");
        }
        tokio::select! {
            _ = &mut shutdown => return Ok(()),
            _ = tokio::time::sleep(Duration::from_secs(poll)) => {}
        }
    }
}

async fn cycle(store: &Store, lease_seconds: i64) -> Result<()> {
    store.dispatch_due().await?;
    for _ in 0..16 {
        let Some(lease) = store.claim_due(lease_seconds).await? else {
            break;
        };
        store.complete_reminder(&lease).await?;
    }
    Ok(())
}
