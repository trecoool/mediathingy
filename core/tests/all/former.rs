//! Lists and choices written by the former version, which also had backgrounds and logos.
use crate::apply::Fake;
use crate::choices::{folder, paths, ticked};
use crate::matching::{deleted, queued, recognise};
use crate::sample::lines;
use mediathingy_core::ignore::{compose, read, ArtworkTypes, Block};
use mediathingy_core::Choices;

const NOW: &str = "{\"poster\":true,\"banner\":true}";
const ALL: &str = "{\"poster\":true,\"banner\":true,\"fanart\":true,\"logo\":true}";
const NONE: &str = "{\"poster\":true,\"banner\":true,\"fanart\":false,\"logo\":false}";
const PATTERNS: &str = "(?i)!fanart.{jpg,png,webp,jpeg}\n(?i)!*-fanart.{jpg,png,webp,jpeg}\n\
(?i)!clearlogo.{jpg,png,webp,jpeg}\n(?i)!*-clearlogo.{jpg,png,webp,jpeg}";

fn choices() -> Choices {
    ticked(&[folder("lib/Show/S1")])
}

fn list(choices: &Choices) -> String {
    compose(&lines("/mine"), choices.block()).unwrap().join("\n")
}

/// The list of these choices, as the former version wrote it with both types on, then off.
fn former_lists(choices: &Choices) -> [String; 2] {
    let list = list(choices);
    let end = "\n*\n// <<< mediathingy";
    assert!(list.contains(NOW) && list.contains(end));
    [list.replace(NOW, ALL).replace(end, &format!("\n{PATTERNS}{end}")), list.replace(NOW, NONE)]
}

/// The choices it saved.
fn saved(choices: &Choices) -> Choices {
    let json = serde_json::to_string(choices).unwrap();
    assert!(json.contains(NOW));
    serde_json::from_str(&json.replace(NOW, ALL)).unwrap()
}

#[test]
fn a_former_list_is_read() {
    let wanted = Block { hidden: paths(&["Old"]), ..choices().block().clone() };
    for list in former_lists(&wanted.clone().into()) {
        assert_eq!(read(&lines(&list)), Ok(Some(wanted.clone())), "{list}");
    }
    let off = "{\"poster\":false,\"banner\":true,\"fanart\":true,\"logo\":false}";
    let types: ArtworkTypes = serde_json::from_str(off).unwrap();
    assert_eq!(types, ArtworkTypes { poster: false, banner: true });
    assert!(serde_json::from_str::<ArtworkTypes>("{\"poster\":true,\"thumb\":true}").is_err());
}

/// The folder is paused meanwhile: a background can be coming.
#[test]
fn a_former_list_is_written_again() {
    let choices = choices();
    for former in former_lists(&choices) {
        let fake = Fake::new(&saved(&choices), &former, false);
        fake.run().unwrap();
        assert_eq!(fake.calls(), ["list", "is paused", "save", "pause", "write", "list", "resume", "save"]);
        assert_eq!(*fake.list.borrow(), lines(&list(&choices)));
        let json = serde_json::to_string(&*fake.saved.borrow()).unwrap();
        assert!(!json.contains("fanart") && !json.contains("logo"));
        fake.run().unwrap();
        assert_eq!(fake.calls(), ["list", "list", "save"], "only once");
    }
}

#[test]
fn a_folder_paused_by_the_user_stays_paused() {
    let choices = choices();
    for former in former_lists(&choices) {
        let fake = Fake::new(&saved(&choices), &former, true);
        fake.run().unwrap();
        assert!(!fake.calls().contains(&"resume".to_string()));
        assert_eq!(*fake.list.borrow(), lines(&list(&choices)));
    }
}

/// Another device has them: like files given up, for the whole delay. No other has them: checked again too.
#[test]
fn the_files_of_the_types_that_are_gone_wait_in_the_queue() {
    let gone = ["lib/Show/clearlogo.png", "lib/Show/fanart.jpg"];
    let files = ["lib/Show/S1/a.mkv", "lib/Show/banner.jpg", gone[0], gone[1], "lib/Show/poster.jpg"];
    for others in [&files[..], &["lib/Show/S1/a.mkv", "lib/Show/banner.jpg", "lib/Show/poster.jpg"]] {
        let mut choices = saved(&choices());
        assert!(queued(&choices).is_empty(), "nothing by reading them");
        recognise(&mut choices, &files, others);
        assert_eq!(queued(&choices), gone);
        assert_eq!(choices.block(), self::choices().block(), "the ticks stay");
        let fake = Fake::new(&choices, "", false);
        fake.run().unwrap();
        assert!(deleted(&fake, Ok(true), Ok(false), 149).is_empty(), "not before the delay");
        assert_eq!(deleted(&fake, Ok(true), Ok(false), 150), gone);
    }
}

#[test]
fn one_that_the_user_keeps_stays() {
    let mut choices = saved(&choices());
    let file = ["lib/Show/fanart.jpg"];
    recognise(&mut choices, &file, &file);
    choices.keep(&[file[0].to_string()]);
    recognise(&mut choices, &file, &file);
    assert!(queued(&choices).is_empty());
    assert_eq!(choices.kept(), &paths(&file));
}
