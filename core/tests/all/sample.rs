//! Invented libraries, given as paths and turned into an index.
use mediathingy_core::nfo::{self, Nfo};
use mediathingy_core::rows::{detail, Detail};
use mediathingy_core::titles::{build, Title};
use mediathingy_core::tree;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

pub const DATE: &str = "2024-05-01T10:20:30.5+02:00";

#[derive(Default)]
struct Dir {
    files: Vec<Value>,
    dirs: Map<String, Value>,
}

fn nodes(files: &[(&str, u64, &str)]) -> Vec<Value> {
    let mut dir = Dir::default();
    let mut names: Vec<&str> = Vec::new();
    for (path, size, date) in files {
        match path.split_once('/') {
            None => dir.files.push(json!({"name": path, "size": size, "modTime": date, "type": "FILE_INFO_TYPE_FILE"})),
            Some((name, _)) if !names.contains(&name) => names.push(name),
            _ => {}
        }
    }
    for name in names {
        let inside: Vec<(&str, u64, &str)> = files
            .iter()
            .filter_map(|(path, size, date)| Some((path.strip_prefix(name)?.strip_prefix('/')?, *size, *date)))
            .collect();
        dir.dirs.insert(name.into(), json!(nodes(&inside)));
    }
    let folder = |(name, children): (String, Value)| json!({"name": name, "type": "FILE_INFO_TYPE_DIRECTORY", "size": 128, "modTime": DATE, "children": children});
    dir.dirs.into_iter().map(folder).chain(dir.files).collect()
}

pub fn index(files: &[(&str, u64, &str)]) -> Vec<u8> {
    serde_json::to_vec(&nodes(files)).unwrap()
}

/// Titles of a library named "lib"; every file weighs 100.
pub fn titles(files: &[&str]) -> Vec<Title> {
    let files: Vec<(&str, u64, &str)> = files.iter().map(|f| (*f, 100, DATE)).collect();
    build("lib", &tree::parse(&index(&files)).unwrap())
}

pub fn ids(files: &[&str]) -> Vec<String> {
    let mut ids: Vec<String> = titles(files).into_iter().map(|t| t.id).collect();
    ids.sort();
    ids
}

/// The only title of a library, with the content of its `.nfo` files (paths without "lib/").
pub fn only(files: &[&str], nfos: &[(&str, &str)]) -> Detail {
    let titles = titles(files);
    assert_eq!(titles.len(), 1, "{titles:?}");
    let parsed: HashMap<String, Nfo> =
        nfos.iter().map(|(path, text)| (format!("lib/{path}"), nfo::parse(text.as_bytes()))).collect();
    detail(&titles[0], &|path| parsed.get(path), &|_| true)
}

pub fn lines(text: &str) -> Vec<String> {
    text.lines().map(String::from).collect()
}
