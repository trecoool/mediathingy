use crate::sample::{index, DATE};
use mediathingy_core::ignore::Tick;
use mediathingy_core::{Db, Error, Source};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::Path;

const LATER: &str = "2024-06-01T00:00:00Z";
const FOG: &str = "<movie><title>The Fog</title></movie>";

/// A device whose index and files can be changed between two updates.
#[derive(Default)]
struct Fake {
    index: BTreeMap<String, (u64, String)>,
    files: BTreeMap<String, String>,
    raw: Option<Result<Vec<u8>, Error>>,
    asked: RefCell<Vec<String>>,
    batches: Cell<usize>,
    told: RefCell<Vec<(usize, usize)>>,
    dies_at: Option<usize>,
}

impl Fake {
    fn announce(&mut self, path: &str, size: u64, date: &str) {
        self.index.insert(path.into(), (size, date.into()));
    }

    fn add(&mut self, path: &str, text: &str, date: &str) {
        self.announce(path, text.len() as u64, date);
        self.files.insert(format!("lib/{path}"), text.into());
    }

    fn asked(&self) -> Vec<String> {
        std::mem::take(&mut self.asked.borrow_mut())
    }
}

impl Source for Fake {
    fn browse(&self, library: &str) -> Result<Vec<u8>, Error> {
        assert_eq!(library, "lib");
        let files: Vec<(&str, u64, &str)> = self.index.iter().map(|(p, (s, d))| (p.as_str(), *s, d.as_str())).collect();
        self.raw.clone().unwrap_or_else(|| Ok(index(&files)))
    }

    fn read_many(&self, paths: &[&str]) -> Vec<Result<Vec<u8>, String>> {
        self.batches.set(self.batches.get() + 1);
        assert_ne!(Some(self.batches.get()), self.dies_at, "killed");
        self.asked.borrow_mut().extend(paths.iter().map(|p| p.to_string()));
        let read = |path: &&str| self.files.get(*path).map(|t| t.clone().into_bytes()).ok_or("not here".into());
        paths.iter().map(read).collect()
    }

    fn reading(&self, _library: &str, done: usize, total: usize) {
        self.told.borrow_mut().push((done, total));
    }
}

fn in_memory() -> Db {
    Db::open(Path::new(":memory:")).unwrap()
}

#[test]
fn lists_the_libraries_that_hold_titles() {
    let (mut db, _) = sample();
    assert_eq!(db.libraries().unwrap(), ["lib"]);
    db.forget("lib").unwrap();
    assert!(db.libraries().unwrap().is_empty());
}

fn sample() -> (Db, Fake) {
    let mut fake = Fake::default();
    fake.announce("Fog/fog.mkv", 1000, DATE);
    fake.add("Fog/fog.nfo", FOG, DATE);
    fake.announce("Rain/rain.mkv", 500, DATE);
    let mut db = in_memory();
    assert_eq!(db.update("lib", &fake), Ok(true));
    (db, fake)
}

fn titles(db: &Db) -> Vec<String> {
    let mut titles: Vec<String> = db.library("lib").unwrap().into_iter().map(|r| r.title).collect();
    titles.sort();
    titles
}

#[test]
fn reads_what_was_stored() {
    let (db, _) = sample();
    assert_eq!(titles(&db), ["Rain", "The Fog"]);
    let detail = db.item("lib/Fog").unwrap();
    assert_eq!(db.library("lib").unwrap().into_iter().find(|r| r.id == "lib/Fog"), Some(detail.row));
    assert_eq!(db.item("lib/Sun"), Err(Error::NotFound("lib/Sun".into())));
    assert!(db.library("other").unwrap().is_empty());
}

#[test]
fn nothing_new_reads_nothing() {
    let (mut db, mut fake) = sample();
    assert_eq!(fake.asked(), ["lib/Fog/fog.nfo"]);
    assert_eq!(db.update("lib", &fake), Ok(false));
    assert!(fake.asked().is_empty());
    let same_moment = "2024-05-01T08:20:30.5Z";
    fake.announce("Fog/fog.nfo", FOG.len() as u64, same_moment);
    assert_eq!(db.update("lib", &fake), Ok(false));
    assert!(fake.asked().is_empty());
}

