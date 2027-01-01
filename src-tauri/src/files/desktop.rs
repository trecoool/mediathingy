//! The media folder on a computer. Inside it, a symbolic link is never followed: what it leads to is not ours.
use super::{is_in_use, listing, removing, seconds, Picked};
use crate::common::{text, Res};
use crate::{outside, parallel};
use gtk::prelude::*;
use gtk::{FileChooserAction, FileChooserDialog, ResponseType};
use mediathingy_core::queue::Local;
use std::collections::HashMap;
use std::fs::{self, Metadata};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use tauri::{AppHandle, Manager};

#[cfg(test)]
mod tests;

pub const ANY_CASE: bool = false;

/// Every path is relative to it: nothing outside can be reached.
#[derive(Clone)]
pub struct Root {
    place: String,
}

/// What a path of the media folder leads to.
enum Found {
    File(PathBuf, Metadata),
    Folder,
    /// A link or something behind one, a device, a socket.
    Foreign,
    Absent,
}

/// None when cancelled.
pub fn pick(app: &AppHandle) -> Res<Option<Picked>> {
    let Some(place) = ask(app)? else { return Ok(None) };
    let unreadable = |_| format!("This folder cannot be read: {}", place.display());
    let real = fs::canonicalize(&place).map_err(unreadable)?;
    let names = names(&real).map_err(unreadable)?;
    let place = real.into_os_string().into_string().map_err(|_| "The name of this location cannot be used")?;
    let occupied = !is_in_use(app, &place) && names.iter().any(|name| !name.as_encoded_bytes().starts_with(b"."));
    Ok(Some(Picked { place, occupied }))
}

/// Shows the system's folder dialog and waits for the answer, away from the thread of the window.
fn ask(app: &AppHandle) -> Res<Option<PathBuf>> {
    let window = app.get_webview_window("main").ok_or("The window is closed")?;
    let (answer, chosen) = channel();
    let show = move || {
        let parent = window.gtk_window().ok();
        let buttons = [("Cancel", ResponseType::Cancel), ("Choose", ResponseType::Accept)];
        let title = Some("Choose the location");
        let dialog = FileChooserDialog::with_buttons(title, parent.as_ref(), FileChooserAction::SelectFolder, &buttons);
        dialog.set_modal(true);
        dialog.connect_response(move |dialog, response| {
            let _ = answer.send(dialog.filename().filter(|_| response == ResponseType::Accept));
            dialog.close();
        });
        dialog.show();
    };
    app.run_on_main_thread(show).map_err(text)?;
    Ok(chosen.recv().ok().flatten())
}

fn names(folder: &Path) -> io::Result<Vec<std::ffi::OsString>> {
    fs::read_dir(folder)?.map(|entry| Ok(entry?.file_name())).collect()
}

/// Nothing has to be kept: the access does not depend on the app.
pub fn accept(_: &AppHandle) -> Res<()> {
    Ok(())
}

/// The path without links, as `pick` gives it, or the same one when the folder is not there.
pub fn real(path: String) -> String {
    fs::canonicalize(&path).ok().and_then(|real| real.into_os_string().into_string().ok()).unwrap_or(path)
}

pub fn root_at(_: &AppHandle, place: &str) -> Res<Root> {
    let root = Root { place: place.into() };
    if Path::new(place).is_dir() {
        Ok(root)
    } else {
        Err(root.lost())
    }
}

impl Root {
    pub fn place(&self) -> &str {
        &self.place
    }

    fn lost(&self) -> String {
        if self.place.is_empty() {
            return "Choose the media folder in the settings first".into();
        }
        format!("The media folder cannot be read, or its disk is not connected: {}", self.place)
    }

    /// Otherwise every file would pass for an absent one. An empty folder is where a disk is not mounted: one in use
    /// holds at least Syncthing's marker.
    fn check_access(&self) -> Res<()> {
        let first = fs::read_dir(&self.place).ok().and_then(|mut entries| entries.next());
        first.and_then(Result::ok).map(drop).ok_or_else(|| self.lost())
    }

