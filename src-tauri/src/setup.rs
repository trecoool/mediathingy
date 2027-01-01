//! Setup commands of the page: connection, media folder, choices.
use crate::checks::{check, saved};
use crate::common::{text, Res};
use crate::files::{self, root_at};
use crate::folders::SyncthingFolder;
use crate::settings::Settings;
use crate::states::{with_coming, States};
use crate::syncthing::Link;
use crate::worker::{time, Worker};
use crate::{folders, library, settings, states, worker};
use mediathingy_core::ignore::{compose, ArtworkTypes, Block};
use mediathingy_core::provider::{provider as main_device, Device};
use mediathingy_core::{Choices, Error};
use serde::Serialize;
use std::collections::BTreeSet;
use tauri::{AppHandle, Manager};

#[derive(Serialize)]
pub struct Setup {
    address: String,
    connected: bool,
    problem: String,
    place: String,
    /// Syncthing's id of the folder, then its name.
    id: String,
    folder: String,
    /// Id of the device that provides the media, "" when none had to be chosen.
    provider: String,
    /// The devices it can be. Empty when Syncthing cannot be asked.
    providers: Vec<Device>,
    ready: bool,
    keep_free: f64,
    delete_delay: f64,
    /// What the folder in use downloads. None until it is started, or when the choices cannot be read.
    artwork: Option<ArtworkTypes>,
    libraries: Vec<Shown>,
}

#[derive(Serialize)]
struct Shown {
    id: String,
    shown: bool,
}

/// The hidden libraries, and those that the local database knows.
fn shown(app: &AppHandle, block: &Block) -> Res<Vec<Shown>> {
    let libraries: BTreeSet<String> = block.hidden.iter().cloned().chain(library::names(app)?).collect();
    Ok(libraries.into_iter().map(|id| Shown { shown: !block.hidden.contains(&id), id }).collect())
}

#[tauri::command(async)]
pub fn setup(app: AppHandle) -> Setup {
    let settings = settings::get(&app);
    let connected = !settings.key.is_empty();
    let ask = || -> Res<Vec<Device>> {
        let link = Link::saved(&app)?.quick();
        link.check()?;
        Ok(folders::others(&link, &settings.folder).unwrap_or_default())
    };
    let (providers, problem) = match connected.then(ask) {
        Some(Ok(providers)) => (providers, String::new()),
        Some(Err(problem)) => (Vec::new(), problem),
        None => Default::default(),
    };
    // Both or none: without the libraries, the next change of the artwork would show the hidden ones again.
    let choices = settings.started.then(|| app.state::<Worker>().choices(&app).ok()).flatten();
    let known = choices.and_then(|choices| Some((choices.block().artwork, shown(&app, choices.block()).ok()?)));
    let (artwork, libraries) = known.unzip();
    Setup {
        artwork,
        libraries: libraries.unwrap_or_default(),
        address: settings.address,
        connected,
        problem,
        place: settings.place,
        id: settings.folder,
        folder: settings.label,
        provider: settings.provider,
        providers,
        ready: settings.started,
        keep_free: settings.keep_free,
        delete_delay: settings.delete_delay,
    }
}

#[tauri::command(async)]
pub fn connect(app: AppHandle, address: String, key: String) -> Res<Setup> {
    let (address, key) = (address.trim(), key.trim());
    let saved = settings::get(&app).key;
    let key = if key.is_empty() { saved.as_str() } else { key };
    Link::new(&app, address, key)?.quick().check()?;
    settings::change(&app, |s| (s.address, s.key) = (address.into(), key.into()))?;
    app.state::<Worker>().wake();
    Ok(setup(app.clone()))
}

#[derive(Serialize)]
pub struct ListedFolder {
    id: String,
    label: String,
    path: String,
    offered: bool,
    from: String,
}

#[tauri::command(async)]
pub fn folders(app: AppHandle) -> Res<Vec<ListedFolder>> {
    let listed = |f: SyncthingFolder| {
        let offering: Vec<String> = f.others.into_iter().filter(|_| f.offered).map(|device| device.name).collect();
        ListedFolder { id: f.id, label: f.name, path: f.path, offered: f.offered, from: offering.join(", ") }
    };
    Ok(folders::all(&Link::saved(&app)?)?.into_iter().map(listed).collect())
}

#[tauri::command(async)]
pub fn place(app: AppHandle) -> Res<Option<files::Picked>> {
    files::pick(&app)
}

#[tauri::command(async)]
pub fn accept(app: AppHandle) -> Res<()> {
    files::accept(&app)
}

#[derive(Serialize)]
pub struct Plan {
    blocking: Vec<String>,
    notices: Vec<String>,
    leftovers: Vec<String>,
    /// The folder here can send changes to the others.
    sends: bool,
    artwork: ArtworkTypes,
    libraries: Vec<Shown>,
    /// As in `Setup`, for this folder.
    provider: String,
    providers: Vec<Device>,
}

#[tauri::command(async)]
pub fn plan(app: AppHandle, id: String, place: String) -> Res<Plan> {
    let checked = check(&app, &Link::saved(&app)?, &id, &place)?;
    let block = checked.choices.map(|c| c.block().clone()).unwrap_or_default();
    let settings = settings::get(&app);
    let is_ours = settings.folder == id;
    let hidden = |id: &String| Shown { id: id.clone(), shown: false };
    Ok(Plan {
        provider: if is_ours { settings.provider } else { String::new() },
        sends: checked.folder.kind == "sendreceive",
        providers: checked.folder.others,
        artwork: block.artwork,
        libraries: if is_ours { shown(&app, &block)? } else { block.hidden.iter().map(hidden).collect() },
        blocking: checked.blocking,
        notices: checked.notices,
        leftovers: checked.leftovers,
    })
}

