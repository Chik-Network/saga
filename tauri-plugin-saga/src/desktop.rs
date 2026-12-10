use serde::de::DeserializeOwned;
use tauri::{AppHandle, Runtime, plugin::PluginApi};

use crate::models::*;

pub fn init<R: Runtime, C: DeserializeOwned>(
    app: &AppHandle<R>,
    _api: PluginApi<R, C>,
) -> crate::Result<Saga<R>> {
    Ok(Saga(app.clone()))
}

/// Access to the saga APIs.
pub struct Saga<R: Runtime>(AppHandle<R>);

impl<R: Runtime> Saga<R> {
    pub fn is_ndef_available(&self) -> crate::Result<IsNdefAvailableResponse> {
        Ok(IsNdefAvailableResponse { available: false })
    }

    pub fn get_ndef_payloads(&self) -> crate::Result<GetNdefPayloadsResponse> {
        Ok(GetNdefPayloadsResponse { payloads: vec![] })
    }
}
