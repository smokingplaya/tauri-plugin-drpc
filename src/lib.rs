use tauri::{
  plugin::{Builder, TauriPlugin},
  Manager, Runtime,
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
use desktop::Drpc;
#[cfg(mobile)]
use mobile::Drpc;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`] and [`tauri::Window`] to access the drpc APIs.
pub trait DrpcExt<R: Runtime> {
  fn drpc(&self) -> &Drpc<R>;
}

impl<R: Runtime, T: Manager<R>> crate::DrpcExt<R> for T {
  fn drpc(&self) -> &Drpc<R> {
    self.state::<Drpc<R>>().inner()
  }
}

/// Initializes the plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
  Builder::new("drpc")
    .invoke_handler(tauri::generate_handler![commands::ping])
    .setup(|app, api| {
      #[cfg(mobile)]
      let drpc = mobile::init(app, api)?;
      #[cfg(desktop)]
      let drpc = desktop::init(app, api)?;
      app.manage(drpc);
      Ok(())
    })
    .build()
}
