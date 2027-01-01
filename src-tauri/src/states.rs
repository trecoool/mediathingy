//! What the page shows of the ticks: on this device, being downloaded or waiting.
use crate::common::{lock, Res};
use crate::files::root;
use crate::library;
use crate::settings;
use crate::space;
use crate::syncthing::Link;
use crate::worker::{time, Worker};
use mediathingy_core::ignore::{Block, Ticks};
use mediathingy_core::marks::{marks, ticked, Marks, OnDisk};
use mediathingy_core::names::is_video;
use mediathingy_core::queue::Local;
use mediathingy_core::Choices;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

#[derive(Serialize)]
pub struct States {
    folder: &'static str,
    problem: String,
    free: Option<u64>,
    queued: usize,
    /// Of these, the ones that go at the next check.
    going: usize,
    #[serde(flatten)]
    marks: Marks,
}

/// Ticked videos already seen on this device.
#[derive(Default)]
pub struct Seen(Mutex<HashSet<String>>);

pub fn forget(app: &AppHandle, video: &str) {
    lock(&app.state::<Seen>().0).remove(video);
}

pub fn forget_all(app: &AppHandle) {
    lock(&app.state::<Seen>().0).clear();
}

/// Among these videos, at least those that are on this device.
pub fn here(app: &AppHandle, videos: &[&str]) -> Res<HashSet<String>> {
    let seen = app.state::<Seen>();
    let mut here = lock(&seen.0).clone();
    let unseen: Vec<&str> = videos.iter().copied().filter(|v| !here.contains(*v)).collect();
    if !unseen.is_empty() {
        let new = root(app)?.sizes(&unseen)?;
        lock(&seen.0).extend(new.keys().cloned());
        here.extend(new.into_keys());
    }
    Ok(here)
}

/// Of a file being downloaded, in bytes.
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Progress {
    pub bytes_done: u64,
    pub bytes_total: u64,
}

#[derive(Deserialize)]
struct Report {
    data: HashMap<String, HashMap<String, Progress>>,
}

/// By path. Empty when Syncthing does not tell.
pub fn downloading(app: &AppHandle) -> HashMap<String, Progress> {
    let query = [("events", "DownloadProgress"), ("limit", "1"), ("timeout", "0")];
    let reports = Link::saved(app).ok().and_then(|l| l.quick().get::<Vec<Report>>("/rest/events", &query).ok());
    let last = reports.and_then(|mut reports| reports.pop());
    last.and_then(|mut report| report.data.remove(&settings::get(app).folder)).unwrap_or_default()
}

/// Adds what is being downloaded: it may be complete before the folder is paused.
pub fn with_coming(app: &AppHandle, mut files: Vec<Local>) -> Vec<Local> {
    let here: HashSet<String> = files.iter().map(|f| f.path.clone()).collect();
    let coming = downloading(app).into_iter().filter(|(path, _)| !here.contains(path));
    files.extend(coming.map(|(path, progress)| Local { path, size: progress.bytes_total, modified: None }));
    files
}

#[derive(Deserialize)]
struct Status {
    state: String,
    error: String,
}

pub fn status(app: &AppHandle, folder: &str) -> Res<(&'static str, String)> {
    let status = match Link::saved(app)?.quick().get::<Status>("/rest/db/status", &[("folder", folder)]) {
        Err(failure) if failure.silent => return Ok(("stopped", String::new())),
        other => other?,
    };
    let state = match status.state.as_str() {
        _ if !status.error.is_empty() => "error",
        "" => "paused",
        "idle" => "idle",
        "error" => "error",
        state if state.starts_with("scan") => "scanning",
        _ => "syncing",
    };
    Ok((state, status.error))
}

/// Whether a video that the choices keep out is being downloaded.
fn brings_unwanted(coming: &HashMap<String, Progress>, block: &Block) -> bool {
    coming.keys().any(|path| is_video(path) && !block.lets_in(path))
}

fn on_disk(video: &str, here: &HashSet<String>, coming: &HashMap<String, Progress>) -> OnDisk {
    match coming.get(video) {
        _ if here.contains(video) => OnDisk::Here,
        Some(progress) => OnDisk::Partial(progress.bytes_done),
        None => OnDisk::Missing,
    }
}

#[tauri::command(async)]
pub fn states(app: AppHandle) -> Res<States> {
    let settings = settings::get(&app);
    let now = app.state::<Worker>().now();
    let none = Ticks::default();
    let block = now.choices.as_ref().map(Choices::block);
    let ticks = block.map_or(&none, |block| &block.ticks);
    let titles = library::titles(&app, ticks.iter())?;
    let wanted: Vec<&str> = ticked(&titles, ticks).map(|v| v.path.as_str()).collect();

    let (here, unreadable) = match here(&app, &wanted) {
        Ok(here) => (here, String::new()),
        Err(e) => (HashSet::new(), e),
    };
    let (mut folder, mut error) = status(&app, &settings.folder).unwrap_or_else(|e| ("error", e));
    let going = now.choices.as_ref().map_or(0, |c| c.going(settings.delay(), time()));
    // With nothing to wait for, the rest does not matter.
    if folder != "paused" && !now.pending && going == 0 && wanted.iter().all(|video| here.contains(*video)) {
        (folder, error) = ("", String::new());
    }
    let runs = !["stopped", "paused"].contains(&folder);
    let coming = if runs { downloading(&app) } else { HashMap::new() };
    // Also when everything is here: the list may have been changed by someone else.
    if block.is_some_and(|block| brings_unwanted(&coming, block)) {
        app.state::<Worker>().repair();
    }

    // The page says by itself that Syncthing is stopped.
    let applying = if folder == "stopped" { String::new() } else { now.problem };
    Ok(States {
        folder,
        problem: [unreadable, applying, error].into_iter().find(|p| !p.is_empty()).unwrap_or_default(),
        free: space::free(&settings),
        queued: now.choices.as_ref().map_or(0, |c| c.queue().len()),
        going,
        marks: marks(&titles, ticks, &|video| on_disk(video, &here, &coming)),
    })
}
