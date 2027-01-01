//! Files waiting to be deleted, and those only kept out. Times are in seconds since 1970.
use crate::choices::Choices;
use crate::error::Error;
use crate::ignore::{check, Block};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// When it was queued. None = the user does not want to wait.
    pub(crate) since: Option<i64>,
    /// Why the last try failed, "" if none.
    pub error: String,
    /// The user chose this very file: not checked again before the deletion.
    #[serde(default)]
    pub(crate) asked: bool,
    /// No other device had it: checked again before the deletion. The only files that can go although the block
    /// lets them in.
    #[serde(default)]
    pub(crate) unmatched: bool,
}

impl Entry {
    pub(crate) fn new(time: i64) -> Entry {
        Entry { since: Some(time), error: String::new(), asked: false, unmatched: false }
    }

    pub(crate) fn unmatched(time: i64) -> Entry {
        Entry { unmatched: true, ..Entry::new(time) }
    }

    /// When it can be deleted: 0 = at once.
    pub fn due(&self, delay: i64) -> i64 {
        self.since.map_or(0, |since| since.saturating_add(delay))
    }

    /// Otherwise it leaves the queue: it is wanted.
    pub(crate) fn can_go(&self, block: &Block, path: &str) -> bool {
        is_visible(path) && (self.unmatched || !block.lets_in(path))
    }
}

/// A file on this device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Local {
    pub path: String,
    pub size: u64,
    /// Seconds since 1970, None if unknown.
    #[serde(skip)]
    pub modified: Option<i64>,
}

/// Inside the folder, and not a hidden file of Syncthing or of the system.
pub(crate) fn is_visible(path: &str) -> bool {
    check(path).is_ok() && !path.split('/').any(|name| name.starts_with('.'))
}

/// Kept out by the block, whether it is queued or not.
pub(crate) fn is_kept_out(block: &Block, path: &str) -> bool {
    is_visible(path) && !block.lets_in(path)
}

impl Choices {
    pub fn queue(&self) -> &BTreeMap<String, Entry> {
        &self.queue
    }

    /// When the first queued file can be deleted. In the past for one that failed.
    pub fn next_due(&self, delay: i64) -> Option<i64> {
        self.queue.values().map(|entry| entry.due(delay)).min()
    }

    /// How many files go at the next check, without those that failed.
    pub fn going(&self, delay: i64, time: i64) -> usize {
        self.queue.values().filter(|entry| entry.error.is_empty() && entry.due(delay) <= time).count()
    }

    /// Files that the user keeps, some maybe gone.
    pub fn kept(&self) -> &BTreeSet<String> {
        &self.kept
    }

    /// Queues files that are kept out, from now on if only the app had. `now` = do not wait. A file let in has to
    /// be queued or kept by the user already.
    pub fn delete_files(&mut self, paths: &[String], now: bool, time: i64) -> Result<(), Error> {
        let queued = |path: &str| self.queue.get(path).is_some_and(|entry| entry.can_go(&self.block, path));
        let kept = |path: &str| is_visible(path) && self.kept.contains(path);
        if let Some(path) = paths.iter().find(|path| !is_kept_out(&self.block, path) && !queued(path) && !kept(path)) {
            return Err(Error::NotToDelete(path.clone()));
        }
        for path in paths {
            self.kept.remove(path);
            // One let in is still checked: it could be a wanted one by now.
            let asked = !self.block.lets_in(path);
            let entry = self.queue.entry(path.clone()).or_insert_with(|| Entry::new(time));
            if asked && !entry.asked {
                *entry = Entry::new(time);
            }
            (entry.asked, entry.unmatched) = (asked, !asked);
            if now {
                (entry.since, entry.error) = (None, String::new());
            }
        }
        Ok(())
    }

    /// Takes files out of the queue, for good.
    pub fn keep(&mut self, paths: &[String]) {
        for path in paths.iter().filter(|path| self.queue.remove(*path).is_some()) {
            self.kept.insert(path.clone());
        }
    }

    /// These files are not on this device any more.
    pub fn forget(&mut self, gone: &[String]) {
        self.kept.retain(|path| !gone.contains(path));
    }
}
