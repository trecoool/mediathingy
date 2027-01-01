//! State of what is ticked, as shown on titles, folders and videos.
use crate::ignore::Ticks;
use crate::rows::{Detail, Video};
use serde::Serialize;
use std::collections::BTreeMap;

/// What this device has of a video.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnDisk {
    Missing,
    /// Bytes downloaded so far.
    Partial(u64),
    Here,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Waiting,
    Loading,
    Here,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mark {
    pub state: State,
    pub percent: u64,
    pub ticked: u64,
    pub of: u64,
}

/// By path. Only what is ticked has a mark.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Marks {
    pub titles: BTreeMap<String, Mark>,
    pub groups: BTreeMap<String, Mark>,
    pub videos: BTreeMap<String, Mark>,
}

/// Every ticked video, extras included.
pub fn ticked<'t>(titles: &'t [Detail], ticks: &'t Ticks) -> impl Iterator<Item = &'t Video> {
    titles.iter().flat_map(|t| &t.groups).flat_map(|g| &g.videos).filter(|v| ticks.covers(&v.path))
}

pub fn marks(titles: &[Detail], ticks: &Ticks, on_disk: &dyn Fn(&str) -> OnDisk) -> Marks {
    let mut marks = Marks::default();
    for title in titles {
        let main = title.groups.iter().filter(|g| !g.extra).flat_map(|g| &g.videos);
        marks.titles.extend(mark(&title.row.id, main, ticks, on_disk));
        for group in &title.groups {
            marks.groups.extend(mark(&group.path, &group.videos, ticks, on_disk));
            marks.videos.extend(group.videos.iter().filter_map(|v| mark(&v.path, [v], ticks, on_disk)));
        }
    }
    marks
}

fn mark<'v>(
    path: &str,
    videos: impl IntoIterator<Item = &'v Video>,
    ticks: &Ticks,
    on_disk: &dyn Fn(&str) -> OnDisk,
) -> Option<(String, Mark)> {
    let (mut ticked, mut of, mut here, mut loading) = (0, 0, 0, false);
    let (mut size, mut done) = (0, 0);
    for video in videos {
        of += 1;
        if !ticks.covers(&video.path) {
            continue;
        }
        ticked += 1;
        size += video.size;
        match on_disk(&video.path) {
            OnDisk::Here => (here, done) = (here + 1, done + video.size),
            OnDisk::Partial(bytes) => (loading, done) = (true, done + bytes.min(video.size)),
            OnDisk::Missing => {}
        }
    }
    let state = match (ticked, loading) {
        (0, _) => return None,
        _ if here == ticked => State::Here,
        (_, true) => State::Loading,
        _ => State::Waiting,
    };
    // Sizes can be unknown. Only what is entirely here shows 100.
    let part = (done * 100).checked_div(size).unwrap_or(here * 100 / ticked);
    let percent = if state == State::Here { 100 } else { part.min(99) };
    Some((path.into(), Mark { state, percent, ticked, of }))
}
