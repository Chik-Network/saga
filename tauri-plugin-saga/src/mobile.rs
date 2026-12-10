use serde::de::DeserializeOwned;
use tauri::{
    AppHandle, Runtime,
    plugin::{PluginApi, PluginHandle},
};

use crate::models::*;

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_saga);

// initializes the Kotlin or Swift plugin classes
pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> crate::Result<Saga<R>> {
    #[cfg(target_os = "android")]
    let handle = api.register_android_plugin("com.rigidnetwork.saga_plugin", "SagaPlugin")?;
    #[cfg(target_os = "ios")]
    let handle = api.register_ios_plugin(init_plugin_saga)?;
    Ok(Saga(handle))
}

/// Access to the saga APIs.
pub struct Saga<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> Saga<R> {
    pub fn is_ndef_available(&self) -> crate::Result<IsNdefAvailableResponse> {
        self.0
            .run_mobile_plugin("isNdefAvailable", IsNdefAvailableRequest {})
            .map_err(Into::into)
    }

    pub fn get_ndef_payloads(&self) -> crate::Result<GetNdefPayloadsResponse> {
        self.0
            .run_mobile_plugin("getNdefPayloads", GetNdefPayloadsRequest {})
            .map_err(Into::into)
    }
}
