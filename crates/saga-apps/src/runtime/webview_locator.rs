use tauri::{AppHandle, Manager};

const SAGA_WINDOW_LABEL: &str = "main";
const SAGA_WEBVIEW_LABEL: &str = "main";

pub(crate) fn find_saga_window(app: &AppHandle) -> Option<tauri::Window> {
    app.get_window(SAGA_WINDOW_LABEL)
}

pub(crate) fn get_saga_window(app: &AppHandle) -> Result<tauri::Window, String> {
    find_saga_window(app).ok_or_else(|| "missing saga window".to_string())
}

pub(crate) fn find_webview_in_saga_window(
    app: &AppHandle,
    webview_label: &str,
) -> Option<tauri::Webview> {
    find_saga_window(app)?.get_webview(webview_label)
}

pub(crate) fn get_webview_in_saga_window(
    app: &AppHandle,
    webview_label: &str,
) -> Result<tauri::Webview, String> {
    find_webview_in_saga_window(app, webview_label)
        .ok_or_else(|| format!("missing '{webview_label}' webview").to_string())
}

pub(crate) fn get_saga_webview(app: &AppHandle) -> Result<tauri::Webview, String> {
    get_webview_in_saga_window(app, SAGA_WEBVIEW_LABEL)
}
