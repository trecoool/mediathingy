//! Tells a folder grouping several titles from a title made of several folders.
//! When in doubt it is one title: a show must never be split into its seasons.
use crate::guess::year_in;
use crate::names::{is_extras, is_video};
use crate::numbering::{episode, is_part};
use crate::tree::Node;

fn has_file(folder: &Node, name: &str) -> bool {
    folder.files().any(|f| f.name.eq_ignore_ascii_case(name))
}

fn holds_video(folder: &Node) -> bool {
    folder.files().any(|f| is_video(&f.name)) || folder.dirs().any(holds_video)
}

pub fn is_collection(folder: &Node) -> bool {
    let described = ["tvshow.nfo", "movie.nfo", "season.nfo"].iter().any(|name| has_file(folder, name));
    if described || folder.files().any(|f| is_video(&f.name)) || year_in(&folder.name).is_some() {
        return false;
    }
    let parts: Vec<&Node> = folder.dirs().filter(|d| !is_extras(&d.name) && holds_video(d)).collect();
    if parts.iter().any(|p| is_piece(p)) {
        return false;
    }
    let titles = parts.iter().filter(|p| is_title(p)).count();
    titles > 0 && titles * 2 >= parts.len()
}

/// Season, disc or story arc.
fn is_piece(folder: &Node) -> bool {
    let episodes = || folder.files().any(|f| is_video(&f.name) && episode(&f.name).is_some());
    is_part(&folder.name) || has_file(folder, "season.nfo") || (!has_file(folder, "tvshow.nfo") && episodes())
}

fn is_title(folder: &Node) -> bool {
    let videos = folder.files().filter(|f| is_video(&f.name)).count();
    has_file(folder, "tvshow.nfo")
        || has_file(folder, "movie.nfo")
        || (videos <= 1 && year_in(&folder.name).is_some())
        || is_collection(folder)
}
