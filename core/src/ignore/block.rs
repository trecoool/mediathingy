//! The managed block: read it, or compose the whole list with it on top.
//!
//! Ticks come first, each as a comment followed by its patterns, then the hidden libraries, then the filter.
use super::filter::ArtworkTypes;
use super::list::line_for;
use super::ticks::{check, Kind, Tick, Ticks};
use crate::error::Error;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const BEGIN: &str = "// >>> mediathingy";
pub const END: &str = "// <<< mediathingy";
const FOLDER: &str = "// tick v ";
const FILE: &str = "// tick f ";
const HIDDEN: &str = "// skip ";
const FILTER: &str = "// filter ";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub ticks: Ticks,
    /// Libraries of which nothing comes, except what is ticked.
    pub hidden: BTreeSet<String>,
    pub artwork: ArtworkTypes,
}

impl Block {
    /// Whether this file is wanted here: the answer of the patterns, whatever kind of file it is.
    pub fn lets_in(&self, path: &str) -> bool {
        let hidden = || path.split_once('/').is_some_and(|(library, _)| self.hidden.contains(library));
        self.ticks.lets_in(path) || (!hidden() && self.artwork.lets_in(path))
    }

    /// Whether everything the other lets in still is.
    pub(crate) fn includes(&self, other: &Block) -> bool {
        let artwork = self.artwork.patterns();
        self.ticks.includes(&other.ticks)
            && self.hidden.is_subset(&other.hidden)
            && other.artwork.patterns().iter().all(|pattern| artwork.contains(pattern))
    }

    /// Whether a list lets in nothing that this block keeps out. In doubt, no: only a list starting with
    /// an exact block of ours is understood.
    pub(crate) fn includes_list(&self, lines: &[String]) -> bool {
        let Ok(Some(found)) = read(lines) else { return false };
        self.includes(&found) && render(&found).is_ok_and(|block| lines.starts_with(&block))
    }
}

/// None when the list has no block.
pub fn read(lines: &[String]) -> Result<Option<Block>, Error> {
    let find = |marker: &str| -> Vec<usize> {
        lines.iter().enumerate().filter(|(_, line)| line.trim() == marker).map(|(i, _)| i).collect()
    };
    match (&find(BEGIN)[..], &find(END)[..]) {
        ([], []) => Ok(None),
        ([begin], [end]) if begin < end => parse(&lines[begin + 1..*end]).map(Some),
        _ => Err(Error::Markers),
    }
}

/// Only the comments count: the patterns follow from them.
fn parse(lines: &[String]) -> Result<Block, Error> {
    let mut block = Block::default();
    for line in lines.iter().map(|line| line.trim()) {
        let bad = || Error::BadLine(line.into());
        let text = |json: &str| serde_json::from_str::<String>(json).map_err(|_| bad());
        if let Some(json) = line.strip_prefix(FOLDER) {
            block.ticks.insert(Tick::folder(&text(json)?)?);
        } else if let Some(json) = line.strip_prefix(FILE) {
            block.ticks.insert(Tick::file(&text(json)?)?);
        } else if let Some(json) = line.strip_prefix(HIDDEN) {
            block.hidden.insert(library(&text(json)?)?);
        } else if let Some(json) = line.strip_prefix(FILTER) {
            block.artwork = serde_json::from_str(json).map_err(|_| bad())?;
        } else if ["// tick", "// skip", "// filter"].iter().any(|start| line.starts_with(start)) {
            return Err(bad());
        }
    }
    Ok(block)
}

fn library(name: &str) -> Result<String, Error> {
    if name.contains('/') {
        return Err(Error::BadPath(name.into()));
    }
    check(name)
}

fn render(block: &Block) -> Result<Vec<String>, Error> {
    let mut lines = vec![BEGIN.to_string()];
    for tick in block.ticks.iter() {
        let prefix = if tick.kind() == Kind::Folder { FOLDER } else { FILE };
        lines.push(format!("{prefix}{}", serde_json::to_string(tick.path())?));
        lines.extend(tick.patterns());
    }
    for name in &block.hidden {
        lines.push(format!("{HIDDEN}{}", serde_json::to_string(&library(name)?)?));
        // The last slash protects a name ending with a space: Syncthing trims the lines.
        lines.push(line_for(name) + "/");
    }
    lines.push(format!("{FILTER}{}", serde_json::to_string(&block.artwork)?));
    lines.extend(block.artwork.patterns());
    lines.push(END.into());
    if read(&lines)?.as_ref() != Some(block) {
        return Err(Error::Markers);
    }
    Ok(lines)
}

/// The list to write: the block first, where its rules win, then every line that is not ours.
pub fn compose(lines: &[String], block: &Block) -> Result<Vec<String>, Error> {
    // It changes the escape character of the whole list and has to stay on top.
    if lines.iter().any(|line| line.trim().starts_with("#escape")) {
        return Err(Error::EscapeChanged);
    }
    Ok([render(block)?, others(lines)].concat())
}

/// Rules that have no effect below the block.
pub fn overruled(lines: &[String]) -> Vec<String> {
    leftovers(lines).into_iter().filter(|line| !line.starts_with("//")).collect()
}

/// Every line that is not ours, comments included.
pub fn leftovers(lines: &[String]) -> Vec<String> {
    others(lines).into_iter().filter(|line| !line.is_empty()).collect()
}

/// Without any block or lone marker, trimmed as Syncthing does.
fn others(lines: &[String]) -> Vec<String> {
    let mut kept = Vec::new();
    let mut begin = None;
    for line in lines.iter().map(|line| line.trim()) {
        match line {
            BEGIN => begin = Some(kept.len()),
            END => kept.truncate(begin.take().unwrap_or(kept.len())),
            _ => kept.push(line.to_string()),
        }
    }
    kept
}
