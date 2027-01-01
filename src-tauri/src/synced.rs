//! The media folder in Syncthing: its list, its configuration and what the index has of its files.
use crate::common::{text, Res};
use crate::files::Root;
use crate::folders::{ignores, in_order, others, CONFIG};
use crate::syncthing::Link;
use crate::{settings, worker};
use mediathingy_core::ignore::List;
use mediathingy_core::provider::{provider, Watch};
use mediathingy_core::queue::Local;
use mediathingy_core::{versions, Choices, Error, Folder};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::time::Instant;
use tauri::AppHandle;

/// Files asked for at once. Each page makes Syncthing read its whole list.
const PAGE: usize = 10_000;
/// Syncthing's answer for a file it knows nothing of.
const UNKNOWN: &str = "No such object in the index";

/// The media folder, for `apply`.
pub struct Synced<'a> {
    pub app: &'a AppHandle,
    pub link: Link,
    pub id: String,
    pub root: Root,
}

impl Synced<'_> {
    fn config(&self) -> Res<Value> {
        let folders: Vec<Value> = self.link.get(CONFIG, &[])?;
        let found = folders.into_iter().find(|f| f["id"] == self.id.as_str());
        found.ok_or("The media folder is not in Syncthing any more".into())
    }

    /// Only once the list in force is ours: a change restarts the folder and its scan.
    pub fn put_in_order(&self) -> Res<()> {
        let mut config = self.config()?;
        if in_order(&mut config) {
            self.link.post(CONFIG, &[], &config)?;
        }
        Ok(())
    }

    /// Whether the index has this file, kept out here. An error when it does not tell.
    pub fn is_shared(&self, path: &str) -> Res<bool> {
        self.ask(path, Ok(false), versions::is_shared)
    }

    /// Whether another device has this very file, kept out here, or any version of one that is `let_in`.
    /// `sends` = changes made here go to the other devices.
    pub fn has_match(&self, file: &Local, let_in: bool, sends: bool) -> Res<bool> {
        match (let_in, sends) {
            (false, _) => self.ask(&file.path, Ok(false), |answer| versions::is_same(answer, file, sends)),
            (true, false) => self.ask(&file.path, Err(Error::NotScanned), versions::is_known),
            // The others may be receiving it: deleting it here would delete it there.
            (true, true) => Ok(true),
        }
    }

    /// `unknown` = the answer when the index has nothing at this path.
    fn ask(&self, path: &str, unknown: Result<bool, Error>, read: impl Fn(&[u8]) -> Result<bool, Error>) -> Res<bool> {
        match self.link.bytes("/rest/db/file", &[("folder", &self.id), ("file", path)]) {
            Ok(answer) => read(&answer).map_err(text),
            Err(failure) if failure.text.contains(UNKNOWN) => unknown.map_err(text),
            Err(failure) => Err(failure.text),
        }
    }

    /// Whether changes made here go to the other devices.
    pub fn sends(&self) -> Res<bool> {
        Ok(self.config()?["type"] != "receiveonly")
    }

    /// Files that Syncthing counts as added or changed here, none in a folder that `sends`: no other ones that are
    /// let in can be missing from the other devices.
    pub fn changed(&self, sends: bool) -> Res<BTreeSet<String>> {
        let (mut all, size) = (BTreeSet::new(), PAGE.to_string());
        if sends {
            return Ok(all);
        }
        for page in 1.. {
            let page = i32::to_string(&page);
            let query = [("folder", self.id.as_str()), ("page", page.as_str()), ("perpage", size.as_str())];
            let (files, more) =
                versions::changed(&self.link.bytes("/rest/db/localchanged", &query)?, PAGE).map_err(text)?;
            all.extend(files);
            if !more {
                break;
            }
        }
        Ok(all)
    }

    /// Fails, with the reason, unless the index of the device that provides the media can be trusted to be
    /// complete.
    pub fn check_index(&self, watch: &mut Watch) -> Res<()> {
        let others = others(&self.link, &self.id)?;
        let device = provider(&settings::get(self.app).provider, &others).map_err(text)?;
        let get = |path: &str, query: &[(&str, &str)]| -> Res<Vec<u8>> { Ok(self.link.bytes(path, query)?) };
        watch.check(&self.id, device, &get, Instant::now()).map_err(text)
    }
}

impl Folder for Synced<'_> {
    fn list(&self) -> Res<List> {
        Ok(ignores(&self.link, &self.id)?)
    }

    fn write(&self, lines: &[String]) -> Res<()> {
        Ok(self.link.post("/rest/db/ignores", &[("folder", &self.id)], &json!({ "ignore": lines }))?)
    }

    fn is_paused(&self) -> Res<bool> {
        Ok(self.config()?["paused"] == true)
    }

    /// The whole configuration is sent back: a PATCH would reset what it leaves out to Syncthing's defaults.
    fn set_paused(&self, paused: bool) -> Res<()> {
        let mut config = self.config()?;
        config["paused"] = json!(paused);
        in_order(&mut config);
        Ok(self.link.post(CONFIG, &[], &config)?)
    }

    fn save(&self, choices: &Choices) -> Res<()> {
        worker::save(self.app, &self.id, choices)
    }
}