/// The device chosen to provide the media of this folder, checked.
fn provider_to_save(app: &AppHandle, chosen: &str, folder: &SyncthingFolder) -> Res<String> {
    match main_device(chosen, &folder.others) {
        Ok(device) => Ok(device.id.clone()),
        // Maybe only for now: the one saved for this folder is kept.
        Err(Error::NotShared) => {
            let before = settings::get(app);
            Ok(if before.folder == folder.id { before.provider } else { String::new() })
        }
        Err(e) => Err(text(e)),
    }
}

#[tauri::command(async)]
pub fn start(
    app: AppHandle,
    id: String,
    place: String,
    artwork: ArtworkTypes,
    hidden: BTreeSet<String>,
    provider: String,
) -> Res<Setup> {
    let link = Link::saved(&app)?;
    let root = root_at(&app, &place)?;
    let checked = check(&app, &link, &id, &place)?;
    if !checked.blocking.is_empty() {
        return Err(checked.blocking.join("\n"));
    }
    let provider = provider_to_save(&app, &provider, &checked.folder)?;
    // Otherwise it is a first start, maybe again after a failure.
    let goes_on = |s: Settings| s.started && s.is_for(&id, &place);
    // Read before taking the turn: it lasts seconds. Without it the files given up would never be queued.
    let other = |choices: &Choices| choices.block().artwork != artwork || choices.block().hidden != hidden;
    let gives_up = goes_on(settings::get(&app)) && checked.choices.as_ref().is_some_and(other);
    let files = if gives_up { with_coming(&app, root.walk()?) } else { Vec::new() };

    let keeper = app.state::<Worker>();
    let turn = keeper.turn();
    let mut choices = saved(&app, &id).or(checked.choices).unwrap_or_else(|| Block::default().into());
    let files = goes_on(settings::get(&app)).then_some(&files[..]);
    choices.start(artwork, hidden, files, time());
    compose(&[], choices.block()).map_err(text)?;
    if checked.folder.offered {
        folders::create(&link, &checked.folder, &place)?;
    }
    // Saved before the settings name the folder: choices are never applied to another one.
    worker::save(&app, &id, &choices)?;
    settings::change(&app, |s| {
        s.started &= s.is_for(&id, &place);
        (s.folder, s.label, s.place) = (id, checked.folder.name, place.clone());
        s.provider = provider;
    })?;
    states::forget_all(&app);
    keeper.change(&app, choices)?;
    keeper.apply(&app)?;
    drop(turn);
    #[cfg(target_os = "android")]
    files::keep_only(&app, &place);
    Ok(setup(app.clone()))
}

/// Artwork and libraries of the folder in use. Like a tick: saved, then applied when Syncthing answers.
#[tauri::command(async)]
pub fn choose(app: AppHandle, artwork: ArtworkTypes, hidden: BTreeSet<String>) -> Res<Setup> {
    let before = settings::get(&app);
    if !before.started {
        return Err("Choose the media folder in the settings first".into());
    }
    // Read before taking the turn: it lasts seconds.
    let files = with_coming(&app, root_at(&app, &before.place)?.walk()?);
    app.state::<Worker>().edit(&app, |choices| {
        // The files would be those of another folder.
        if !settings::get(&app).is_for(&before.folder, &before.place) {
            return Err("The media folder was changed".into());
        }
        let block = Block { artwork, hidden, ..choices.block().clone() };
        compose(&[], &block).map_err(text)?;
        choices.change(block, &files, time());
        Ok(())
    })?;
    Ok(setup(app.clone()))
}

/// For the folder in use, nothing else is changed.
#[tauri::command(async)]
pub fn provider(app: AppHandle, id: String) -> Res<Setup> {
    let folder = settings::get(&app).folder;
    let others = folders::others(&Link::saved(&app)?, &folder)?;
    if others.iter().all(|device| device.id != id) {
        return Err(text(Error::NoProvider));
    }
    settings::change(&app, |s| {
        if s.folder == folder {
            s.provider = id;
        }
    })?;
    app.state::<Worker>().wake();
    Ok(setup(app.clone()))
}

#[tauri::command(async)]
pub fn resume(app: AppHandle) -> Res<States> {
    let keeper = app.state::<Worker>();
    let turn = keeper.turn();
    let mut choices = keeper.choices(&app)?;
    choices.resume();
    keeper.change(&app, choices)?;
    keeper.apply(&app)?;
    drop(turn);
    states::states(app.clone())
}

/// Leaves only our block in the ignore list. `lines` = those the user agreed to remove.
#[tauri::command(async)]
pub fn clean_list(app: AppHandle, lines: Vec<String>) -> Res<()> {
    let keeper = app.state::<Worker>();
    let _turn = keeper.turn();
    // After a failure the usual list is written at once, not at the next try.
    keeper.clean(&app, &lines).inspect_err(|_| keeper.wake())
}

#[tauri::command(async)]
pub fn limits(app: AppHandle, keep_free: f64, delete_delay: f64) -> Res<Setup> {
    if ![keep_free, delete_delay].iter().all(|limit| limit.is_finite() && *limit >= 0.0) {
        return Err("Enter numbers that are not negative".into());
    }
    settings::change(&app, |s| (s.keep_free, s.delete_delay) = (keep_free, delete_delay))?;
    app.state::<Worker>().wake();
    Ok(setup(app.clone()))
}
