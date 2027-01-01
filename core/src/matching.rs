//! Files that nothing asks for: ticked if another device has them, else queued.
//! Those that the choices let in are left alone instead of ticked.
use crate::choices::Choices;
use crate::error::Error;
use crate::ignore::{Block, Tick};
use crate::queue::{is_kept_out, is_visible, Entry, Local};
use std::collections::BTreeSet;

impl Choices {
    /// Neither queued nor kept by the user.
    fn is_open(&self, path: &str) -> bool {
        is_visible(path) && !self.queue.contains_key(path) && !self.kept.contains(path)
    }

    /// Among the files of the media folder, those to look for in the index. `changed` = those that Syncthing counts
    /// as added or changed here: the only ones let in that others may not have.
    pub fn to_match(&self, files: Vec<Local>, changed: &BTreeSet<String>) -> Vec<Local> {
        let is_known = |path: &str| !changed.contains(path) && self.block.lets_in(path);
        files.into_iter().filter(|file| self.is_open(&file.path) && !is_known(&file.path)).collect()
    }

    /// `answers` = these files, and whether another device has the same or, for one that `block` lets in, any
    /// version of it. `block` = the one they were looked for with. Nothing is decided for a file without an answer:
    /// why is returned for one of them.
    pub fn recognise(
        &mut self,
        block: &Block,
        answers: Vec<(Local, Result<bool, String>)>,
        time: i64,
    ) -> Result<Option<String>, Error> {
        if self.block != *block {
            return Err(Error::Changed);
        }
        let (mut same, mut unmatched, mut unsure) = (Vec::new(), Vec::new(), None);
        // Some can have been queued since.
        for (file, answer) in answers.into_iter().filter(|(file, _)| self.is_open(&file.path)) {
            match answer {
                Ok(true) => same.push(file.path),
                Ok(false) => unmatched.push(file.path),
                Err(why) => unsure = Some(why),
            }
        }
        self.matched(same, time);
        self.queue.extend(unmatched.into_iter().map(|path| (path, Entry::unmatched(time))));
        Ok(unsure)
    }

    /// Ticks these files that another device has too, and queues those that no tick lets in, like files given up.
    pub(crate) fn matched(&mut self, mut paths: Vec<String>, time: i64) {
        paths.retain(|path| is_kept_out(&self.block, path));
        let mut block = self.block.clone();
        paths.iter().filter_map(|path| Tick::file(path).ok()).for_each(|tick| block.ticks.tick(tick));
        // The user asked for none of these ticks: what they let in stays kept.
        let kept = std::mem::take(&mut self.kept);
        self.change(block, &[], time);
        self.kept = kept;
        paths.retain(|path| is_kept_out(&self.block, path));
        self.queue.extend(paths.into_iter().map(|path| (path, Entry::new(time))));
    }
}
