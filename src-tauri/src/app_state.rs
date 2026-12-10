use std::sync::Arc;

use saga::{RefreshDebouncer, Result, Saga, api_sync_event};
#[cfg(not(mobile))]
use saga_apps::{AppsHostState, emit_selected_wallet_changed, process_saga_network_change};
use saga_rpc::RpcServer;
use saga_wallet::SyncEvent;
#[cfg(not(mobile))]
use tauri::Manager;
use tauri::{AppHandle, Emitter};
use tokio::sync::{Mutex, RwLock};

use crate::error;

/// The outcome of initialization, once it has been attempted.
pub struct Initialized(pub Mutex<Option<error::Result<()>>>);

pub struct RpcServerState(pub Mutex<RpcServer>);

/// Endpoints that only read `Saga` share it, and run at the same time. Spends are kept from
/// conflicting by the wallet's spend lock, rather than by this lock.
pub type AppState = Arc<RwLock<Saga>>;

pub async fn initialize(app_handle: AppHandle, saga: &mut Saga) -> Result<()> {
    let mut receiver = saga.initialize().await?;

    tokio::spawn(async move {
        let mut debouncer = RefreshDebouncer::default();

        loop {
            tokio::select! {
                received = receiver.recv() => {
                    let Some(event) = received else {
                        break;
                    };

                    #[cfg(not(mobile))]
                    if let SyncEvent::NetworkChanged { .. } = &event {
                        let apps_state = app_handle.state::<AppsHostState>();

                        process_saga_network_change(&app_handle, &apps_state).await;
                    }
                    #[cfg(not(mobile))]
                    if let SyncEvent::WalletChanged {
                        fingerprint: Some(fingerprint),
                    } = &event
                    {
                        let apps_state = app_handle.state::<AppsHostState>();

                        emit_selected_wallet_changed(&app_handle, &apps_state, *fingerprint).await;
                    }
                    let Some(event) = api_sync_event(event) else {
                        continue;
                    };

                    if let Some(event) = debouncer.push(event)
                        && app_handle.emit("sync-event", event).is_err()
                    {
                        break;
                    }
                }
                events = debouncer.flushed() => {
                    for event in events {
                        if app_handle.emit("sync-event", event).is_err() {
                            return Result::Ok(());
                        }
                    }
                }
            }
        }

        Result::Ok(())
    });

    Ok(())
}
