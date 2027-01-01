//! Answers given to the page, in this shape. Absent text is "", absent number or image is null.
use crate::artwork::Images;
use crate::dates::{seconds, timestamp};
use crate::guess::title_and_year;
use crate::names::{base_name, stem};
use crate::nfo::{More, Nfo};
use crate::numbering;
use crate::titles::{File, Folder, Own, Title};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    /// Path of the title's folder, or of the video when it has no folder of its own.
    pub id: String,
    pub title: String,
    pub year: Option<u32>,
    pub original: String,
    pub sort: String,
    /// To give to `image`, see `reference`.
    pub poster: Option<String>,
    /// `YYYY-MM-DD HH:MM:SS`, like `latest`.
    pub added: String,
    pub latest: String,
    /// `YYYY-MM-DD`, or a year.
    pub released: String,
    /// 0 to 10.
    pub rating: Option<f64>,
    /// 0 to 100.
    pub critic: Option<f64>,
    pub parental: String,
    /// In minutes.
    pub runtime: Option<u32>,
    /// Videos, extras left out, and their bytes: 0 when the sender ignores them.
    pub count: usize,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Detail {
    #[serde(flatten)]
    pub row: Row,
    pub plot: String,
    pub genres: Vec<String>,
    pub directors: Vec<String>,
    #[serde(flatten)]
    pub more: More,
    pub banner: Option<String>,
    pub groups: Vec<Group>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Group {
    /// Of the folder, or of the video itself when it is loose: then ticked as a file.
    pub path: String,
    /// "" for videos directly in the title's folder.
    pub name: String,
    pub season: Option<u32>,
    pub extra: bool,
    pub poster: Option<String>,
    pub videos: Vec<Video>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Video {
    pub path: String,
    pub file: String,
    pub title: String,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub plot: String,
    pub size: u64,
}

/// Names one version of an image, `<size>-<seconds>/<path>`: a replaced file has another one.
pub fn reference(image: &File) -> String {
    format!("{}-{}/{}", image.size, seconds(&image.modified).unwrap_or_default(), image.path)
}

/// Size and path of an image, from its reference.
pub fn referred(reference: &str) -> Option<(u64, &str)> {
    let (version, path) = reference.split_once('/')?;
    Some((version.split_once('-')?.0.parse().ok()?, path))
}

/// `.nfo` files that can describe the title itself, best first.
fn main_nfos<'a>(title: &Title, own: &Own<'a>) -> Vec<&'a File> {
    let main = title.main_video().and_then(|v| own.nfo_of(&v.path));
    [own.get("tvshow.nfo"), main, own.get("movie.nfo")].into_iter().flatten().collect()
}

/// Every `.nfo` the title needs.
pub fn nfo_files(title: &Title) -> Vec<&File> {
    let own = Own::new(title);
    let mut files = main_nfos(title, &own);
    files.extend(title.folders.iter().flat_map(|f| &f.videos).filter_map(|v| own.nfo_of(&v.path)));
    files
}

/// `nfo` gives a file already read, `shown` tells whether an image is on this device.
pub fn detail<'n>(title: &Title, nfo: &dyn Fn(&str) -> Option<&'n Nfo>, shown: &dyn Fn(&str) -> bool) -> Detail {
    let own = Own::new(title);
    let images = Images { own: &own, shown };
    let art = images.of_title(title);

    let known: Vec<&Nfo> = main_nfos(title, &own).iter().filter_map(|f| nfo(&f.path)).collect();
    // An episode never names the show it belongs to by its own title.
    let mut whole = known.iter().filter(|n| title.is_loose() || !n.is_episode);
    let about = whole.clone().find(|n| !n.title.is_empty()).or(whole.next()).map(|n| (*n).clone()).unwrap_or_default();
    let show = known.iter().map(|n| n.show.as_str()).find(|s| !s.is_empty()).unwrap_or_default();

    let folder = base_name(&title.id);
    let (guessed, guessed_year) = title_and_year(if title.is_loose() { stem(folder) } else { folder });
    let name = [about.title.as_str(), show, &guessed].into_iter().find(|n| !n.is_empty()).unwrap_or(folder).to_string();
    let year = about.year.or(guessed_year);

    let every = title.folders.iter().flat_map(|f| &f.videos);
    let latest = every.map(|v| timestamp(&v.modified)).max().unwrap_or_default();
    let main = || title.main_folders().into_iter().flat_map(|f| &f.videos);
    let or = |first: String, second: String| if first.is_empty() { second } else { first };
    Detail {
        row: Row {
            id: title.id.clone(),
            title: name,
            year,
            original: about.original,
            sort: about.sort,
            poster: art.poster,
            added: or(about.added, latest.clone()),
            latest,
            released: or(about.released, year.map(|y| y.to_string()).unwrap_or_default()),
            rating: about.rating,
            critic: about.critic,
            parental: about.parental,
            runtime: about.runtime,
            count: main().count(),
            size: main().map(|v| v.size).sum(),
        },
        plot: about.plot,
        genres: about.genres,
        directors: about.directors,
        more: about.more,
        banner: art.banner,
        groups: title.folders.iter().map(|f| group(f, &own, &images, nfo)).collect(),
    }
}

fn group<'n>(folder: &Folder, own: &Own, images: &Images, nfo: &dyn Fn(&str) -> Option<&'n Nfo>) -> Group {
    let videos: Vec<Video> =
        folder.videos.iter().map(|v| video(v, own.nfo_of(&v.path).and_then(|f| nfo(&f.path)))).collect();
    let shared = videos.first().and_then(|v| v.season).filter(|s| videos.iter().all(|v| v.season == Some(*s)));
    Group {
        path: folder.path.clone(),
        name: folder.name.clone(),
        season: if folder.extra { None } else { numbering::season(&folder.name).or(shared) },
        extra: folder.extra,
        poster: images.of_folder(folder),
        videos,
    }
}

fn video(file: &File, nfo: Option<&Nfo>) -> Video {
    let written = numbering::episode(base_name(&file.path));
    Video {
        path: file.path.clone(),
        file: base_name(&file.path).to_string(),
        title: nfo.map(|n| n.title.clone()).unwrap_or_default(),
        season: nfo.and_then(|n| n.season).or(written.map(|(season, _)| season)),
        episode: nfo.and_then(|n| n.episode).or(written.map(|(_, episode)| episode)),
        plot: nfo.map(|n| n.plot.clone()).unwrap_or_default(),
        size: file.size,
    }
}
