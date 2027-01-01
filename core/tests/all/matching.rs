use crate::apply::Fake;
use crate::choices::{file, folder, local, paths, show, start, ticked};
use mediathingy_core::ignore::{ArtworkTypes, Tick};
use mediathingy_core::{sweep, Choices, Error};
use serde_json::json;
use std::cell::RefCell;

const FOG: &str = "lib/Fog/Fog.mkv";
const RAIN: &str = "lib/Rain/Rain.mkv";
const DELAY: i64 = 50;

/// Just started for the first time, with these ticks read back from the list.
fn first(units: &[Tick], hidden: &[&str]) -> Choices {
    let mut choices = ticked(units);
    choices.start(ArtworkTypes::default(), paths(hidden), None, 0);
    choices
}

/// A pass of the app over these files, all counted as changed here. `same` = those that another device has too.
pub fn recognise(choices: &mut Choices, files: &[&str], same: &[&str]) {
    let files = choices.to_match(local(files), &paths(files));
    let answers = files.into_iter().map(|f| (f.clone(), Ok(same.contains(&f.path.as_str())))).collect();
    let block = choices.block().clone();
    assert_eq!(choices.recognise(&block, answers, 100), Ok(None));
}

fn ticks(choices: &Choices) -> Vec<&str> {
    choices.block().ticks.iter().map(Tick::path).collect()
}

pub fn queued(choices: &Choices) -> Vec<&str> {
    choices.queue().keys().map(String::as_str).collect()
}

/// Choices applied and saved.
fn applied(choices: &Choices) -> Fake {
    let fake = Fake::new(choices, "", false);
    fake.run().unwrap();
    fake
}

pub type Answer = Result<bool, String>;

/// What is deleted at this time, when the index answers this for every file.
pub fn deleted(fake: &Fake, shared: Answer, same: Answer, time: i64) -> Vec<String> {
    let gone = RefCell::new(Vec::new());
    let delete = |path: &str| {
        gone.borrow_mut().push(path.to_string());
        Ok(())
    };
    let mut choices = fake.saved.borrow().clone();
    sweep(&mut choices, fake, &|_| shared.clone(), &|_, _| same.clone(), &delete, time, DELAY).unwrap();
    gone.into_inner()
}

#[test]
fn what_others_have_is_ticked_and_the_rest_queued() {
    let mut choices = first(&[], &[]);
    let files = [
        FOG,
        "lib/Fog/Fog.en.srt",
        "lib/Fog/Fog.nfo",
        "lib/Fog/fanart.jpg",
        "lib/Fog/poster.jpg",
        RAIN,
        "lib/Rain/Rain.en.srt",
        ".stfolder/x",
        "lib/.nomedia",
        "notes.txt",
    ];
    recognise(&mut choices, &files, &[FOG, "lib/Fog/Fog.nfo", "lib/Fog/Fog.en.srt", "lib/Fog/poster.jpg"]);
    assert_eq!(ticks(&choices), [FOG]);
    assert_eq!(queued(&choices), ["lib/Fog/fanart.jpg", "lib/Rain/Rain.en.srt", RAIN, "notes.txt"]);
    assert!(choices.queue().values().all(|entry| entry.due(DELAY) == 150));
}

#[test]
fn without_an_answer_nothing_is_decided_for_that_file() {
    let mut choices = first(&[], &[]);
    let answers = [Ok(true), Err("not scanned".to_string()), Ok(false)];
    let answers = local(&[FOG, RAIN, "notes.txt"]).into_iter().zip(answers).collect();
    let block = choices.block().clone();
    assert_eq!(choices.recognise(&block, answers, 100), Ok(Some("not scanned".into())));
    assert_eq!((ticks(&choices), queued(&choices)), (vec![FOG], vec!["notes.txt"]));
    assert_eq!(choices.to_match(local(&[RAIN]), &paths(&[])), local(&[RAIN]), "asked again");
}

/// Only what Syncthing counts as changed here is asked for one by one.
#[test]
fn which_files_are_looked_for() {
    let choices = first(&[folder("lib/Show/S1")], &[]);
    let wanted = ["lib/Show/S1/a.mkv", OLD, "lib/Show/a.nfo"];
    let files = local(&[&wanted[..], &[FOG, "lib/.x/a.mkv"]].concat());
    assert_eq!(choices.to_match(files.clone(), &paths(&[])), local(&[FOG]));
    assert_eq!(choices.to_match(files, &paths(&[OLD, "lib/gone.nfo", "lib/.x/a.mkv"])), local(&[OLD, FOG]));
}

