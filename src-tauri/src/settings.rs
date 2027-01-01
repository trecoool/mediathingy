//! What the app remembers of its setup. The API key is in here: never print this struct.
use crate::common::{lock, Res};
use crate::store;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

const FILE: &str = "settings.json";

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub address: String,
    pub key: String,
    /// Syncthing's id of the media folder, "" until one is started.
    pub folder: String,
    pub label: String,
    pub place: String,
    /// Id of the device that provides the media, "" when none had to be chosen.
    pub provider: String,
    /// The choices were applied at least once to this folder.
    pub started: bool,
    /// In GB.
    pub keep_free: f64,
    /// Hours between an untick and the deletion of its files.
    pub delete_delay: f64,
}

impl Default for Settings {
    fn default() -> Self {
        // Syncthing's app for Android has a certificate. Elsewhere it has none by default, and says so if it does.
        let scheme = if cfg!(target_os = "android") { "https" } else { "http" };
        Settings {
            address: format!("{scheme}://127.0.0.1:8384"),
            key: String::new(),
            folder: String::new(),
            label: String::new(),
            place: String::new(),
            provider: String::new(),
            started: false,
            keep_free: 5.0,
            delete_delay: 24.0,
        }
    }
}

impl Settings {
    /// Whether this folder, at this place, is the media folder.
    pub fn is_for(&self, folder: &str, place: &str) -> bool {
        self.folder == folder && self.place == place
    }

    /// Before a deletion, in seconds.
    pub fn delay(&self) -> i64 {
        (self.delete_delay * 3600.0) as i64
    }
}

struct Saved(Mutex<Settings>);

pub fn open(app: &AppHandle) {
    app.manage(Saved(Mutex::new(store::load(app, FILE).unwrap_or_default())));
}

pub fn get(app: &AppHandle) -> Settings {
    let saved = app.state::<Saved>();
    let settings = lock(&saved.0);
    settings.clone()
}

pub fn change(app: &AppHandle, change: impl FnOnce(&mut Settings)) -> Res<()> {
    let saved = app.state::<Saved>();
    let mut settings = lock(&saved.0);
    let mut changed = settings.clone();
    change(&mut changed);
    store::save(app, FILE, &changed)?;
    *settings = changed;
    Ok(())
}
