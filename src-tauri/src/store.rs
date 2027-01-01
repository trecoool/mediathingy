//! Small JSON files in the app's private storage, readable by the user only.
use crate::common::{text, Res};
use serde::{de::DeserializeOwned, Serialize};
use std::fs::{create_dir_all, remove_file, rename, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

fn file(app: &AppHandle, name: &str) -> Res<PathBuf> {
    Ok(app.path().app_data_dir().map_err(text)?.join(name))
}

/// None when absent or unreadable.
pub fn load<T: DeserializeOwned>(app: &AppHandle, name: &str) -> Option<T> {
    serde_json::from_slice(&std::fs::read(file(app, name).ok()?).ok()?).ok()
}

/// Written aside then renamed, so that a crash leaves the previous version.
pub fn save(app: &AppHandle, name: &str, content: &impl Serialize) -> Res<()> {
    let (file, aside) = (file(app, name)?, file(app, &format!("{name}.part"))?);
    let json = serde_json::to_vec(content).map_err(text)?;
    let write = || {
        create_dir_all(file.parent().unwrap_or(&file))?;
        // One left by a crash could be open to others.
        let _ = remove_file(&aside);
        let mut out = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&aside)?;
        out.write_all(&json)?;
        out.sync_all()?;
        rename(&aside, &file)
    };
    write().map_err(|e| format!("The settings could not be saved: {e}"))
}
