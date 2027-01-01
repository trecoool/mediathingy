//! Keeps the user's choices, applies them to the media folder and deletes what is due, on one thread.
use crate::common::{lock, text, Res};
use crate::files::root;
use crate::folders::Synced;
use crate::matching::Matching;
use crate::syncthing::Link;
use crate::{settings, states, store};
use mediathingy_core::ignore::{read, Block, List};
use mediathingy_core::provider::Watch;
use mediathingy_core::{apply, clean, in_force, sweep, Choices, Error, Folder};
use serde::Deserialize;
use std::cell::{Cell, OnceCell, RefCell};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

const FILE: &str = "choices.json";
/// In seconds.
const RETRY: u64 = 30;
const LONGEST_SLEEP: u64 = 600;
/// Syncthing's last progress report can be older than the choices just applied.
const REPORT_AGE: Duration = Duration::from_secs(30);

#[derive(Clone, Default)]
pub struct Now {
    /// None until they are read back from the list, when no saved ones were found.
    pub choices: Option<Choices>,
    /// Something is still to be applied.
    pub pending: bool,
    pub problem: String,
    /// Why some files are not matched yet.
    pub matching: String,
    applied: Option<Instant>,
    /// A video that the choices keep out is being downloaded.
    stray: bool,
}

pub struct Worker {
    /// Held to change the choices or to apply them, never to look at them.
    turn: Mutex<()>,
    now: Mutex<Now>,
    inbox: Sender<()>,
}

#[derive(Deserialize)]
struct Saved {
    folder: String,
    choices: Choices,
}

pub fn save(app: &AppHandle, folder: &str, choices: &Choices) -> Res<()> {
    store::save(app, FILE, &serde_json::json!({ "folder": folder, "choices": choices }))
}

pub fn open(app: &AppHandle) {
    let folder = settings::get(app).folder;
    let saved = store::load::<Saved>(app, FILE).filter(|saved| saved.folder == folder);
    let now = Now { choices: saved.map(|s| s.choices), pending: !folder.is_empty(), ..Now::default() };
    let (inbox, work) = channel();
    let _ = inbox.send(());
    app.manage(Worker { turn: Mutex::new(()), now: Mutex::new(now), inbox });
    let app = app.clone();
    std::thread::spawn(move || app.state::<Worker>().run(&app, &work));
}

/// The choices an existing list stands for, None without our block.
pub fn read_back(list: &List) -> Res<Option<Choices>> {
    Ok(read(list.lines().map_err(text)?).map_err(text)?.map(Choices::from))
}

/// Seconds since 1970.
pub fn time() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs() as i64)
}

pub fn synced(app: &AppHandle) -> Res<Synced<'_>> {
    Ok(Synced { app, link: Link::saved(app)?, id: settings::get(app).folder, root: root(app)? })
}

