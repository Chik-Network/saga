use tauri::{
    Manager, Runtime,
    plugin::{Builder, TauriPlugin},
};

pub use models::*;

#[cfg(desktop)]
mod desktop;
#[cfg(mobile)]
mod mobile;

mod commands;
mod error;
mod models;

pub use error::{Error, Result};

#[cfg(desktop)]
use desktop::Saga;
#[cfg(mobile)]
use mobile::Saga;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`] and [`tauri::Window`] to access the saga APIs.
pub trait SagaExt<R: Runtime> {
    fn saga(&self) -> &Saga<R>;
}

impl<R: Runtime, T: Manager<R>> crate::SagaExt<R> for T {
    fn saga(&self) -> &Saga<R> {
        self.state::<Saga<R>>().inner()
    }
}

/// Initializes the plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("saga")
        .invoke_handler(tauri::generate_handler![
            commands::is_ndef_available,
            commands::get_ndef_payloads
        ])
        .setup(|app, api| {
            #[cfg(mobile)]
            let saga = mobile::init(app, api)?;
            #[cfg(desktop)]
            let saga = desktop::init(app, api)?;
            app.manage(saga);
            Ok(())
        })
        .build()
}
