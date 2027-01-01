//! The media folder on this device, through the access given in the system's folder picker.
use super::{is_in_use, listing, removing, seconds, Picked};
use crate::common::{lock, text, Res};
use crate::parallel;
use mediathingy_core::place::{from_tree, internal};
use mediathingy_core::queue::Local;
use std::collections::HashMap;
use std::io::Read;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use tauri_plugin_android_fs::{AndroidFsExt, Entry, EntryOptions, FsUri, OptionalEntry};

/// Shared storage ignores the case of names.
pub const ANY_CASE: bool = true;

#[derive(Default)]
pub struct Media {
    root: Mutex<Option<Root>>,
    /// Picked in the setup, not accepted yet.
    picked: Mutex<Option<(FsUri, String)>>,
}

/// Every path is relative to it: nothing outside can be reached.
#[derive(Clone)]
pub struct Root {
    app: AppHandle,
    uri: FsUri,
    place: String,
}

/// A folder seen by `remove_empty_folders`.
struct Dir {
    uri: FsUri,
    path: String,
    /// Its place among the others.
    parent: usize,
    /// How many entries it has, hidden ones included.
    holds: usize,
}

/// None when cancelled. Nothing is kept until it is accepted.
pub fn pick(app: &AppHandle) -> Res<Option<Picked>> {
    let Some(uri) = app.android_fs().picker().pick_dir(None, true).map_err(text)? else {
        return Ok(None);
    };
    let place = from_tree(&uri.uri).map_err(text)?;
    let occupied = !is_in_use(app, &place) && is_occupied(app, &uri, &place)?;
    *lock(&app.state::<Media>().picked) = Some((uri, place.clone()));
    Ok(Some(Picked { place, occupied }))
}

/// Whether it holds anything but hidden files.
fn is_occupied(app: &AppHandle, uri: &FsUri, place: &str) -> Res<bool> {
    let options = EntryOptions { name: true, ..EntryOptions::NONE };
    let entries = app.android_fs().read_dir_with_options(uri, options);
    let entries = entries.map_err(|_| format!("This folder cannot be read: {place}"))?;
    Ok(entries.iter().any(|entry| entry.name().is_none_or(|name| !name.starts_with('.'))))
}

/// Takes the place just picked. The access is kept, next to the one in use, until the folder is started.
pub fn accept(app: &AppHandle) -> Res<()> {
    let media = app.state::<Media>();
    let (uri, _) = lock(&media.picked).take().ok_or("Choose the location again")?;
    app.android_fs().picker().persist_uri_permission(&uri).map_err(text)?;
    Ok(())
}

/// Gives back the access to every other folder.
pub fn keep_only(app: &AppHandle, place: &str) {
    let picker = app.android_fs().picker();
    for given in picker.get_all_persisted_uri_permissions().unwrap_or_default() {
        if from_tree(&given.uri().uri).ok().as_deref() != Some(place) {
            let _ = picker.release_persisted_uri_permission(given.uri());
        }
    }
}

/// The one path of a folder of Syncthing that has several.
pub fn real(path: String) -> String {
    internal(&path)
}

pub fn root_at(app: &AppHandle, place: &str) -> Res<Root> {
    let media = app.state::<Media>();
    let mut known = lock(&media.root);
    if let Some(root) = known.as_ref().filter(|root| root.place == place) {
        return Ok(root.clone());
    }
    let given = app.android_fs().picker().get_all_persisted_uri_permissions().map_err(text)?;
    let mut usable = given.into_iter().filter(|p| p.is_dir() && p.can_read() && p.can_write()).map(|p| p.into_uri());
    let uri = usable.find(|uri| from_tree(&uri.uri).ok().as_deref() == Some(place)).ok_or_else(lost)?;
    Ok(known.insert(Root { app: app.clone(), uri, place: place.into() }).clone())
}

fn lost() -> String {
    "The app has no access to the media folder: choose its location in the settings".into()
}

impl Root {
    pub fn place(&self) -> &str {
        &self.place
    }

    /// By path, without listing the parent folders first.
    fn at(&self, path: &str) -> Res<FsUri> {
        self.app.android_fs()._resolve_file_uri(&self.uri, path).map_err(text)
    }

    /// Otherwise a file that cannot be read would pass for an absent one.
    fn check_access(&self) -> Res<()> {
        self.app.android_fs().get_metadata(&self.uri).map(drop).map_err(|_| lost())
    }

    pub fn read(&self, path: &str) -> Res<Vec<u8>> {
        let mut data = Vec::new();
        let mut file = self.app.android_fs().open_file_readable(&self.at(path)?).map_err(text)?;
        file.read_to_end(&mut data).map_err(text)?;
        Ok(data)
    }

    /// Sizes of those that are on this device.
    pub fn sizes(&self, paths: &[&str]) -> Res<HashMap<String, u64>> {
        if paths.is_empty() {
            return Ok(HashMap::new());
        }
        self.check_access()?;
        let size = |path: &&str| self.app.android_fs().get_metadata(&self.at(path).ok()?).ok()?.file_len();
        let sizes = parallel::map(paths, size);
        Ok(paths.iter().zip(sizes).filter_map(|(path, size)| Some((path.to_string(), size?))).collect())
    }

    /// None when it is absent.
    pub fn file(&self, path: &str) -> Res<Option<Local>> {
        match self.app.android_fs().get_metadata(&self.at(path)?) {
            Ok(Entry::File { len, last_modified, .. }) => {
                Ok(Some(Local { path: path.into(), size: len, modified: seconds(last_modified) }))
            }
            Ok(_) => Err("It is a folder".into()),
            Err(_) => self.check_access().map(|()| None),
        }
    }