#[test]
fn an_only_copy_is_deleted_after_the_delay() {
    let mut choices = first(&[], &[]);
    recognise(&mut choices, &[FOG], &[]);
    let fake = applied(&choices);
    assert!(deleted(&fake, Ok(false), Ok(false), 149).is_empty());
    assert_eq!(deleted(&fake, Ok(false), Ok(false), 150), [FOG]);
    assert!(queued(&fake.saved.borrow()).is_empty());
}

/// The index was not complete when the files were matched.
#[test]
fn a_file_found_on_another_device_later_is_ticked() {
    let mut choices = first(&[], &[]);
    recognise(&mut choices, &[FOG], &[]);
    let fake = applied(&choices);
    assert!(deleted(&fake, Ok(true), Err("not connected".into()), 150).is_empty());
    assert_eq!(fake.saved.borrow().queue()[FOG].error, "not connected");
    assert!(deleted(&fake, Ok(true), Ok(true), 151).is_empty());
    let after = fake.saved.borrow();
    assert_eq!((ticks(&after), queued(&after)), (vec![FOG], vec![]));
}

/// As in a pass: it is given up, for a new delay.
#[test]
fn a_file_found_later_that_cannot_be_ticked_waits_again() {
    let mut choices = first(&[], &["lib"]);
    recognise(&mut choices, &[FOG], &[]);
    let fake = applied(&choices);
    assert!(deleted(&fake, Ok(true), Ok(true), 151).is_empty());
    assert!(deleted(&fake, Ok(true), Err("asked".into()), 200).is_empty());
    assert_eq!(deleted(&fake, Ok(true), Err("asked".into()), 201), [FOG]);
}

#[test]
fn delete_now_does_not_check_again() {
    let mut choices = first(&[], &[]);
    recognise(&mut choices, &[FOG], &[]);
    choices.delete_files(&[FOG.into()], true, 101).unwrap();
    assert_eq!(deleted(&applied(&choices), Err("asked".into()), Err("asked".into()), 101), [FOG]);
}

/// Another device has it: it goes like a file given up.
#[test]
fn a_file_that_cannot_be_ticked_is_queued() {
    let mut choices = first(&[], &["lib"]);
    recognise(&mut choices, &[FOG, "lib/Fog/poster.jpg"], &[FOG, "lib/Fog/poster.jpg"]);
    assert!(ticks(&choices).is_empty());
    assert_eq!(queued(&choices), [FOG, "lib/Fog/poster.jpg"]);
    let fake = applied(&choices);
    assert_eq!(deleted(&fake, Ok(true), Err("asked".into()), 150), [FOG, "lib/Fog/poster.jpg"]);
}

#[test]
fn choices_made_meanwhile_win() {
    let mut choices = first(&[folder("lib/Show/S1"), file("lib/Show/S2/b.mkv")], &[]);
    let files = ["lib/Show/S1/a.mkv", "lib/Show/S1/b.mkv", "lib/Show/S2/a.mkv", "lib/Show/S2/b.mkv"];
    let found = local(&files).into_iter().map(|file| (file, Ok(false))).collect();
    let seen = choices.block().clone();
    let block = choices.with(&[file("lib/Show/S2/a.mkv")], &[show()]).unwrap();
    choices.change(block, &[], 60);
    choices.untick(&[file("lib/Show/S1/a.mkv")], &[show()], &local(&files), 70).unwrap();
    let before = choices.clone();
    assert_eq!(choices.recognise(&seen, found, 100), Err(Error::Changed));
    assert_eq!(choices, before, "asked again with the new choices");
    recognise(&mut choices, &files, &files);
    assert_eq!(queued(&choices), ["lib/Show/S1/a.mkv"], "an untick is not taken back");
    assert_eq!(choices.queue()["lib/Show/S1/a.mkv"].due(0), 70);
    assert_eq!(ticks(&choices), ["lib/Show/S1/b.mkv", "lib/Show/S2/a.mkv", "lib/Show/S2/b.mkv"]);
}

/// The media folder is a mirror for good.
#[test]
fn a_file_that_shows_up_later() {
    let mut choices = first(&[], &[]);
    recognise(&mut choices, &[FOG], &[FOG]);
    recognise(&mut choices, &[FOG, RAIN, "lib/Snow.mkv"], &[FOG, "lib/Snow.mkv"]);
    assert_eq!((ticks(&choices), queued(&choices)), (vec![FOG, "lib/Snow.mkv"], vec![RAIN]));
    let after = choices.clone();
    recognise(&mut choices, &[FOG, RAIN, "lib/Snow.mkv"], &[FOG, RAIN, "lib/Snow.mkv"]);
    assert_eq!(choices, after, "queued once: looked at again before the deletion");
}

