//! The media folder on this device: one implementation for each kind of system, with the same interface.
use crate::common::Res;
use crate::settings;
use serde::Serialize;
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::AppHandle;

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::*;
#[cfg(not(target_os = "android"))]
mod desktop;
#[cfg(not(target_os = "android"))]
pub use desktop::*;

/// A folder removed while the media folder is being listed would make the listing fail.
static TREE: RwLock<()> = RwLock::new(());

fn listing() -> RwLockReadGuard<'static, ()> {
    TREE.read().unwrap_or_else(PoisonError::into_inner)
}

fn removing() -> RwLockWriteGuard<'static, ()> {
    TREE.write().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Serialize)]
pub struct Picked {
    place: String,
    /// New to the app, and not empty.
    occupied: bool,
}

/// The media folder in use.
pub fn root(app: &AppHandle) -> Res<Root> {
    root_at(app, &settings::get(app).place)
}

fn is_in_use(app: &AppHandle, place: &str) -> bool {
    let settings = settings::get(app);
    settings.started && settings.place == place
}

fn seconds(time: SystemTime) -> Option<i64> {
    time.duration_since(UNIX_EPOCH).ok().map(|time| time.as_secs() as i64)
}

#[tauri::command(async)]
pub fn open_video(app: AppHandle, path: String) -> Res<()> {
    root(&app)?.open(&path)
}
