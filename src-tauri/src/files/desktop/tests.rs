use super::Root;
use std::ffi::OsStr;
use std::fs::{self, Permissions};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;
use tempfile::TempDir;

/// A media folder in use, next to a folder that is not ours.
struct Sample {
    all: TempDir,
    root: Root,
}

impl Sample {
    fn new() -> Sample {
        let all = tempfile::tempdir().unwrap();
        let root = Root { place: all.path().join("media").to_str().unwrap().into() };
        let sample = Sample { all, root };
        for file in ["media/.stfolder/x", "media/Films/A/a.mkv", "media/Films/A/a.srt", "media/b.mkv", "other/c.mkv"] {
            sample.write(file);
        }
        sample
    }

    fn at(&self, path: &str) -> std::path::PathBuf {
        self.all.path().join(path)
    }

    fn write(&self, path: &str) {
        fs::create_dir_all(self.at(path).parent().unwrap()).unwrap();
        fs::write(self.at(path), path).unwrap();
    }

    fn link(&self, to: &str, from: &str) {
        symlink(self.at(to), self.at(from)).unwrap();
    }

    fn walked(&self) -> Vec<String> {
        let mut paths: Vec<_> = self.root.walk().unwrap().into_iter().map(|file| file.path).collect();
        paths.sort();
        paths
    }
}

const FILES: [&str; 3] = ["Films/A/a.mkv", "Films/A/a.srt", "b.mkv"];

#[test]
fn files_and_their_sizes() {
    let sample = Sample::new();
    sample.write("media/Films/.hidden");
    sample.write("media/Films/.trash/d.mkv");
    assert_eq!(sample.walked(), FILES);
    let file = sample.root.file("Films/A/a.mkv").unwrap().unwrap();
    assert_eq!(file.size, 19);
    assert!(file.modified.is_some());
    assert_eq!(sample.root.read("b.mkv").unwrap(), b"media/b.mkv");
    let sizes = sample.root.sizes(&["Films/A/a.mkv", "Films/A", "Films/A/none.mkv", "b.mkv/x"]).unwrap();
    assert_eq!(sizes.into_iter().collect::<Vec<_>>(), [("Films/A/a.mkv".to_string(), 19)]);
    let listed: Vec<_> = sample.root.list("Films/A").unwrap().into_iter().map(|file| file.path).collect();
    assert!(listed.len() == 2 && listed.contains(&"Films/A/a.srt".into()));
    assert!(sample.root.list("Films/B").unwrap().is_empty());
}

#[test]
fn nothing_outside() {
    let sample = Sample::new();
    let absolute = sample.at("other/c.mkv");
    for path in
        ["../other/c.mkv", "Films/../../other/c.mkv", "Films/./A/a.mkv", "Films//A", "", absolute.to_str().unwrap()]
    {
        assert!(sample.root.read(path).is_err(), "{path}");
        assert!(sample.root.file(path).is_err(), "{path}");
        assert!(sample.root.list(path).is_err(), "{path}");
        assert!(sample.root.delete(path).is_err(), "{path}");
    }
    assert!(absolute.exists());
}

#[test]
fn links_are_not_followed() {
    let sample = Sample::new();
    sample.link("other", "media/Linked");
    sample.link("other/c.mkv", "media/Films/A/c.mkv");
    sample.link("nowhere", "media/Films/A/lost.mkv");
    sample.link("media/Films", "media/Again");
    sample.write("other/.syncthing.c.mkv.tmp");
    assert_eq!(sample.walked(), FILES);
    for path in ["Linked/c.mkv", "Films/A/c.mkv", "Films/A/lost.mkv", "Again/A/a.mkv", "Linked"] {
        assert!(sample.root.read(path).is_err(), "{path}");
        assert!(sample.root.file(path).is_err(), "{path}");
        assert!(sample.root.delete(path).is_err(), "{path}");
        assert!(sample.root.sizes(&[path]).unwrap().is_empty(), "{path}");
    }
    assert!(sample.root.list("Linked").unwrap().is_empty());
    for path in ["other/c.mkv", "other/.syncthing.c.mkv.tmp", "media/Films/A/a.mkv"] {
        assert!(sample.at(path).exists(), "{path}");
    }
    assert!(sample.at("media/Films/A/lost.mkv").is_symlink());
}