#[test]
fn a_changed_nfo_is_read_again() {
    let (mut db, mut fake) = sample();
    fake.add("Fog/fog.nfo", "<movie><title>Fogged</title></movie>", LATER);
    assert_eq!(db.update("lib", &fake), Ok(true));
    assert_eq!(titles(&db), ["Fogged", "Rain"]);
}

#[test]
fn an_nfo_not_downloaded_yet_is_retried() {
    let (mut db, mut fake) = sample();
    fake.asked();
    fake.announce("Rain/rain.nfo", 40, DATE);
    assert_eq!(db.update("lib", &fake), Ok(false));
    assert_eq!(db.update("lib", &fake), Ok(false));
    assert_eq!(fake.asked(), ["lib/Rain/rain.nfo", "lib/Rain/rain.nfo"]);
    fake.add("Rain/rain.nfo", "<movie><title>The Rain</title></movie>", DATE);
    assert_eq!(db.update("lib", &fake), Ok(true));
    assert_eq!(titles(&db), ["The Fog", "The Rain"]);
}

#[test]
fn an_old_version_still_on_disk_is_not_taken_for_the_new_one() {
    let (mut db, mut fake) = sample();
    let new = "<movie><title>A longer title</title></movie>";
    fake.announce("Fog/fog.nfo", new.len() as u64, LATER);
    assert_eq!(db.update("lib", &fake), Ok(false));
    fake.files.clear();
    assert_eq!(db.update("lib", &fake), Ok(false));
    assert_eq!(titles(&db), ["Rain", "The Fog"]);
    fake.add("Fog/fog.nfo", new, LATER);
    assert_eq!(db.update("lib", &fake), Ok(true));
    assert_eq!(titles(&db), ["A longer title", "Rain"]);
}

#[test]
fn a_removed_title_goes_away() {
    let (mut db, mut fake) = sample();
    fake.index.retain(|path, _| !path.starts_with("Fog"));
    assert_eq!(db.update("lib", &fake), Ok(true));
    assert_eq!(titles(&db), ["Rain"]);
    assert!(db.item("lib/Fog").is_err());
}

#[test]
fn failures_keep_the_known_titles() {
    let (mut db, mut fake) = sample();
    for (raw, error) in [
        (Err(Error::Source("no answer".into())), Error::Source("no answer".into())),
        (Err(Error::Arriving), Error::Arriving),
        (Ok(b"[]".to_vec()), Error::Emptied("lib".into())),
        (Ok(b"null".to_vec()), Error::Emptied("lib".into())),
    ] {
        fake.raw = Some(raw);
        assert_eq!(db.update("lib", &fake), Err(error));
        assert_eq!(titles(&db).len(), 2);
    }
    fake.raw = Some(Ok(b"<html>".to_vec()));
    assert!(matches!(db.update("lib", &fake), Err(Error::Tree(_))));
    assert_eq!(titles(&db).len(), 2);
    assert_eq!(in_memory().update("lib", &Fake::default()), Ok(false));
    assert!(matches!(db.update("a/b", &fake), Err(Error::BadPath(_))));
}

#[test]
fn files_known_before_their_folders_are_told_apart() {
    let refused = |text: &str| Error::refused(format!("Syncthing: {text} (500 Internal Server Error)"));
    let missing = "could not find child 'Fog' for path 'Fog/fog.mkv' in parent ''";
    assert_eq!(refused(missing), Error::Arriving);
    assert!(!Error::Arriving.to_string().contains("child"));
    for other in ["no such folder", "folder is paused", "could not find device"] {
        assert!(matches!(refused(other), Error::Source(text) if text.contains(other)));
    }
}

