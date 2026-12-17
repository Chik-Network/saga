use std::{fs, path::PathBuf};

use anyhow::{Result as AnyResult, anyhow};
use tauri::http::{Request, Response, StatusCode};
use tauri::{AppHandle, Manager};

use crate::{
    AppState, ResolvedRunningApp, SharedSagaApp, app_id_from_webview_label, build_app_csp,
    resolve_running_app,
};

pub async fn handle_user_app_protocol_request(
    app_handle: AppHandle,
    webview_label: String,
    request: Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    let result = async {
        let runtime = get_protocol_request_runtime(&app_handle, &webview_label).await?;

        let app = runtime.into_app();
        if !app.is_user_app() {
            anyhow::bail!("not a user runtime");
        }

        let is_sandbox_test = app.with(|app| app.common().is_sandbox_test());

        match handle_app_protocol_request(&app_handle, &app, &request).await {
            Ok(response) => Ok(response),
            Err(err) if is_sandbox_test => Ok(protocol_error_response("saga-app", &err)),
            Err(_) => Ok(not_found_response()),
        }
    }
    .await;

    result.unwrap_or_else(|_| not_found_response())
}

pub async fn handle_system_app_protocol_request(
    app_handle: AppHandle,
    webview_label: String,
    request: Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    let result = async {
        let runtime = get_protocol_request_runtime(&app_handle, &webview_label).await?;
        let app = runtime.into_app();
        if !app.is_system_app() {
            anyhow::bail!("not a system runtime");
        }

        handle_app_protocol_request(&app_handle, &app, &request)
            .await
            .map_err(|err| anyhow!("saga-system-app error: {err}"))
    }
    .await;

    result.unwrap_or_else(|err| protocol_error_response("saga-system-app", &err))
}

async fn get_protocol_request_runtime(
    app_handle: &AppHandle,
    webview_label: &str,
) -> AnyResult<ResolvedRunningApp> {
    let app_id =
        app_id_from_webview_label(webview_label).ok_or_else(|| anyhow!("invalid webview label"))?;

    resolve_running_app(&app_handle.state(), app_id)
        .await
        .map_err(|_| anyhow!("failed to find runtime for app {app_id}"))
}

async fn handle_app_protocol_request(
    app_handle: &AppHandle,
    app: &SharedSagaApp,
    request: &Request<Vec<u8>>,
) -> AnyResult<Response<Vec<u8>>> {
    // WebViews request /favicon.ico automatically for every page load. App snapshots only
    // contain files declared by the app manifest, so answer this probe with 204 instead of
    // treating it as a missing snapshot file (which used to log an ERROR on every load).
    if request.uri().path() == "/favicon.ico" {
        validate_protocol_request_origin(app, request)?;
        return Response::builder()
            .status(StatusCode::NO_CONTENT)
            .header("Cache-Control", "public, max-age=86400")
            .body(Vec::new())
            .map_err(|err| anyhow!("failed to build favicon response: {err}"));
    }

    let file_path = protocol_file_path_for_request(app, request)?;

    let mime = mime_guess::from_path(&file_path)
        .first_or_octet_stream()
        .essence_str()
        .to_string();

    let network_id = active_network_id(app_handle).await?;

    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", mime)
        .header("Cache-Control", "no-store")
        .header("Content-Security-Policy", build_app_csp(app, &network_id))
        .header("X-Content-Type-Options", "nosniff")
        .body(fs::read(&file_path)?)
        .map_err(|err| anyhow!("failed to build app protocol response: {err}"))
}

fn validate_protocol_request_origin(
    app: &SharedSagaApp,
    request: &Request<Vec<u8>>,
) -> AnyResult<()> {
    if request.uri().host() != Some(&app.origin_id()) {
        anyhow::bail!("host mismatch");
    }

    if request.headers().contains_key("Service-Worker") {
        anyhow::bail!("Service worker forbidden");
    }

    Ok(())
}

fn protocol_file_path_for_request(
    app: &SharedSagaApp,
    request: &Request<Vec<u8>>,
) -> AnyResult<PathBuf> {
    validate_protocol_request_origin(app, request)?;

    let request_path = request.uri().path();

    app.with(|app| app.active_snapshot().resolve_file_path(request_path))
}

fn not_found_response() -> Response<Vec<u8>> {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .header("Content-Type", "text/plain; charset=utf-8")
        .body("Not found".to_string().into_bytes())
        .expect("failed to build error response")
}

fn protocol_error_response(prefix: &str, err: &anyhow::Error) -> Response<Vec<u8>> {
    tracing::error!(prefix, error = %err, "protocol request failed");

    Response::builder()
        .status(StatusCode::INTERNAL_SERVER_ERROR)
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(format!("{prefix} error: {err}").into_bytes())
        .expect("failed to build protocol error response")
}

