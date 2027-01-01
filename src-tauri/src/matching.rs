//! Keeps the media folder equal to the choices: from time to time, looks for files that nothing asks for.
use crate::common::{text, Res};
use crate::queue::check_scanned;
use crate::synced::Synced;
use crate::worker::{synced, time, Worker};
use crate::{parallel, settings};
use mediathingy_core::provider::Watch;
use mediathingy_core::queue::Local;
use mediathingy_core::Choices;
use std::collections::HashSet;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

/// Between two looks at the whole folder when no file waits: it takes seconds.
const PACE: Duration = Duration::from_secs(570);

#[derive(Default)]
pub struct Matching {
    pub watch: Watch,
    /// Syncthing's id of the folder, and its place.
    folder: (String, String),
    last: Option<Instant>,
    /// Some files may still have to be matched.
    pub waiting: bool,
}

/// The files to look for, with the choices they were taken from.
struct Open {
    choices: Choices,
    files: Vec<Local>,
    sends: bool,
}

impl Matching {
    /// The error is why some files are not matched yet.
    pub fn run(&mut self, app: &AppHandle) -> Res<()> {
        let folder = synced(app)?;
        let current = (folder.id.clone(), folder.root.place().to_string());
        if self.folder != current {
            *self = Matching { folder: current, ..Matching::default() };
        }
        if !self.waiting && self.last.is_some_and(|last| last.elapsed() < PACE) {
            return Ok(());
        }
        let result = self.pass(app, &folder);
        (self.waiting, self.last) = (result.is_err(), Some(Instant::now()));
        result
    }

    fn pass(&mut self, app: &AppHandle, folder: &Synced) -> Res<()> {
        if !self.waiting && open(app, folder)?.files.is_empty() {
            return Ok(());
        }
        folder.check_index(&mut self.watch)?;
        check_scanned(app)?;
        let Open { choices, files, sends } = open(app, folder)?;
        let block = choices.block();
        let answers = parallel::map(&files, |file| folder.has_match(file, block.lets_in(&file.path), sends));
        // Another index can have replaced it meanwhile.
        folder.check_index(&mut self.watch)?;
        let answers = files.into_iter().zip(answers).collect();
        let unsure = app.state::<Worker>().edit(app, |choices| {
            check_same(app, folder)?;
            choices.recognise(block, answers, time()).map_err(text)
        })?;
        unsure.map_or(Ok(()), Err)
    }
}

/// Also forgets the files kept that are gone.
fn open(app: &AppHandle, folder: &Synced) -> Res<Open> {
    let keeper = app.state::<Worker>();
    let choices = keeper.choices(app)?;
    let sends = folder.sends()?;
    let changed = folder.changed(sends)?;
    let files = folder.root.walk()?;
    let here: HashSet<&str> = files.iter().map(|file| file.path.as_str()).collect();
    let gone: Vec<String> = choices.kept().iter().filter(|path| !here.contains(path.as_str())).cloned().collect();
    if !gone.is_empty() {
        keeper.edit(app, |choices| {
            check_same(app, folder)?;
            choices.forget(&gone);
            Ok(())
        })?;
    }
    Ok(Open { files: choices.to_match(files, &changed), choices, sends })
}

/// The folder can have changed meanwhile: these files would be those of another one.
fn check_same(app: &AppHandle, folder: &Synced) -> Res<()> {
    if !settings::get(app).is_for(&folder.id, folder.root.place()) {
        return Err("The media folder was changed".into());
    }
    Ok(())
}
