//! Rules that let the metadata in and keep everything else out, videos included.
use crate::names::IMAGE;
use serde::{Deserialize, Serialize};

/// Artwork types to sync. `.nfo` files always are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Written")]
pub struct ArtworkTypes {
    pub poster: bool,
    pub banner: bool,
}

impl Default for ArtworkTypes {
    fn default() -> Self {
        ArtworkTypes { poster: true, banner: true }
    }
}

/// As found in a list or in saved choices. A former version had two more types: read, then dropped.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    #[serde(default = "yes")]
    poster: bool,
    #[serde(default = "yes")]
    banner: bool,
    #[serde(default, rename = "fanart")]
    _fanart: bool,
    #[serde(default, rename = "logo")]
    _logo: bool,
}

fn yes() -> bool {
    true
}

impl From<Written> for ArtworkTypes {
    fn from(written: Written) -> Self {
        ArtworkTypes { poster: written.poster, banner: written.banner }
    }
}

/// Names used as they are, and the one added to that of a video: "-poster", ".poster".
type Names = (&'static [&'static str], &'static str);

impl ArtworkTypes {
    fn wanted(&self) -> impl Iterator<Item = Names> {
        let all: [(bool, Names); 2] = [
            (self.poster, (&["poster", "folder", "cover", "movie"], "poster")),
            (self.banner, (&["banner"], "banner")),
        ];
        all.into_iter().filter(|(wanted, _)| *wanted).map(|(_, names)| names)
    }

    /// Placed after the ticks: the first matching rule wins.
    pub fn patterns(&self) -> Vec<String> {
        let mut lines = vec![".*".to_string(), "(?i)season*banner.*".into(), "(?i)!*.nfo".into()];
        let images = IMAGE.join(",");
        for (names, suffix) in self.wanted() {
            lines.extend(names.iter().map(|name| format!("(?i)!{name}.{{{images}}}")));
            lines.extend(["-", "."].map(|dash| format!("(?i)!*{dash}{suffix}.{{{images}}}")));
        }
        lines.push("*".into());
        lines
    }

    /// What the patterns do with a path. A folder named like a file counts as one, with all it holds.
    pub(super) fn lets_in(&self, path: &str) -> bool {
        let path = path.to_lowercase();
        let season_banner = |name: &str| name.strip_prefix("season").is_some_and(|rest| rest.contains("banner."));
        if path.split('/').any(|name| name.starts_with('.') || season_banner(name)) {
            return false;
        }
        path.split('/').filter_map(|name| name.rsplit_once('.')).any(|(name, ext)| {
            let added = |suffix: &str| name.strip_suffix(suffix).is_some_and(|video| video.ends_with(['-', '.']));
            let wanted = || self.wanted().any(|(names, suffix)| names.contains(&name) || added(suffix));
            ext == "nfo" || (IMAGE.contains(&ext) && wanted())
        })
    }
}
