//! What a library holds: titles, their folders and files, from Syncthing's index.
use crate::collection::is_collection;
use crate::names::{base_name, is_extras, is_video, natural, parent, stem};
use crate::tree::{self, Node};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct File {
    pub path: String,
    pub size: u64,
    /// As written in the index.
    pub modified: String,
}

/// A folder holding videos directly. For a loose video, the video itself.
#[derive(Debug, Clone, PartialEq)]
pub struct Folder {
    pub path: String,
    pub name: String,
    pub extra: bool,
    pub videos: Vec<File>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Title {
    /// Its folder, or the video when it has none.
    pub id: String,
    pub folders: Vec<Folder>,
    /// Everything but videos.
    pub files: Vec<File>,
}

impl File {
    fn new(folder: &str, node: &Node) -> File {
        let size = u64::try_from(node.size).unwrap_or(0);
        File { path: format!("{folder}/{}", node.name), size, modified: node.modified.clone() }
    }
}

impl Title {
    /// A video directly in the library.
    pub fn is_loose(&self) -> bool {
        self.folders.iter().any(|f| f.path == self.id && f.videos.iter().any(|v| v.path == self.id))
    }

    /// The folder paths are relative to.
    pub fn base(&self) -> &str {
        if self.is_loose() {
            parent(&self.id)
        } else {
            &self.id
        }
    }

    /// Without the extras, unless there is nothing else.
    pub fn main_folders(&self) -> Vec<&Folder> {
        let main: Vec<&Folder> = self.folders.iter().filter(|f| !f.extra).collect();
        if main.is_empty() {
            self.folders.iter().collect()
        } else {
            main
        }
    }

    /// The biggest video of the first folder, the first one if equal.
    pub fn main_video(&self) -> Option<&File> {
        self.main_folders().first()?.videos.iter().rev().max_by_key(|v| v.size)
    }
}

pub fn build(library: &str, nodes: &[Node]) -> Vec<Title> {
    let mut titles = loose(library, nodes);
    for folder in tree::dirs(nodes) {
        add(format!("{library}/{}", folder.name), folder, &mut titles);
    }
    titles
}

fn add(path: String, folder: &Node, titles: &mut Vec<Title>) {
    if is_collection(folder) {
        for sub in folder.dirs().filter(|d| !is_extras(&d.name)) {
            add(format!("{path}/{}", sub.name), sub, titles);
        }
        return;
    }
    let mut title = Title { id: path.clone(), folders: Vec::new(), files: Vec::new() };
    walk(&path, "", folder, false, &mut title);
    if !title.folders.is_empty() {
        title.folders.sort_by_cached_key(|f| (f.extra, natural(&f.path)));
        titles.push(title);
    }
}

fn walk(path: &str, name: &str, folder: &Node, extra: bool, title: &mut Title) {
    let (mut videos, others): (Vec<File>, Vec<File>) =
        folder.files().map(|f| File::new(path, f)).partition(|f| is_video(&f.path));
    title.files.extend(others);
    if !videos.is_empty() {
        videos.sort_by_cached_key(|v| natural(&v.path));
        title.folders.push(Folder { path: path.into(), name: name.into(), extra, videos });
    }
    for sub in folder.dirs() {
        walk(&format!("{path}/{}", sub.name), &sub.name, sub, extra || is_extras(&sub.name), title);
    }
}

/// Videos directly in the library, each with the files named after it.
fn loose(library: &str, nodes: &[Node]) -> Vec<Title> {
    let (videos, others): (Vec<File>, Vec<File>) =
        tree::files(nodes).map(|f| File::new(library, f)).partition(|f| is_video(&f.path));
    if videos.is_empty() {
        return Vec::new();
    }
    let mut named: HashMap<String, Vec<File>> = HashMap::new();
    for file in others {
        let own = stem(&file.path).to_lowercase();
        if let Some((video, _)) = own.rsplit_once('-') {
            named.entry(video.into()).or_default().push(file.clone());
        }
        named.entry(own).or_default().push(file);
    }
    videos
        .into_iter()
        .map(|video| Title {
            id: video.path.clone(),
            files: named.get(&stem(&video.path).to_lowercase()).cloned().unwrap_or_default(),
            folders: vec![Folder { path: video.path.clone(), name: String::new(), extra: false, videos: vec![video] }],
        })
        .collect()
}

/// The files of a title, by lower-case path inside it.
pub struct Own<'a> {
    base: &'a str,
    files: HashMap<String, &'a File>,
}

impl<'a> Own<'a> {
    pub fn new(title: &'a Title) -> Own<'a> {
        let base = title.base();
        let files = title.files.iter().map(|f| (relative(base, &f.path), f)).collect();
        Own { base, files }
    }

    pub fn get(&self, name: &str) -> Option<&'a File> {
        self.files.get(name).copied()
    }

    /// Where a video's companion files are looked up: its lower-case path without extension.
    pub fn stem_of(&self, video: &str) -> String {
        relative(self.base, stem(video))
    }

    /// The `.nfo` named after a video.
    pub fn nfo_of(&self, video: &str) -> Option<&'a File> {
        self.get(&(self.stem_of(video) + ".nfo"))
    }

    /// Prefix of the files of a subfolder: "season 01/", or "" for the title's own folder.
    pub fn inside(&self, folder: &str) -> String {
        if folder.len() <= self.base.len() {
            String::new()
        } else {
            relative(self.base, folder) + "/"
        }
    }
}

fn relative(base: &str, path: &str) -> String {
    path.get(base.len() + 1..).unwrap_or(base_name(path)).to_lowercase()
}