    /// Files directly in a folder, none if it is absent.
    pub fn list(&self, folder: &str) -> Res<Vec<Local>> {
        self.check_access()?;
        let fs = self.app.android_fs();
        let options = EntryOptions { name: true, len: true, ..EntryOptions::NONE };
        let uri = fs._resolve_dir_uri(&self.uri, folder).map_err(text)?;
        if fs.get_metadata(&uri).is_err() {
            return Ok(Vec::new());
        }
        let entries = fs.read_dir_with_options(&uri, options).map_err(text)?;
        let file = |entry| match entry {
            OptionalEntry::File { name: Some(name), len, .. } => {
                Some(Local { path: format!("{folder}/{name}"), size: len.unwrap_or_default(), modified: None })
            }
            _ => None,
        };
        Ok(entries.into_iter().filter_map(file).collect())
    }

    /// Every file of the folder, without those of Syncthing and of the system. Fails if any part cannot be read.
    pub fn walk(&self) -> Res<Vec<Local>> {
        let _listing = listing();
        let fs = self.app.android_fs();
        let options = EntryOptions { uri: true, name: true, len: true, last_modified: true, ..EntryOptions::NONE };
        let (mut level, mut files) = (vec![(String::new(), self.uri.clone())], Vec::new());
        while !level.is_empty() {
            let listed = parallel::map(&level, |(_, uri)| fs.read_dir_with_options(uri, options));
            let mut next = Vec::new();
            for ((parent, _), entries) in level.iter().zip(listed) {
                let entries = entries.map_err(|_| format!("This folder cannot be read: {}/{parent}", self.place))?;
                for entry in entries.into_iter().filter(|e| e.name().is_some_and(|name| !name.starts_with('.'))) {
                    match entry {
                        OptionalEntry::Dir { uri: Some(uri), name: Some(name), .. } => {
                            next.push((format!("{parent}{name}/"), uri));
                        }
                        OptionalEntry::File { name: Some(name), len, last_modified, .. } => files.push(Local {
                            path: format!("{parent}{name}"),
                            size: len.unwrap_or_default(),
                            modified: last_modified.and_then(seconds),
                        }),
                        _ => {}
                    }
                }
            }
            level = next;
        }
        Ok(files)
    }

    /// Succeeds when the file is absent, refuses a folder.
    pub fn delete(&self, path: &str) -> Res<()> {
        let fs = self.app.android_fs();
        let name = path.rsplit('/').next().unwrap_or(path);
        let folder = &path[..path.len() - name.len()];
        if let Ok(unfinished) = self.at(&format!("{folder}.syncthing.{name}.tmp")) {
            let _ = fs.remove_file(&unfinished);
        }
        let uri = self.at(path)?;
        match fs.get_metadata(&uri) {
            Ok(Entry::File { .. }) => fs.remove_file(&uri).map_err(|_| "Android refused to delete it".into()),
            Ok(_) => Err("It is a folder".into()),
            Err(_) => self.check_access(),
        }
    }

    /// The deepest first. Never one that is `spared` or hidden, nor the media folder itself.
    /// Best effort: what cannot be read or removed stays.
    pub fn remove_empty_folders(&self, spared: &dyn Fn(&str) -> bool) {
        let fs = self.app.android_fs();
        let options = EntryOptions { uri: true, name: true, ..EntryOptions::NONE };
        let (mut dirs, mut next) = (vec![Dir { uri: self.uri.clone(), path: String::new(), parent: 0, holds: 1 }], 0);
        while next < dirs.len() {
            let listed = parallel::map(&dirs[next..], |dir| fs.read_dir_with_options(&dir.uri, options));
            let first = std::mem::replace(&mut next, dirs.len());
            for (at, entries) in (first..).zip(listed) {
                // One that cannot be read passes for a full one.
                let Ok(entries) = entries else { continue };
                dirs[at].holds = entries.len();
                for entry in entries {
                    if let OptionalEntry::Dir { uri: Some(uri), name: Some(name), .. } = entry {
                        if !name.starts_with('.') {
                            let path = format!("{}{name}", dirs[at].path);
                            dirs.push(Dir { uri, path: path + "/", parent: at, holds: 1 });
                        }
                    }
                }
            }
        }
        let _removing = removing();
        for at in (1..dirs.len()).rev() {
            let Dir { uri, path, parent, holds } = &dirs[at];
            let parent = *parent;
            if *holds > 0 || spared(path.trim_end_matches('/')) {
                continue;
            }
            // Looked at again just before: Android deletes a folder with all it holds, and the check of `remove_dir`
            // passes when the system does not answer. This one then fails.
            let is_empty = fs.read_dir_with_options(uri, options).is_ok_and(|entries| entries.is_empty());
            if is_empty && fs.remove_dir(uri).is_ok() {
                dirs[parent].holds -= 1;
            }
        }
    }

    /// Best effort: without this file the posters would show up in the gallery.
    pub fn hide_from_gallery(&self) {
        const NAME: &str = ".nomedia";
        if self.sizes(&[NAME]).is_ok_and(|found| found.is_empty()) {
            let _ = self.app.android_fs().create_new_file(&self.uri, NAME, Some("application/octet-stream"));
        }
    }

    pub fn open(&self, path: &str) -> Res<()> {
        self.app.android_fs().opener().open_file(&self.at(path)?).map_err(text)
    }
}