#[test]
fn a_missing_folder_is_not_an_empty_one() {
    let sample = Sample::new();
    let fails = || {
        assert!(sample.root.walk().is_err());
        assert!(sample.root.list("Films").is_err());
        assert!(sample.root.sizes(&["b.mkv"]).is_err());
        assert!(sample.root.file("b.mkv").is_err());
        assert!(sample.root.read("b.mkv").is_err());
        assert!(sample.root.delete("b.mkv").is_err());
    };
    fs::rename(sample.at("media"), sample.at("away")).unwrap();
    fails();
    // The folder on which a disk would be mounted.
    fs::create_dir(sample.at("media")).unwrap();
    fails();
}

#[test]
fn an_unreadable_part_is_an_error() {
    let sample = Sample::new();
    let folder = sample.at("media/Films/A");
    fs::set_permissions(&folder, Permissions::from_mode(0o000)).unwrap();
    let results = (sample.root.walk(), sample.root.file("Films/A/a.mkv"), sample.root.delete("Films/A/a.mkv"));
    fs::set_permissions(&folder, Permissions::from_mode(0o700)).unwrap();
    assert!(results.0.is_err());
    assert!(results.1.is_err());
    assert!(results.2.is_err());
    assert_eq!(sample.walked(), FILES);
}

#[test]
fn names_that_are_not_text_are_left_out() {
    let sample = Sample::new();
    fs::write(sample.at("media/Films").join(Path::new(OsStr::from_bytes(b"\xff.mkv"))), "").unwrap();
    assert_eq!(sample.walked(), FILES);
}

#[test]
fn deleting() {
    let sample = Sample::new();
    sample.write("media/Films/A/.syncthing.a.mkv.tmp");
    sample.root.delete("Films/A/a.mkv").unwrap();
    assert!(!sample.at("media/Films/A/a.mkv").exists());
    assert!(!sample.at("media/Films/A/.syncthing.a.mkv.tmp").exists());
    sample.root.delete("Films/A/a.mkv").unwrap();
    sample.root.delete("Gone/a.mkv").unwrap();
    assert!(sample.root.delete("Films/A").is_err());
    assert!(sample.at("media/Films/A/a.srt").exists());
}

#[test]
fn removing_empty_folders() {
    let sample = Sample::new();
    for folder in ["Kids/Show/Season 1", "Kids/Show/Season 2", "Films/B", "Films/spared", ".stfolder/in", ".hidden"] {
        fs::create_dir_all(sample.at("media").join(folder)).unwrap();
    }
    sample.write("media/Mangas/A/.syncthing.a.mkv.tmp");
    fs::create_dir(sample.at("other/empty")).unwrap();
    sample.link("other", "media/Films/Linked");
    fs::create_dir(sample.at("media/Links")).unwrap();
    sample.link("other/empty", "media/Links/empty");
    sample.root.remove_empty_folders(&|path| path == "Films/spared");
    for gone in ["Kids", "Films/B"] {
        assert!(!sample.at("media").join(gone).exists(), "{gone}");
    }
    for path in ["Films/spared", ".stfolder/in", ".hidden", "Mangas/A/.syncthing.a.mkv.tmp", "Links/empty"] {
        assert!(sample.at("media").join(path).exists(), "{path}");
    }
    assert!(sample.at("other/empty").exists());
    assert_eq!(sample.walked(), FILES);
}

#[test]
fn the_media_folder_itself_stays() {
    let sample = Sample::new();
    fs::remove_dir_all(sample.at("media")).unwrap();
    fs::create_dir_all(sample.at("media/Films/A")).unwrap();
    sample.root.remove_empty_folders(&|_| false);
    assert!(!sample.at("media/Films").exists());
    assert!(sample.at("media").exists());
}
