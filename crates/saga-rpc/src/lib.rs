mod cert_verifier;
mod openapi;
mod rustls_config;
mod server;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use anyhow::Result;
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
};

use saga::Saga;
use saga_api::{ErrorKind, RecipientError, RecipientErrorKind};
use saga_api_macro::impl_endpoints;
use serde::Serialize;
use tokio::sync::RwLock;

// Re-export for CLI usage
pub use openapi::generate_openapi as generate_openapi_spec;
pub use server::*;

#[derive(Debug, Clone)]
struct AppState {
    saga: Arc<RwLock<Saga>>,
}

impl_endpoints! {
    (repeat async fn endpoint(State(state): State<AppState>, Json(req): Json<saga_api::Endpoint>) -> Response {
        handle(state.saga.read_or_write().await.endpoint(req) maybe_await)
    })

    fn api_router() -> Router<AppState> {
        Router::new()
            (repeat .route(&format!("/{}", endpoint_string), post(endpoint)))
    }
}

fn handle<T>(value: saga::Result<T>) -> Response
where
    T: Serialize,
{
    match value {
        Ok(data) => Json(data).into_response(),
        Err(error) => {
            if let Some(recipients) = error.recipient_errors() {
                return recipient_error_response(error.to_string(), recipients);
            }

            let status = match error.kind() {
                ErrorKind::Api | ErrorKind::Recipient => StatusCode::BAD_REQUEST,
                ErrorKind::NotFound => StatusCode::NOT_FOUND,
                ErrorKind::Unauthorized => StatusCode::UNAUTHORIZED,
                ErrorKind::AlreadyRunning => StatusCode::CONFLICT,
                ErrorKind::DatabaseMigration
                | ErrorKind::SharedDatabaseMigration
                | ErrorKind::Wallet
                | ErrorKind::Internal
                | ErrorKind::Nfc => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, error.to_string()).into_response()
        }
    }
}

/// The body of an error caused by recipients which couldn't be used.
#[derive(Serialize)]
struct RecipientErrorBody<'a> {
    kind: ErrorKind,
    reason: String,
    recipients: &'a [RecipientError],
}

/// Recipient errors are returned as JSON, so that callers can tell which recipients failed,
/// and confirm a changed handle by sending its new address in `confirmed_handles`. A handle
/// which changed is a conflict with what the caller expected, rather than a bad request.
fn recipient_error_response(reason: String, recipients: &[RecipientError]) -> Response {
    let status = if recipients
        .iter()
        .any(|recipient| recipient.kind == RecipientErrorKind::Changed)
    {
        StatusCode::CONFLICT
    } else {
        StatusCode::BAD_REQUEST
    };

    let body = RecipientErrorBody {
        kind: ErrorKind::Recipient,
        reason,
        recipients,
    };

    (status, Json(body)).into_response()
}

/// Runs the RPC server until it fails. This is what `saga-cli rpc start` runs.
pub async fn start_rpc(saga: Arc<RwLock<Saga>>) -> Result<()> {
    bind_rpc(saga).await?.serve().await
}

pub fn make_router(saga: Arc<RwLock<Saga>>) -> Router {
    api_router().with_state(AppState { saga })
}