#[test]
fn a_kept_file_is_left_alone_for_good() {
    let mut choices = first(&[], &[]);
    let text = "lib/Fog/Fog.en.srt";
    recognise(&mut choices, &[RAIN, text], &[]);
    choices.keep(&[RAIN.into(), text.into()]);
    for same in [&[][..], &[FOG, RAIN]] {
        recognise(&mut choices, &[FOG, RAIN, text], same);
        choices.keep(&[FOG.into()]);
    }
    assert!(ticks(&choices).is_empty() && queued(&choices).is_empty());

    choices.forget(&[FOG.into()]);
    recognise(&mut choices, &[FOG, RAIN, text], &[FOG]);
    assert_eq!((ticks(&choices), queued(&choices)), (vec![FOG], vec![]));
    assert_eq!(choices.kept(), &paths(&[RAIN, text]), "even let in by a tick the user did not ask for");
}

/// Killed at any step: either everything of a pass was saved, or nothing.
#[test]
fn it_survives_a_restart() {
    let mut choices = first(&[], &[]);
    recognise(&mut choices, &[FOG, RAIN], &[FOG]);
    let choices: Choices = serde_json::from_str(&serde_json::to_string(&choices).unwrap()).unwrap();
    let fake = applied(&choices);
    assert_eq!(fake.saved.borrow().block(), choices.block());
    assert!(deleted(&fake, Ok(false), Ok(true), 150).is_empty(), "still checked again");
}

#[test]
fn choices_saved_by_an_older_version_load() {
    let mut json = serde_json::to_value(ticked(&[file(FOG)])).unwrap();
    json.as_object_mut().unwrap().remove("kept").unwrap();
    json["matching"] = json!(false);
    json["queue"] = json!({RAIN: {"since": 100, "error": "", "asked": true, "unmatched": true}});
    let choices: Choices = serde_json::from_value(json).unwrap();
    assert!(choices.kept().is_empty());
    let fake = applied(&choices);
    assert!(deleted(&fake, Ok(false), Ok(true), 150).is_empty(), "checked again");
    assert_eq!(ticks(&fake.saved.borrow()), [FOG, RAIN]);
}

/// Ticks read back from the list, some files renamed since.
#[test]
fn set_up_again_on_the_same_place() {
    let mut choices = first(&[file(FOG), file(RAIN)], &[]);
    recognise(&mut choices, &[FOG, "lib/Rain/Rain 2.mkv"], &[FOG]);
    assert_eq!((ticks(&choices), queued(&choices)), (vec![FOG, RAIN], vec!["lib/Rain/Rain 2.mkv"]));

    let mut choices = first(&[], &[]);
    recognise(&mut choices, &[FOG, "lib/Rain/Rain 2.mkv"], &[FOG]);
    assert_eq!((ticks(&choices), queued(&choices)), (vec![FOG], vec!["lib/Rain/Rain 2.mkv"]));
}

const OLD: &str = "lib/Show/S1/a (old name).mkv";
const OLD_TEXT: &str = "lib/Show/S1/a (old name).en.srt";
const FILES: [&str; 5] = ["lib/Show/S1/a.mkv", OLD, OLD_TEXT, "lib/Show/poster.jpg", "lib/Gone/poster.jpg"];

/// A season ticked as a whole. The other devices have its first episode and the poster of the show.
fn renamed() -> Choices {
    let mut choices = first(&[folder("lib/Show/S1")], &[]);
    recognise(&mut choices, &FILES, &["lib/Show/S1/a.mkv", "lib/Show/poster.jpg"]);
    choices
}

#[test]
fn what_no_other_device_has_goes_even_if_let_in() {
    let choices = renamed();
    assert_eq!(ticks(&choices), ["lib/Show/S1"]);
    assert_eq!(queued(&choices), ["lib/Gone/poster.jpg", OLD_TEXT, OLD]);
    let restarted: Choices = serde_json::from_str(&serde_json::to_string(&choices).unwrap()).unwrap();
    assert_eq!(restarted, choices);
    let fake = applied(&restarted);
    assert_eq!(queued(&fake.saved.borrow()), queued(&choices), "applying keeps them");
    assert!(deleted(&fake, Ok(true), Ok(false), 149).is_empty());
    assert_eq!(deleted(&fake, Err("asked".into()), Ok(false), 150), ["lib/Gone/poster.jpg", OLD_TEXT, OLD]);
}

