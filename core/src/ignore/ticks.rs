//! What the user wants on this device: folders of videos and single videos.
use crate::error::Error;
use crate::names::{ext, is_video, parent, stem, SUBTITLE, VIDEO};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    /// Every video directly in a folder.
    #[serde(rename = "v")]
    Folder,
    #[serde(rename = "f")]
    File,
}

/// Only built from a checked path, so that it always gives harmless ignore lines.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "Unchecked")]
pub struct Tick {
    path: String,
    kind: Kind,
}

#[derive(Deserialize)]
struct Unchecked {
    path: String,
    kind: Kind,
}

impl TryFrom<Unchecked> for Tick {
    type Error = Error;

    fn try_from(tick: Unchecked) -> Result<Tick, Error> {
        match tick.kind {
            Kind::Folder => Tick::folder(&tick.path),
            Kind::File => Tick::file(&tick.path),
        }
    }
}

/// Relative, without "." or "..", and free of anything that could end an ignore line.
pub(crate) fn check(path: &str) -> Result<String, Error> {
    let odd = |c: char| c.is_control() || c == '\u{2028}' || c == '\u{2029}';
    if path.contains(odd) || path.split('/').any(|part| ["", ".", ".."].contains(&part)) {
        return Err(Error::BadPath(path.into()));
    }
    Ok(path.into())
}

pub(super) fn escape(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for c in path.chars() {
        if r"\*?[]{}".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

impl Tick {
    pub fn folder(path: &str) -> Result<Tick, Error> {
        Ok(Tick { path: check(path)?, kind: Kind::Folder })
    }

    pub fn file(path: &str) -> Result<Tick, Error> {
        if !is_video(path) {
            return Err(Error::BadPath(path.into()));
        }
        Ok(Tick { path: check(path)?, kind: Kind::File })
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The videos, and their subtitles.
    pub(super) fn patterns(&self) -> Vec<String> {
        let subtitles = SUBTITLE.join(",");
        match self.kind {
            Kind::Folder => vec![format!("(?i)!/{}/*.{{{},{subtitles}}}", escape(&self.path), VIDEO.join(","))],
            Kind::File => vec![
                format!("!/{}", escape(&self.path)),
                format!("(?i)!/{}*.{{{subtitles}}}", escape(stem(&self.path))),
            ],
        }
    }

    /// What the patterns do. `lower` = the path in lower case.
    pub(crate) fn lets_in(&self, path: &str, lower: &str) -> bool {
        let own = |start: &str| lower.strip_prefix(&start.to_lowercase()).and_then(|rest| rest.split('/').next());
        match self.kind {
            Kind::Folder => own(&format!("{}/", self.path)).is_some_and(is_media),
            Kind::File => {
                let is_video =
                    path.strip_prefix(&self.path).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
                is_video || own(stem(&self.path)).is_some_and(is_subtitle)
            }
        }
    }
}

fn is_subtitle(name: &str) -> bool {
    SUBTITLE.contains(&ext(name).as_str())
}

fn is_media(name: &str) -> bool {
    VIDEO.contains(&ext(name).as_str()) || is_subtitle(name)
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ticks(BTreeSet<Tick>);

impl Ticks {
    pub fn iter(&self) -> impl Iterator<Item = &Tick> {
        self.0.iter()
    }

    pub(super) fn insert(&mut self, tick: Tick) {
        self.0.insert(tick);
    }

    fn has(&self, kind: Kind, path: &str) -> bool {
        self.0.contains(&Tick { path: path.into(), kind })
    }

    /// Whether a video is wanted, by itself or through its folder.
    pub fn covers(&self, video: &str) -> bool {
        self.has(Kind::File, video) || self.has(Kind::Folder, parent(video))
    }

    /// Whether everything the others let in still is.
    pub(super) fn includes(&self, others: &Ticks) -> bool {
        others.iter().all(|tick| match tick.kind {
            Kind::Folder => self.0.contains(tick),
            Kind::File => self.covers(&tick.path),
        })
    }

    /// Drops the ticks inside these libraries.
    pub(crate) fn leave(&mut self, libraries: &BTreeSet<String>) {
        self.0.retain(|tick| tick.path.split('/').next().is_none_or(|library| !libraries.contains(library)));
    }

    /// Whether a tick lets this file in: a video or a subtitle.
    pub(super) fn lets_in(&self, path: &str) -> bool {
        let lower = path.to_lowercase();
        path.split('/').any(is_media) && self.0.iter().any(|tick| tick.lets_in(path, &lower))
    }

    /// A folder replaces the ticks of its files; a file of a ticked folder adds nothing.
    pub fn tick(&mut self, tick: Tick) {
        match tick.kind {
            Kind::Folder => self.drop_files(&tick.path),
            Kind::File if self.has(Kind::Folder, parent(&tick.path)) => return,
            Kind::File => {}
        }
        self.0.insert(tick);
    }

    /// `siblings` = every video directly in the folder: they stay ticked when one leaves a ticked folder.
    pub fn untick(&mut self, tick: &Tick, siblings: &[&str]) -> Result<(), Error> {
        if tick.kind == Kind::Folder {
            self.0.remove(tick);
            self.drop_files(&tick.path);
            return Ok(());
        }
        let folder = parent(&tick.path);
        if self.has(Kind::Folder, folder) {
            if !siblings.contains(&tick.path.as_str()) {
                return Err(Error::UnknownFile(tick.path.clone()));
            }
            let others = siblings.iter().filter(|s| **s != tick.path && parent(s) == folder);
            let others: Vec<Tick> = others.filter_map(|s| Tick::file(s).ok()).collect();
            self.0.remove(&Tick { path: folder.into(), kind: Kind::Folder });
            self.0.extend(others);
        }
        self.0.remove(tick);
        Ok(())
    }

    fn drop_files(&mut self, folder: &str) {
        self.0.retain(|t| t.kind != Kind::File || parent(&t.path) != folder);
    }
}
