//! Whether a folder can become the media folder at the chosen place, and what the user has to know first.
use crate::common::Res;
use crate::files::ANY_CASE;
use crate::folders::{ignores, SyncthingFolder};
use crate::syncthing::Link;
use crate::worker::{read_back, Worker};
use crate::{folders, settings};
use mediathingy_core::ignore::{compose, leftovers, line_for, overruled, Block, List};
use mediathingy_core::place::relative;
use mediathingy_core::Choices;
use tauri::{AppHandle, Manager};

pub struct Checked {
    pub folder: SyncthingFolder,
    /// Saved, or read back from the list. None without any.
    pub choices: Option<Choices>,
    pub blocking: Vec<String>,
    pub notices: Vec<String>,
    /// For the folder in use: lines of the list that are not ours.
    pub leftovers: Vec<String>,
}

pub fn check(app: &AppHandle, link: &Link, id: &str, place: &str) -> Res<Checked> {
    if place.is_empty() {
        return Err("Choose the location on this device first".into());
    }
    let all = folders::all(link)?;
    let folder = all.iter().find(|f| f.id == id).ok_or("Syncthing does not know this folder any more")?.clone();
    let (blocking, notices, leftovers) = Default::default();
    let mut checked = Checked { folder, choices: None, blocking, notices, leftovers };
    for other in all.iter().filter(|f| f.id != id && !f.offered) {
        checked.check_other(link, other, place)?;
    }
    if !checked.folder.offered {
        checked.check_own(place);
        checked.check_list(app, place, &ignores(link, id)?);
    }
    Ok(checked)
}

/// The saved choices, if they are those of this folder.
pub fn saved(app: &AppHandle, id: &str) -> Option<Choices> {
    app.state::<Worker>().now().choices.filter(|_| settings::get(app).folder == id)
}

impl Checked {
    fn check_other(&mut self, link: &Link, other: &SyncthingFolder, place: &str) -> Res<()> {
        let name = &other.name;
        match relative(place, &other.path, ANY_CASE) {
            Some(inside) if inside.is_empty() => {
                let text = "This location is already another folder of Syncthing";
                self.blocking.push(format!("{text}, “{name}”: choose another one."));
            }
            Some(inside) => match ignores(link, &other.id)?.leaves_out(&inside) {
                Ok(true) => {}
                Ok(false) => self.blocking.push(format!(
                    "This location is inside the folder “{name}” of Syncthing, which would sync it too. \
                     Add this line at the top of the ignore patterns of “{name}”: {}",
                    line_for(&inside)
                )),
                Err(e) => self.blocking.push(format!("“{name}”, which holds this location: {e}")),
            },
            None if relative(&other.path, place, ANY_CASE).is_some() => {
                self.notices.push(format!("The folder “{name}” of Syncthing is inside this location."));
            }
            None => {}
        }
        Ok(())
    }

    fn check_own(&mut self, place: &str) {
        let path = &self.folder.path;
        if relative(path, place, ANY_CASE).is_none_or(|rest| !rest.is_empty()) {
            self.blocking.push(format!("In Syncthing this folder is at {path}: choose that same location."));
        }
        match self.folder.kind.as_str() {
            "receiveencrypted" => self.blocking.push("This folder only receives encrypted data.".into()),
            "sendonly" => self.blocking.push("This folder is “Send Only” here: nothing can come in.".into()),
            _ => {}
        }
    }

    fn check_list(&mut self, app: &AppHandle, place: &str, list: &List) {
        match saved(app, &self.folder.id).map_or_else(|| read_back(list), |choices| Ok(Some(choices))) {
            Ok(choices) => self.choices = choices,
            Err(e) => return self.blocking.push(e),
        }
        if let Err(e) = list.lines().and_then(|lines| compose(lines, &Block::default())) {
            self.blocking.push(e.to_string());
        }
        let (lines, settings) = (list.lines().unwrap_or_default(), settings::get(app));
        if settings.started && settings.is_for(&self.folder.id, place) {
            self.leftovers = leftovers(lines);
            return;
        }
        let lost = overruled(lines);
        if !lost.is_empty() {
            self.notices.push(format!("These ignore patterns will have no effect any more: {}", lost.join(", ")));
        }
    }
}
