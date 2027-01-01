//! Library commands of the page, served from the local database.
use crate::common::{lock, text, Res};
use crate::files::{root, Root};
use crate::syncthing::index;
use crate::worker::Worker;
use crate::{parallel, states};
use mediathingy_core::ignore::{Block, Tick};
use mediathingy_core::{tree, Db, Detail, Error, Row, Source};
use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};

/// Two handles, so that the page never waits for an update.
pub struct Library {
    shown: Mutex<Db>,
    updated: Mutex<Db>,
    reading: Mutex<Option<Reading>>,
}

/// How far the reading of the descriptions of a library is.
#[derive(Clone, Serialize)]
pub struct Reading {
    library: String,
    done: usize,
    total: usize,
}

pub fn open(app: &AppHandle) -> Res<()> {
    let dir = app.path().app_data_dir().map_err(text)?;
    std::fs::create_dir_all(&dir).map_err(text)?;
    let file = dir.join("library.db");
    let shown = Mutex::new(Db::open(&file).map_err(text)?);
    let updated = Mutex::new(Db::open(&file).map_err(text)?);
    app.manage(Library { shown, updated, reading: Mutex::default() });
    Ok(())
}

/// The titles holding these ticks.
pub fn titles<'t>(app: &AppHandle, ticks: impl IntoIterator<Item = &'t Tick>) -> Res<Vec<Detail>> {
    lock(&app.state::<Library>().shown).titles_of(ticks).map_err(text)
}

pub fn names(app: &AppHandle) -> Res<Vec<String>> {
    lock(&app.state::<Library>().shown).libraries().map_err(text)
}

#[derive(Serialize)]
pub struct Entry {
    id: String,
    name: String,
}

#[tauri::command(async)]
pub fn libraries(app: AppHandle) -> Res<Vec<Entry>> {
    Ok(names(&app)?.into_iter().map(|id| Entry { name: id.clone(), id }).collect())
}

#[tauri::command(async)]
pub fn library(library: State<Library>, id: String) -> Res<Vec<Row>> {
    lock(&library.shown).library(&id).map_err(text)
}

#[tauri::command(async)]
pub fn item(library: State<Library>, id: String) -> Res<Detail> {
    lock(&library.shown).item(&id).map_err(text)
}

/// None unless many descriptions are being read.
#[tauri::command(async)]
pub fn progress(library: State<Library>) -> Res<Option<Reading>> {
    Ok(lock(&library.reading).clone())
}

struct MediaSource<'a> {
    app: &'a AppHandle,
    root: Root,
    block: &'a Block,
}

impl Source for MediaSource<'_> {
    fn browse(&self, library: &str) -> Result<Vec<u8>, Error> {
        index(self.app, library, true)
    }

    fn read_many(&self, paths: &[&str]) -> Vec<Res<Vec<u8>>> {
        parallel::map(paths, |path| self.root.read(path))
    }

    fn reading(&self, library: &str, done: usize, total: usize) {
        *lock(&self.app.state::<Library>().reading) = Some(Reading { library: library.into(), done, total });
    }

    fn shown(&self, image: &str) -> bool {
        self.block.lets_in(image)
    }
}

#[derive(Serialize)]
pub struct Refreshed {
    changed: bool,
    /// Listed, but not readable yet.
    arriving: Vec<String>,
    problems: Vec<String>,
}

/// Every visible subfolder of the media folder is a library, unless the user hid it.
#[tauri::command(async)]
pub fn refresh(app: AppHandle, library: State<Library>) -> Res<Refreshed> {
    let mut db = lock(&library.updated);
    states::forget_all(&app);
    let choices = app.state::<Worker>().choices(&app)?;
    let source = MediaSource { app: &app, root: root(&app)?, block: choices.block() };
    let top = index(&app, "", false).and_then(|json| tree::parse(&json)).map_err(text)?;
    if tree::dirs(&top).next().is_none() {
        return Err("Syncthing lists nothing in this folder yet".into());
    }
    let names: Vec<&str> =
        tree::dirs(&top).map(|n| n.name.as_str()).filter(|name| !source.block.hidden.contains(*name)).collect();
    let mut result = Refreshed { changed: false, arriving: Vec::new(), problems: Vec::new() };
    for gone in db.libraries().map_err(text)?.iter().filter(|known| !names.contains(&known.as_str())) {
        db.forget(gone).map_err(text)?;
        result.changed = true;
    }
    for name in names {
        match db.update(name, &source) {
            Ok(changed) => result.changed |= changed,
            Err(Error::Arriving) => result.arriving.push(name.into()),
            Err(e) => result.problems.push(e.to_string()),
        }
        *lock(&library.reading) = None;
    }
    Ok(result)
}
