//! What the user chose, saved by the app: the reference for the ignore list and for deletions.
use crate::error::Error;
use crate::ignore::{ArtworkTypes, Block, Kind, Tick};
use crate::names::is_video;
use crate::queue::{is_kept_out, Entry, Local};
use crate::rows::{Detail, Video};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choices {
    pub(crate) block: Block,
    /// Files to delete, by path. One that the block lets in is there only if it is unmatched.
    pub(crate) queue: BTreeMap<String, Entry>,
    /// Something is wanted no more: running downloads have to be stopped.
    pub(crate) taking_away: bool,
    /// The folder is to run once the choices are applied.
    pub(crate) resume: bool,
    /// Files on this device that the user keeps although nothing asks for them.
    #[serde(default)]
    pub(crate) kept: BTreeSet<String>,
}

/// The very first choices, or those read back from an existing list: nothing was wanted before.
impl From<Block> for Choices {
    fn from(mut block: Block) -> Self {
        block.ticks.leave(&block.hidden);
        Choices { block, queue: BTreeMap::new(), taking_away: false, resume: false, kept: BTreeSet::new() }
    }
}

fn videos(titles: &[Detail]) -> impl Iterator<Item = &Video> {
    titles.iter().flat_map(|t| &t.groups).flat_map(|g| &g.videos)
}

/// A loose video is ticked as a file only: its "folder" is the whole library.
fn check_units(units: &[Tick], titles: &[Detail]) -> Result<(), Error> {
    let is_folder = |path: &str| {
        let mut groups = titles.iter().flat_map(|t| &t.groups);
        groups.any(|g| g.path == path && g.videos.iter().all(|v| v.path != path))
    };
    let known = |unit: &Tick| match unit.kind() {
        Kind::Folder => is_folder(unit.path()),
        Kind::File => videos(titles).any(|v| v.path == unit.path()),
    };
    match units.iter().find(|unit| !known(unit)) {
        Some(unit) => Err(Error::UnknownFile(unit.path().into())),
        None => Ok(()),
    }
}

impl Choices {
    pub fn block(&self) -> &Block {
        &self.block
    }

    /// The block with these units ticked. `titles` = those holding the units, from `Db::titles_of`.
    pub fn with(&self, units: &[Tick], titles: &[Detail]) -> Result<Block, Error> {
        check_units(units, titles)?;
        let mut block = self.block.clone();
        units.iter().for_each(|unit| block.ticks.tick(unit.clone()));
        Ok(block)
    }

    /// `files` = those on this device in the folders of the units. The ones queued are returned: when a video
    /// leaves a ticked folder, the subtitles of no video there are only kept out.
    pub fn untick<'f>(
        &mut self,
        units: &[Tick],
        titles: &[Detail],
        files: &'f [Local],
        time: i64,
    ) -> Result<Vec<&'f Local>, Error> {
        check_units(units, titles)?;
        // The titles can be older than what is on the disk.
        let on_disk = files.iter().map(|f| f.path.as_str()).filter(|path| is_video(path));
        let siblings: Vec<&str> = videos(titles).map(|v| v.path.as_str()).chain(on_disk).collect();
        let mut block = self.block.clone();
        units.iter().try_for_each(|unit| block.ticks.untick(unit, &siblings))?;
        let own = |f: &&Local| units.iter().any(|unit| unit.lets_in(&f.path, &f.path.to_lowercase()));
        Ok(self.change(block, files.iter().filter(own), time))
    }

    /// The only way to change the block. Among `files`, those on this device where the change can matter,
    /// the ones wanted no more are queued and returned. What is wanted again leaves the queue, unless it is
    /// unmatched.
    pub fn change<'f>(
        &mut self,
        mut block: Block,
        files: impl IntoIterator<Item = &'f Local>,
        time: i64,
    ) -> Vec<&'f Local> {
        block.ticks.leave(&block.hidden);
        let leaves = |file: &&Local| self.block.lets_in(&file.path) && is_kept_out(&block, &file.path);
        let leaving: Vec<&Local> = files.into_iter().filter(leaves).collect();
        self.taking_away |= !block.includes(&self.block);
        let before = std::mem::replace(&mut self.block, block);
        self.queue.retain(|path, entry| entry.can_go(&self.block, path));
        // Asked for by now: like any other file.
        self.kept.retain(|path| before.lets_in(path) || !self.block.lets_in(path));
        for file in &leaving {
            self.kept.remove(&file.path);
            self.queue.entry(file.path.clone()).or_insert_with(|| Entry::new(time));
        }
        leaving
    }

    /// Stops what the folder may be downloading, then applies. `files` = None at a first start, again after a
    /// failure or at another place: the folder will run, and nothing stays queued or kept.
    pub fn start(&mut self, artwork: ArtworkTypes, hidden: BTreeSet<String>, files: Option<&[Local]>, time: i64) {
        let block = Block { artwork, hidden, ..self.block.clone() };
        match files {
            Some(files) => drop(self.change(block, files, time)),
            None => *self = Choices { resume: true, ..block.into() },
        }
        self.taking_away = true;
    }

    /// The folder runs after the next `apply`, even if the user paused it.
    pub fn resume(&mut self) {
        self.resume = true;
    }

    /// Downloads are stopped at the next `apply`, even if the list is right.
    pub fn interrupt(&mut self) {
        self.taking_away = true;
    }
}
