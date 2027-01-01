//! Tick and untick commands of the page.
use crate::common::{text, Res};
use crate::files::root;
use crate::states::{self, with_coming, States};
use crate::worker::{time, Worker};
use crate::{library, settings, space};
use mediathingy_core::ignore::{Kind, Tick};
use mediathingy_core::names::parent;
use mediathingy_core::queue::Local;
use serde::Serialize;
use std::collections::BTreeSet;
use tauri::{AppHandle, Manager};

#[tauri::command(async)]
pub fn tick(app: AppHandle, units: Vec<Tick>) -> Res<States> {
    app.state::<Worker>().edit(&app, |choices| {
        let block = choices.with(&units, &library::titles(&app, &units)?).map_err(text)?;
        space::check(&app, &block.ticks)?;
        choices.change(block, &[], time());
        Ok(())
    })?;
    states::states(app.clone())
}

/// Files directly in the folders of the units, videos and subtitles among them.
fn around(app: &AppHandle, units: &[Tick]) -> Res<Vec<Local>> {
    let mut folders = BTreeSet::new();
    for unit in units {
        folders.insert(if unit.kind() == Kind::Folder { unit.path() } else { parent(unit.path()) });
    }
    let root = root(app)?;
    let mut files = Vec::new();
    for folder in folders {
        files.extend(root.list(folder)?);
    }
    Ok(with_coming(app, files))
}

/// Files that will be deleted after the delay.
#[derive(Serialize)]
pub struct Leaving {
    count: usize,
    size: u64,
    /// In hours.
    delay: f64,
}

#[tauri::command(async)]
pub fn untick(app: AppHandle, units: Vec<Tick>) -> Res<Leaving> {
    let files = around(&app, &units)?;
    let delay = settings::get(&app).delete_delay;
    app.state::<Worker>().edit(&app, |choices| {
        let titles = library::titles(&app, &units)?;
        let leaving = choices.untick(&units, &titles, &files, time()).map_err(text)?;
        Ok(Leaving { count: leaving.len(), size: leaving.iter().map(|f| f.size).sum(), delay })
    })
}