    fn find(&self, path: &str) -> Res<Found> {
        if path.split('/').any(|name| ["", ".", ".."].contains(&name)) {
            return Err(format!("This path cannot be used: {path}"));
        }
        let mut full = PathBuf::from(&self.place);
        let mut found = Found::Folder;
        for name in path.split('/') {
            if !matches!(found, Found::Folder) {
                return Ok(Found::Absent);
            }
            full.push(name);
            found = match full.symlink_metadata() {
                Ok(data) if data.is_dir() => Found::Folder,
                Ok(data) if data.is_file() => Found::File(full.clone(), data),
                Ok(_) => return Ok(Found::Foreign),
                Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Found::Absent),
                Err(e) => return Err(format!("{path} cannot be read: {e}")),
            };
        }
        Ok(found)
    }

    /// None when it is absent.
    fn own(&self, path: &str) -> Res<Option<(PathBuf, Metadata)>> {
        match self.find(path)? {
            Found::File(full, data) => Ok(Some((full, data))),
            Found::Folder => Err("It is a folder".into()),
            Found::Foreign => Err("It is a link, or behind one: the app leaves it alone".into()),
            Found::Absent => self.check_access().map(|()| None),
        }
    }

    fn present(&self, path: &str) -> Res<PathBuf> {
        self.own(path)?.map(|(full, _)| full).ok_or_else(|| format!("This file is not here any more: {path}"))
    }

    pub fn read(&self, path: &str) -> Res<Vec<u8>> {
        fs::read(self.present(path)?).map_err(text)
    }

    /// Sizes of those that are on this device.
    pub fn sizes(&self, paths: &[&str]) -> Res<HashMap<String, u64>> {
        if paths.is_empty() {
            return Ok(HashMap::new());
        }
        self.check_access()?;
        let sizes = parallel::map(paths, |path| Some(self.own(path).ok()??.1.len()));
        Ok(paths.iter().zip(sizes).filter_map(|(path, size)| Some((path.to_string(), size?))).collect())
    }

    /// None when it is absent.
    pub fn file(&self, path: &str) -> Res<Option<Local>> {
        Ok(self.own(path)?.map(|(_, data)| local(path.into(), &data)))
    }

    /// Files directly in a folder, none if it is absent.
    pub fn list(&self, folder: &str) -> Res<Vec<Local>> {
        self.check_access()?;
        let Found::Folder = self.find(folder)? else { return Ok(Vec::new()) };
        let entries = self.entries(&format!("{folder}/"))?;
        Ok(entries.into_iter().filter(|(_, data)| data.is_file()).map(|(path, data)| local(path, &data)).collect())
    }

    /// Every file of the folder, without those of Syncthing and of the system. Fails if any part cannot be read.
    pub fn walk(&self) -> Res<Vec<Local>> {
        let _listing = listing();
        self.check_access()?;
        let (mut level, mut files) = (vec![String::new()], Vec::new());
        while !level.is_empty() {
            let listed = parallel::map(&level, |folder| self.entries(folder));
            level.clear();
            for entries in listed {
                for (path, data) in entries? {
                    if data.is_dir() {
                        level.push(path + "/");
                    } else if data.is_file() {
                        files.push(local(path, &data));
                    }
                }
            }
        }
        Ok(files)
    }

    /// The visible ones of a folder, "" or with a "/" at the end. Those whose name is not valid UTF-8 are left out:
    /// Syncthing does not sync them, and no file is deleted that was not listed here.
    fn entries(&self, folder: &str) -> Res<Vec<(String, Metadata)>> {
        let read = || -> io::Result<_> {
            let mut entries = Vec::new();
            for entry in fs::read_dir(Path::new(&self.place).join(folder))? {
                let entry = entry?;
                match entry.file_name().to_str() {
                    Some(name) if !name.starts_with('.') => {
                        entries.push((format!("{folder}{name}"), entry.metadata()?));
                    }
                    _ => {}
                }
            }
            Ok(entries)
        };
        read().map_err(|e| format!("This folder cannot be read: {}/{folder} ({e})", self.place))
    }

    /// Succeeds when the file is absent, refuses a folder.
    pub fn delete(&self, path: &str) -> Res<()> {
        let name = path.rsplit('/').next().unwrap_or(path);
        let folder = &path[..path.len() - name.len()];
        if let Ok(Found::File(unfinished, _)) = self.find(&format!("{folder}.syncthing.{name}.tmp")) {
            let _ = fs::remove_file(unfinished);
        }
        match self.own(path)? {
            Some((full, _)) => fs::remove_file(full).map_err(|e| format!("It could not be deleted: {e}")),
            None => Ok(()),
        }
    }

    /// The deepest first. Never one that is `spared`, hidden or behind a link, nor the media folder itself.
    /// Best effort: what cannot be read or removed stays.
    pub fn remove_empty_folders(&self, spared: &dyn Fn(&str) -> bool) {
        let (mut folders, mut next) = (vec![String::new()], 0);
        while next < folders.len() {
            let listed = parallel::map(&folders[next..], |folder| self.entries(folder).unwrap_or_default());
            next = folders.len();
            let inside = listed.into_iter().flatten().filter(|(_, data)| data.is_dir());
            folders.extend(inside.map(|(path, _)| path + "/"));
        }
        let _removing = removing();
        for folder in folders[1..].iter().rev().map(|folder| folder.trim_end_matches('/')) {
            if !spared(folder) {
                // Refuses a folder that holds anything.
                let _ = fs::remove_dir(Path::new(&self.place).join(folder));
            }
        }
    }

    pub fn open(&self, path: &str) -> Res<()> {
        outside::open(self.present(path)?.as_os_str())
    }
}

fn local(path: String, data: &Metadata) -> Local {
    Local { path, size: data.len(), modified: data.modified().ok().and_then(seconds) }
}
