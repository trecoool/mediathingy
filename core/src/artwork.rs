//! Which image files illustrate a title and its seasons, given as references.
use crate::names::{is_image, IMAGE};
use crate::numbering::season;
use crate::rows::reference;
use crate::titles::{Folder, Own, Title};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Artwork {
    pub poster: Option<String>,
    pub banner: Option<String>,
}

/// Picks among the files of one title; `shown` refuses images that are not on this device.
pub struct Images<'a> {
    pub own: &'a Own<'a>,
    pub shown: &'a dyn Fn(&str) -> bool,
}

impl Images<'_> {
    fn pick(&self, names: &[String]) -> Option<String> {
        let files = names.iter().flat_map(|name| IMAGE.iter().map(move |ext| format!("{name}.{ext}")));
        let mut found = files.filter_map(|name| self.own.get(&name));
        found.find(|f| is_image(&f.path) && (self.shown)(&f.path)).map(reference)
    }

    pub fn of_title(&self, title: &Title) -> Artwork {
        let video = title.main_video().map(|v| self.own.stem_of(&v.path)).unwrap_or_default();
        // "-poster" = named after the video.
        let pick = |names: &[&str]| {
            let full = |name: &&str| if name.starts_with('-') { format!("{video}{name}") } else { name.to_string() };
            self.pick(&names.iter().map(full).collect::<Vec<_>>())
        };
        Artwork {
            poster: pick(&["poster", "folder", "-poster", "cover", "season01-poster", "movie"]),
            banner: pick(&["banner", "-banner"]),
        }
    }

    /// Season poster kept beside the seasons, else the one inside the folder.
    pub fn of_folder(&self, folder: &Folder) -> Option<String> {
        let inside = self.own.inside(&folder.path);
        if inside.is_empty() {
            return None;
        }
        let mut names = Vec::new();
        if let Some(number) = season(&folder.name).filter(|_| !folder.extra) {
            if number == 0 {
                names.push("season-specials-poster".into());
            }
            for name in [format!("season{number:02}-poster"), format!("season{number}-poster")] {
                names.push(format!("{inside}{name}"));
                names.push(name);
            }
            names.sort_by_key(|n| n.contains('/'));
        }
        names.extend(["poster", "folder", "cover"].map(|name| format!("{inside}{name}")));
        self.pick(&names)
    }
}