#[test]
fn files_that_cannot_be_read_are_not_counted_as_read() {
    let mut fake = Fake::default();
    for i in 0..600 {
        fake.announce(&format!("Film {i}/film.mkv"), 10, DATE);
        fake.announce(&format!("Film {i}/film.nfo"), 10, DATE);
    }
    assert_eq!(in_memory().update("lib", &fake), Ok(true));
    assert!(fake.told.take().is_empty());
}

#[test]
fn many_files_are_read_in_batches() {
    let mut fake = Fake::default();
    for i in 0..600 {
        fake.announce(&format!("Film {i}/film.mkv"), 10, DATE);
        fake.add(&format!("Film {i}/film.nfo"), &format!("<movie><title>Number {i}</title></movie>"), DATE);
    }
    let mut db = in_memory();
    assert_eq!(db.update("lib", &fake), Ok(true));
    assert_eq!(fake.batches.get(), 3);
    assert_eq!(fake.told.take(), [(256, 600), (512, 600)]);
    assert_eq!(db.item("lib/Film 599").unwrap().row.title, "Number 599");
}

#[test]
fn an_interrupted_first_update_goes_on_from_where_it_was() {
    let mut fake = Fake { dies_at: Some(2), ..Fake::default() };
    for i in 0..600 {
        fake.announce(&format!("Film {i}/film.mkv"), 10, DATE);
        fake.add(&format!("Film {i}/film.nfo"), &format!("<movie><title>Number {i}</title></movie>"), DATE);
    }
    let mut db = in_memory();
    let killed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| db.update("lib", &fake)));
    assert!(killed.is_err());
    assert_eq!(fake.asked().len(), 256);
    assert_eq!(fake.told.take(), [(256, 600)]);
    assert_eq!(db.update("lib", &fake), Ok(true));
    assert_eq!(fake.asked().len(), 600 - 256);
    assert_eq!(fake.told.take(), [(512, 600)]);
    assert_eq!(titles(&db).len(), 600);
}

#[test]
fn survives_reopening_and_damage() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("cache.db");
    let (_, fake) = sample();
    let mut db = Db::open(&path).unwrap();
    db.update("lib", &fake).unwrap();

    let reader = Db::open(&path).unwrap();
    assert_eq!(titles(&reader).len(), 2);
    db.forget("lib").unwrap();
    assert!(titles(&reader).is_empty());
    db.update("lib", &fake).unwrap();
    drop((db, reader));
    assert_eq!(titles(&Db::open(&path).unwrap()).len(), 2);

    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.pragma_update(None, "user_version", 999).unwrap();
    drop(raw);
    let mut db = Db::open(&path).unwrap();
    assert!(titles(&db).is_empty());
    assert_eq!(db.update("lib", &fake), Ok(true));
    drop(db);

    std::fs::write(&path, "this is not a database, but it is long enough to be read as one".repeat(100)).unwrap();
    let mut db = Db::open(&path).unwrap();
    assert!(titles(&db).is_empty());
    assert_eq!(db.update("lib", &fake), Ok(true));
}

#[test]
fn finds_the_titles_of_ticks() {
    let mut fake = Fake::default();
    for path in ["Show/Season 1/a.mkv", "Show/Season 2/a.mkv", "Set/Fog (2001)/fog.mkv", "loose.mkv"] {
        fake.announce(path, 10, DATE);
    }
    let mut db = in_memory();
    db.update("lib", &fake).unwrap();
    let titles =
        |ticks: &[Tick]| -> Vec<String> { db.titles_of(ticks).unwrap().into_iter().map(|t| t.row.id).collect() };
    let folder = |path| Tick::folder(path).unwrap();
    let file = |path| Tick::file(path).unwrap();
    assert_eq!(titles(&[folder("lib/Show/Season 1"), file("lib/Show/Season 2/a.mkv")]), ["lib/Show"]);
    assert_eq!(titles(&[file("lib/loose.mkv"), folder("lib/Set/Fog (2001)")]), ["lib/Set/Fog (2001)", "lib/loose.mkv"]);
    assert!(titles(&[folder("lib"), folder("lib/Set"), file("lib/gone.mkv"), folder("other/x")]).is_empty());
}