async fn active_network_id(app_handle: &AppHandle) -> AnyResult<String> {
    use std::time::Duration;

    use tokio::time::timeout;

    const TIMEOUT: Duration = Duration::from_millis(500);

    let state = app_handle.state::<AppState>();

    let saga = timeout(TIMEOUT, state.read())
        .await
        .map_err(|_| anyhow!("active network id unavailable because Saga state is locked"))?;

    Ok(saga.network_id())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use tempfile::{TempDir, tempdir};

    use super::*;
    use crate::{
        SagaAppCommon, SagaAppIdentity, SagaAppManifestFile, SagaAppManifestSagaVersion,
        SagaAppManifestVersion, SagaAppPackageManifest, SagaAppPackageManifestParts,
        SagaAppSnapshot, SagaAppStorage, SagaAppUrl, SagaAppWalletScope, SagaGrantedPermissions,
        SagaRequestedPermissions, UserSagaApp, UserSagaAppSource,
    };

    fn manifest_file(path: &str) -> SagaAppManifestFile {
        SagaAppManifestFile::new(path, "a".repeat(64), 1).unwrap()
    }

    fn manifest() -> SagaAppPackageManifest {
        SagaAppPackageManifest::try_from(SagaAppPackageManifestParts {
            manifest_version: SagaAppManifestVersion(0),
            name: "test app".to_string(),
            icon: None,
            saga_version: SagaAppManifestSagaVersion {
                min: "0.0.0".to_string(),
                tested_max: None,
            },
            version: "1.0.0".to_string(),
            permissions: SagaRequestedPermissions::empty(),
            files: vec![manifest_file("index.html"), manifest_file("nested/app.js")],
            entry: Some("index.html".to_string()),
            author: None,
            donation: None,
        })
        .unwrap()
    }

    fn app() -> (SharedSagaApp, TempDir) {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("index.html"), "x").unwrap();
        fs::create_dir_all(dir.path().join("nested")).unwrap();
        fs::write(dir.path().join("nested/app.js"), "x").unwrap();

        let manifest = manifest();
        let granted =
            SagaGrantedPermissions::new(manifest.permissions(), [], [], BTreeMap::default())
                .unwrap();
        let snapshot =
            SagaAppSnapshot::new("hash", dir.path().to_string_lossy(), manifest).unwrap();
        let common = SagaAppCommon::new(
            SagaAppIdentity::new("app-id", "origin-id", dir.path().to_string_lossy()).unwrap(),
            granted,
            SagaAppStorage::Unmanaged,
            snapshot,
            SagaAppWalletScope::AllWallets,
        )
        .unwrap();
        let app = UserSagaApp::new_installed(
            common,
            UserSagaAppSource::Url {
                app_url: SagaAppUrl::parse("https://example.com/app/").unwrap(),
            },
        );

        (SharedSagaApp::new(app.into_saga_app()), dir)
    }

    fn request(uri: &str) -> Request<Vec<u8>> {
        Request::builder().uri(uri).body(Vec::new()).unwrap()
    }

    #[test]
    fn protocol_file_path_accepts_matching_host_and_snapshot_path() {
        let (app, _dir) = app();
        let request = request("saga-app://origin-id/nested/app.js");
        let expected = app.with(|app| app.active_snapshot().file_path("nested/app.js"));

        assert_eq!(
            protocol_file_path_for_request(&app, &request).unwrap(),
            expected.canonicalize().unwrap()
        );
    }

    #[test]
    fn protocol_file_path_rejects_host_mismatch() {
        let (app, _dir) = app();
        let request = request("saga-app://other-origin/index.html");

        let err = protocol_file_path_for_request(&app, &request).unwrap_err();

        assert!(
            err.to_string().contains("host mismatch"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn protocol_file_path_rejects_service_worker_requests() {
        let (app, _dir) = app();
        let request = Request::builder()
            .uri("saga-app://origin-id/index.html")
            .header("Service-Worker", "script")
            .body(Vec::new())
            .unwrap();

        let err = protocol_file_path_for_request(&app, &request).unwrap_err();

        assert!(
            err.to_string().contains("Service worker forbidden"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn protocol_file_path_rejects_traversal_paths() {
        let (app, _dir) = app();

        for uri in [
            "saga-app://origin-id/../secret.txt",
            "saga-app://origin-id/nested/../index.html",
        ] {
            assert!(
                protocol_file_path_for_request(&app, &request(uri)).is_err(),
                "expected {uri} to be rejected"
            );
        }
    }
}