impl Worker {
    pub fn turn(&self) -> MutexGuard<'_, ()> {
        lock(&self.turn)
    }

    pub fn now(&self) -> Now {
        lock(&self.now).clone()
    }

    pub fn wake(&self) {
        let _ = self.inbox.send(());
    }

    pub fn choices(&self, app: &AppHandle) -> Res<Choices> {
        if settings::get(app).folder.is_empty() {
            return Err("Choose the media folder in the settings first".into());
        }
        match self.now().choices {
            Some(choices) => Ok(choices),
            None => Ok(read_back(&synced(app)?.list()?)?.unwrap_or_else(|| Block::default().into())),
        }
    }

    /// Changes the choices of the user. Nothing is changed when `edit` fails, nor applied when it changes nothing.
    pub fn edit<T>(&self, app: &AppHandle, edit: impl FnOnce(&mut Choices) -> Res<T>) -> Res<T> {
        let _turn = self.turn();
        let before = self.choices(app)?;
        let mut choices = before.clone();
        let result = edit(&mut choices)?;
        if choices != before {
            self.change(app, choices)?;
        }
        Ok(result)
    }

    /// Applies the choices again, stopping the downloads: a video that they keep out is coming.
    pub fn repair(&self) {
        let mut now = lock(&self.now);
        if !now.pending && now.applied.is_some_and(|at| at.elapsed() >= REPORT_AGE) {
            (now.stray, now.pending) = (true, true);
            self.wake();
        }
    }

    /// Saves, shows and wakes the thread. To be called during a turn.
    pub fn change(&self, app: &AppHandle, choices: Choices) -> Res<()> {
        save(app, &settings::get(app).folder, &choices)?;
        let mut now = lock(&self.now);
        (now.choices, now.pending) = (Some(choices), true);
        self.wake();
        Ok(())
    }

    /// To be called during a turn.
    pub fn apply(&self, app: &AppHandle) -> Res<()> {
        self.write(app, None)
    }

    /// The same, removing from the list these lines that are not ours.
    pub fn clean(&self, app: &AppHandle, seen: &[String]) -> Res<()> {
        self.write(app, Some(seen))
    }

    fn write(&self, app: &AppHandle, seen: Option<&[String]>) -> Res<()> {
        let result = self.try_write(app, seen);
        let mut now = lock(&self.now);
        now.pending = result.is_err();
        now.problem = result.clone().err().unwrap_or_default();
        if result.is_ok() {
            (now.applied, now.stray) = (Some(Instant::now()), false);
        }
        result
    }

    fn try_write(&self, app: &AppHandle, seen: Option<&[String]>) -> Res<()> {
        let folder = synced(app)?;
        let mut choices = self.choices(app)?;
        if self.now().stray {
            choices.interrupt();
        }
        let result = match seen {
            None => apply(&mut choices, &folder),
            Some(seen) => clean(&mut choices, &folder, seen),
        };
        lock(&self.now).choices = Some(choices);
        result.map_err(text)?;
        // Not worth a failure: the next time does it.
        let _ = folder.put_in_order();
        if !settings::get(app).started {
            settings::change(app, |s| s.started = true)?;
            #[cfg(target_os = "android")]
            folder.root.hide_from_gallery();
        }
        Ok(())
    }

    fn run(&self, app: &AppHandle, work: &Receiver<()>) {
        let mut matching = Matching::default();
        // Empty folders may be there: at first, those of an earlier time.
        let mut untidy = true;
        loop {
            let _ = work.recv_timeout(self.sleep(app, matching.waiting || untidy));
            let turn = self.turn();
            if self.now().pending && self.apply(app).is_err() {
                continue;
            }
            untidy |= self.sweep(app, &mut matching.watch);
            drop(turn);
            // Without the turn: it can last, and the page does not wait for it.
            if settings::get(app).started {
                untidy = untidy && self.tidy(app).is_err();
                let result = matching.run(app);
                lock(&self.now).matching = result.err().unwrap_or_default();
            }
        }
    }

    /// Until the next try or the next deletion. Not in one go: the clock can change, the device can sleep.
    fn sleep(&self, app: &AppHandle, unfinished: bool) -> Duration {
        let now = self.now();
        let waiting = now.pending || unfinished;
        let due = now.choices.and_then(|c| c.next_due(settings::get(app).delay()));
        let wait = due.map_or(LONGEST_SLEEP, |due| due.saturating_sub(time()).max(0) as u64);
        Duration::from_secs(if waiting { RETRY } else { wait.clamp(RETRY, LONGEST_SLEEP) })
    }

    /// Removes the empty folders. Only while Syncthing is idle: a download creates its folder just before its file.
    /// Syncthing takes one that the list lets in for a deletion by the user: it stays.
    fn tidy(&self, app: &AppHandle) -> Res<()> {
        let (choices, folder) = (self.choices(app)?, synced(app)?);
        in_force(&choices, &folder).map_err(text)?;
        if states::status(app, &folder.id)?.0 != "idle" {
            return Err("Syncthing is busy".into());
        }
        folder.root.remove_empty_folders(&|path| choices.block().lets_in(path));
        Ok(())
    }

    /// Deletes what is due, and tells whether anything was. Tried again later when Syncthing does not answer.
    fn sweep(&self, app: &AppHandle, watch: &mut Watch) -> bool {
        let (Some(mut choices), Ok(folder)) = (self.now().choices, synced(app)) else { return false };
        // The turn is held meanwhile, for one question per file.
        let folder = Synced { link: folder.link.quick(), ..folder };
        let shared = |path: &str| folder.is_shared(path);
        // The index has to be complete to say that no device has the file.
        let (sends, watch) = (OnceCell::new(), RefCell::new(watch));
        let same = |path: &str, let_in: bool| {
            let check = || folder.check_index(&mut watch.borrow_mut()).and_then(|()| folder.sends());
            let sends = sends.get_or_init(check).clone()?;
            folder.root.file(path)?.map_or(Ok(false), |file| folder.has_match(&file, let_in, sends))
        };
        let deleted = Cell::new(false);
        let delete = |path: &str| -> Res<()> {
            folder.root.delete(path)?;
            deleted.set(true);
            states::forget(app, path);
            Ok(())
        };
        let block = choices.block().clone();
        let result = sweep(&mut choices, &folder, &shared, &same, &delete, time(), settings::get(app).delay());
        let mut now = lock(&self.now);
        // Files found on another device were ticked, or the list was changed by someone else: it is written again.
        now.pending |= *choices.block() != block || result == Err(Error::NotApplied);
        now.choices = Some(choices);
        deleted.get()
    }
}
