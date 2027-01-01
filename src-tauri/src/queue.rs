//! The deletion queue, and the other files that the choices keep out.
use crate::common::{text, Res};
use crate::files::root;
use crate::syncthing::index;
use crate::worker::{time, Worker};
use crate::{settings, states};
use mediathingy_core::queue::Local;
use mediathingy_core::tree;
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};
use tauri::{AppHandle, Manager};

#[derive(Serialize)]
struct Deleting {
    path: String,
    size: u64,
    due: i64,
    problem: String,
    /// None when the index cannot tell.
    only_copy: Option<bool>,
}

/// A file that stays.
#[derive(Serialize)]
struct Staying {
    #[serde(flatten)]
    file: Local,
    only_copy: Option<bool>,
}

#[derive(Serialize)]
pub struct Queue {
    problem: String,
    /// Why the files of `unmatched` are not matched yet, None without any.
    matching: Option<String>,
    deleting: Vec<Deleting>,
    /// By the user.
    kept: Vec<Staying>,
    /// Neither asked for, queued nor kept: to be looked for in the index.
    unmatched: Vec<Staying>,
}

/// During a scan, files just given up still pass for files of the index.
pub fn check_scanned(app: &AppHandle) -> Res<()> {
    match states::status(app, &settings::get(app).folder)? {
        ("scanning", _) => Err("Syncthing is scanning the media folder: look again once it has finished".into()),
        _ => Ok(()),
    }
}

fn indexed_paths(app: &AppHandle) -> Res<BTreeSet<String>> {
    check_scanned(app)?;
    let nodes = index(app, "", true).and_then(|json| tree::parse(&json)).map_err(text)?;
    check_scanned(app)?;
    Ok(tree::paths("", &nodes).into_iter().collect())
}

#[tauri::command(async)]
pub fn queue(app: AppHandle) -> Res<Queue> {
    let keeper = app.state::<Worker>();
    let choices = keeper.choices(&app)?;
    let (files, problem) = match root(&app).and_then(|root| root.walk()) {
        Ok(files) => (files, String::new()),
        Err(e) => (Vec::new(), e),
    };
    let (index, problem) = match indexed_paths(&app) {
        Ok(index) => (Some(index), problem),
        Err(e) => (None, if problem.is_empty() { e } else { problem }),
    };
    let sizes: HashMap<&str, u64> = files.iter().map(|f| (f.path.as_str(), f.size)).collect();
    let delay = settings::get(&app).delay();
    let only_copy = |path: &str| index.as_ref().map(|index| !index.contains(path));
    let deleting = choices
        .queue()
        .iter()
        .map(|(path, entry)| Deleting {
            size: sizes.get(path.as_str()).copied().unwrap_or_default(),
            due: entry.due(delay),
            problem: entry.error.clone(),
            only_copy: only_copy(path),
            path: path.clone(),
        })
        .collect();
    let staying = |files: Vec<Local>| -> Vec<Staying> {
        files.into_iter().map(|file| Staying { only_copy: only_copy(&file.path), file }).collect()
    };
    let (kept, others) = files.into_iter().partition(|file| choices.kept().contains(&file.path));
    let unmatched = staying(choices.to_match(others, &BTreeSet::new()));
    let matching = (!unmatched.is_empty()).then(|| keeper.now().matching);
    Ok(Queue { problem, matching, deleting, kept: staying(kept), unmatched })
}

#[tauri::command(async)]
pub fn delete_files(app: AppHandle, paths: Vec<String>, now: bool) -> Res<()> {
    app.state::<Worker>().edit(&app, |choices| choices.delete_files(&paths, now, time()).map_err(text))
}

#[tauri::command(async)]
pub fn keep(app: AppHandle, paths: Vec<String>) -> Res<()> {
    app.state::<Worker>().edit(&app, |choices| {
        choices.keep(&paths);
        Ok(())
    })
}