#[test]
fn a_file_let_in_is_checked_even_when_deleted_now() {
    let mut choices = renamed();
    choices.delete_files(&[OLD.into()], true, 101).unwrap();
    choices.delete_files(&[OLD.into()], true, 101).unwrap();
    let fake = applied(&choices);
    assert!(deleted(&fake, Ok(true), Err("not connected".into()), 101).is_empty());
    assert_eq!(fake.saved.borrow().queue()[OLD].error, "not connected");
    let found = applied(&fake.saved.borrow());
    assert!(deleted(&found, Ok(true), Ok(true), 101).is_empty());
    assert_eq!(queued(&found.saved.borrow()), ["lib/Gone/poster.jpg", OLD_TEXT], "wanted by now");
    assert_eq!(deleted(&fake, Ok(true), Ok(false), 101), [OLD]);
}

/// The check has to know which question to ask.
#[test]
fn the_check_is_told_whether_the_file_is_let_in() {
    let mut choices = first(&[folder("lib/Show/S1")], &[]);
    recognise(&mut choices, &[OLD, FOG], &[]);
    let fake = applied(&choices);
    let asked = RefCell::new(Vec::new());
    let same = |path: &str, let_in: bool| {
        asked.borrow_mut().push((path.to_string(), let_in));
        Ok(true)
    };
    let mut choices = fake.saved.borrow().clone();
    sweep(&mut choices, &fake, &|_| Ok(true), &same, &|_| Ok(()), 150, DELAY).unwrap();
    assert_eq!(asked.into_inner(), [(FOG.to_string(), false), (OLD.to_string(), true)]);
}

#[test]
fn a_wanted_file_is_never_queued() {
    let mut choices = renamed();
    for path in ["lib/Show/S1/a.mkv", "lib/Show/poster.jpg"] {
        assert_eq!(choices.delete_files(&[path.into()], true, 101), Err(Error::NotToDelete(path.into())));
        choices.keep(&[path.into()]);
        assert!(choices.kept().is_empty());
    }
}

/// It can still be deleted, but is checked: it could be wanted by now.
#[test]
fn a_kept_file_let_in() {
    let mut choices = renamed();
    choices.keep(&[OLD.into()]);
    recognise(&mut choices, &FILES, &[]);
    assert_eq!((queued(&choices).contains(&OLD), choices.kept()), (false, &paths(&[OLD])));
    let mut given_up = choices.clone();
    given_up.untick(&[folder("lib/Show/S1")], &[show()], &local(&[OLD]), 110).unwrap();
    assert!(given_up.kept().is_empty() && queued(&given_up).contains(&OLD));

    choices.delete_files(&[OLD.into()], true, 110).unwrap();
    assert!(choices.kept().is_empty());
    let fake = applied(&choices);
    assert!(deleted(&fake, Ok(true), Err("not connected".into()), 110).is_empty());
    assert_eq!(deleted(&fake, Ok(true), Ok(false), 110), [OLD]);
}

#[test]
fn it_stays_queued_when_ticks_change_around_it() {
    let mut choices = first(&[], &[]);
    recognise(&mut choices, &FILES, &["lib/Show/S1/a.mkv", "lib/Show/poster.jpg"]);
    let all = ["lib/Gone/poster.jpg", OLD_TEXT, OLD];
    assert_eq!(queued(&choices), all);
    let block = choices.with(&[folder("lib/Show/S1"), file("lib/Show/S2/a.mkv")], &[show()]).unwrap();
    choices.change(block, &[], 110);
    assert_eq!(queued(&choices), all, "its folder is ticked");
    start(&mut choices);
    choices.untick(&[file("lib/Show/S2/a.mkv")], &[show()], &[], 120).unwrap();
    assert_eq!(queued(&choices), all);
    choices.untick(&[folder("lib/Show/S1")], &[show()], &local(&FILES), 130).unwrap();
    assert_eq!(queued(&choices), ["lib/Gone/poster.jpg", OLD_TEXT, OLD, "lib/Show/S1/a.mkv"]);
    assert_eq!(choices.queue()[OLD].due(0), 100, "still unmatched, not given up");
    assert_eq!(choices.queue()["lib/Show/S1/a.mkv"].due(0), 130);
}

#[test]
fn hundreds_of_files() {
    let files: Vec<String> = (0..800).map(|i| format!("lib/Title {i}/Title {i}.mkv")).collect();
    let files: Vec<&str> = files.iter().map(String::as_str).collect();
    let mut choices = first(&[], &[]);
    recognise(&mut choices, &files, &files);
    assert_eq!((ticks(&choices).len(), queued(&choices).len()), (800, 0));
    applied(&choices);
}
