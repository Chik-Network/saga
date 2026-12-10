use tauri::State;

use crate::{AppState, SagaAppWalletScope, SharedSagaApp};

pub(crate) async fn ensure_app_is_enabled_for_scope(
    app_state: &State<'_, AppState>,
    app: &SharedSagaApp,
) -> Result<(), String> {
    if app_is_enabled_for_scope(app_state, app).await {
        return Ok(());
    }

    Err("App is not enabled for the current scope".into())
}

async fn app_is_enabled_for_scope(app_state: &State<'_, AppState>, app: &SharedSagaApp) -> bool {
    let Some(fingerprint) = current_wallet_fingerprint(app_state).await else {
        return false;
    };

    app.with(|saga_app| {
        wallet_scope_allows_fingerprint(saga_app.common().wallet_scope(), fingerprint)
    })
}

fn wallet_scope_allows_fingerprint(scope: &SagaAppWalletScope, fingerprint: u32) -> bool {
    match scope {
        SagaAppWalletScope::AllWallets => true,
        SagaAppWalletScope::SelectedWallets { fingerprints } => fingerprints.contains(&fingerprint),
    }
}

async fn current_wallet_fingerprint(app_state: &State<'_, AppState>) -> Option<u32> {
    let state = app_state.read().await;
    state.config.global.fingerprint
}
