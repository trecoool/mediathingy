use crate::sample::only;
use mediathingy_core::ignore::{ArtworkTypes, Block, Tick};
use mediathingy_core::queue::Local;
use mediathingy_core::rows::Detail;
use mediathingy_core::{Choices, Error};
use serde_json::{json, Value};
use std::collections::BTreeSet;

pub fn folder(path: &str) -> Tick {
    Tick::folder(path).unwrap()
}

pub fn file(path: &str) -> Tick {
    Tick::file(path).unwrap()
}

pub fn paths(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|p| p.to_string()).collect()
}

/// Two seasons of two episodes and a trailer.
pub fn show() -> Detail {
    only(&["Show/S1/a.mkv", "Show/S1/b.mkv", "Show/S2/a.mkv", "Show/S2/b.mkv", "Show/trailers/t.mkv"], &[])
}

fn field(choices: &Choices, name: &str) -> Value {
    serde_json::to_value(choices).unwrap()[name].clone()
}

fn ticks(choices: &Choices) -> Vec<&str> {
    choices.block().ticks.iter().map(Tick::path).collect()
}

/// Files on this device, of 100 bytes each.
pub fn local(paths: &[&str]) -> Vec<Local> {
    paths.iter().map(|p| Local { path: p.to_string(), size: 100, modified: None }).collect()
}

/// Choices as they are once applied.
pub fn ticked(units: &[Tick]) -> Choices {
    let mut block = Block::default();
    units.iter().for_each(|t| block.ticks.tick(t.clone()));
    Choices::from(block)
}

/// As "Start" or "Save" does, without changing anything.
pub fn start(choices: &mut Choices) {
    let block = choices.block().clone();
    choices.start(block.artwork, block.hidden, Some(&[]), 0);
}

fn queued(choices: &Choices) -> Vec<&str> {
    choices.queue().keys().map(String::as_str).collect()
}

const ALL: [&str; 4] = ["lib/Show/S1/a.mkv", "lib/Show/S1/b.mkv", "lib/Show/S2/a.mkv", "lib/Show/S2/b.mkv"];

fn dues(choices: &Choices, delay: i64) -> Vec<i64> {
    choices.queue().values().map(|entry| entry.due(delay)).collect()
}

fn owned(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|p| p.to_string()).collect()
}

#[test]
fn ticking_takes_nothing_away() {
    let mut choices = ticked(&[]);
    let block = choices.with(&[folder("lib/Show/S1"), file("lib/Show/S2/a.mkv")], &[show()]).unwrap();
    assert!(choices.change(block, &local(&ALL), 5).is_empty());
    assert_eq!(ticks(&choices), ["lib/Show/S1", "lib/Show/S2/a.mkv"]);
    let block = choices.with(&[folder("lib/Show/S2")], &[show()]).unwrap();
    choices.change(block, &[], 5);
    assert_eq!(field(&choices, "taking_away"), json!(false));
}

#[test]
fn unticking_queues_videos_and_subtitles_wanted_before() {
    let mut choices = ticked(&[file("lib/Show/S1/a.mkv"), folder("lib/Show/S2")]);
    let files = local(&[
        "lib/Show/S1/a.mkv",
        "lib/Show/S1/a.fr.srt",
        "lib/Show/S1/a.nfo",
        "lib/Show/S1/b.mkv",
        "lib/Show/S1/b.srt",
        "lib/Show/S1/poster.jpg",
        "lib/Show/S2/.a.mkv",
        "lib/Show/S2/a.mkv",
        "lib/Show/S2/notes.txt",
        "lib/Show/S2/other.srt",
    ]);
    let leaving = choices.untick(&[folder("lib/Show/S1"), folder("lib/Show/S2")], &[show()], &files, 5).unwrap();
    assert_eq!(leaving.iter().map(|f| f.size).sum::<u64>(), 400);
    let expected = ["lib/Show/S1/a.fr.srt", "lib/Show/S1/a.mkv", "lib/Show/S2/a.mkv", "lib/Show/S2/other.srt"];
    assert_eq!(queued(&choices), expected);
    assert_eq!(dues(&choices, 10), [15; 4]);
    assert!(ticks(&choices).is_empty());
    assert_eq!(field(&choices, "taking_away"), json!(true));
}

#[test]
fn siblings_and_their_subtitles_stay() {
    let mut choices = ticked(&[folder("lib/Show/S1")]);
    let files = local(&["lib/Show/S1/a.mkv", "lib/Show/S1/a.srt", "lib/Show/S1/b.mkv", "lib/Show/S1/b.srt"]);
    choices.untick(&[file("lib/Show/S1/a.mkv")], &[show()], &files, 5).unwrap();
    assert_eq!(ticks(&choices), ["lib/Show/S1/b.mkv"]);
    assert_eq!(queued(&choices), ["lib/Show/S1/a.mkv", "lib/Show/S1/a.srt"]);
}

#[test]
fn siblings_the_index_does_not_tell_stay() {
    let mut choices = ticked(&[folder("lib/Show/S1")]);
    let names = ["a.fr.srt", "a.mkv", "Commentary.srt", "mine.MP4", "mine.srt", ".c.mkv", "a.nfo"];
    let files = local(&names.map(|name| format!("lib/Show/S1/{name}")).each_ref().map(String::as_str));
    let leaving = choices.untick(&[file("lib/Show/S1/a.mkv")], &[show()], &files, 5).unwrap();
    assert_eq!(leaving.len(), 2);
    assert_eq!(ticks(&choices), ["lib/Show/S1/b.mkv", "lib/Show/S1/mine.MP4"]);
    assert_eq!(queued(&choices), ["lib/Show/S1/a.fr.srt", "lib/Show/S1/a.mkv"]);
    let open = choices.to_match(files, &paths(&[]));
    assert_eq!(open.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["lib/Show/S1/Commentary.srt"]);
}

#[test]
fn a_subtitle_of_another_ticked_video_stays() {
    let titles = [only(&["Fog/fog.mkv", "Fog/fog 2.mkv"], &[])];
    let mut choices = ticked(&[file("lib/Fog/fog.mkv"), file("lib/Fog/fog 2.mkv")]);
    let files = local(&["lib/Fog/fog 2.mkv", "lib/Fog/fog 2.srt"]);
    choices.untick(&[file("lib/Fog/fog 2.mkv")], &titles, &files, 5).unwrap();
    assert_eq!(queued(&choices), ["lib/Fog/fog 2.mkv"]);
}

#[test]
fn hiding_a_library_drops_its_ticks() {
    let mut choices = ticked(&[folder("Old/Fog"), file("Old/rain.mkv"), folder("Older/Fog")]);
    let files = local(&[
        "Old/Fog/a.mkv",
        "Old/Fog/a.nfo",
        "Old/Fog/a.srt",
        "Old/Fog/a.txt",
        "Old/Fog/poster.jpg",
        "Old/rain.mkv",
        "Old/snow.mkv",
        "Older/Fog/a.mkv",
        "Older/Fog/a.nfo",
    ]);
    choices.change(Block { hidden: paths(&["Old"]), ..choices.block().clone() }, &files, 5);
    assert_eq!(ticks(&choices), ["Older/Fog"]);
    assert_eq!(
        queued(&choices),
        ["Old/Fog/a.mkv", "Old/Fog/a.nfo", "Old/Fog/a.srt", "Old/Fog/poster.jpg", "Old/rain.mkv"]
    );
    assert_eq!(field(&choices, "taking_away"), json!(true));

    choices.change(Block { hidden: BTreeSet::new(), ..choices.block().clone() }, &files, 6);
    assert_eq!(queued(&choices), ["Old/Fog/a.mkv", "Old/Fog/a.srt", "Old/rain.mkv"]);
    assert_eq!(ticks(&choices), ["Older/Fog"], "its ticks do not come back");
}

#[test]
fn artwork_no_longer_chosen_is_queued() {
    let mut choices = ticked(&[]);
    let files = local(&["lib/a.nfo", "lib/banner.jpg", "lib/fanart.jpg", "lib/poster.jpg", "lib/x.mkv"]);
    let artwork = ArtworkTypes { banner: false, ..ArtworkTypes::default() };
    choices.change(Block { artwork, ..choices.block().clone() }, &files, 5);
    assert_eq!(queued(&choices), ["lib/banner.jpg"]);
    assert_eq!(field(&choices, "taking_away"), json!(true));
    let artwork = ArtworkTypes { poster: false, ..ArtworkTypes::default() };
    choices.change(Block { artwork, ..choices.block().clone() }, &files, 6);
    assert_eq!(queued(&choices), ["lib/poster.jpg"], "a banner wanted again leaves the queue");
}

#[test]
fn what_is_wanted_again_leaves_the_queue() {
    let mut choices = ticked(&[folder("lib/Show/S1"), folder("lib/Show/S2")]);
    let files = local(&ALL);
    let leaving = choices.untick(&[folder("lib/Show/S1"), folder("lib/Show/S2")], &[show()], &files, 5).unwrap();
    assert_eq!(leaving.len(), 4);
    let block = choices.with(&[folder("lib/Show/S1"), file("lib/Show/S2/b.mkv")], &[show()]).unwrap();
    choices.change(block, &[], 6);
    assert_eq!(queued(&choices), ["lib/Show/S2/a.mkv"]);
}

#[test]
fn files_kept_out_are_deleted_on_demand_only() {
    let mut choices = ticked(&[folder("lib/Show/S1")]);
    let before = choices.clone();
    let refused = [
        "lib/Show/S1/a.mkv",
        "lib/Show/S1/a.srt",
        "lib/Show/poster.jpg",
        "lib/a.nfo",
        ".stfolder/x",
        "lib/.nomedia",
        "../a.mkv",
        "/a.mkv",
        "",
    ];
    assert!(choices.to_match(local(&refused), &paths(&[])).is_empty());
    for path in refused {
        let asked = owned(&["lib/Show/S2/a.mkv", path]);
        assert_eq!(choices.delete_files(&asked, true, 5), Err(Error::NotToDelete(path.into())));
        assert_eq!(choices, before);
    }

    let files = local(&["lib/Show/S2/a.mkv", "lib/mine.mkv"]);
    assert_eq!(choices.to_match(files.clone(), &paths(&[])), files);
    assert_eq!(choices.next_due(10), None);

    let asked = owned(&["lib/Show/S2/a.mkv"]);
    choices.delete_files(&asked, false, 5).unwrap();
    assert_eq!(choices.to_match(files.clone(), &paths(&[])), files[1..]);
    assert_eq!(field(&choices, "taking_away"), json!(false));
    choices.delete_files(&asked, false, 9).unwrap();
    assert_eq!(choices.next_due(10), Some(15), "asking again does not wait longer");
    choices.delete_files(&asked, true, 9).unwrap();
    choices.delete_files(&owned(&["lib/mine.mkv"]), false, 9).unwrap();
    assert_eq!(dues(&choices, 10), [0, 19]);
    assert_eq!(choices.next_due(10), Some(0));
    choices.keep(&owned(&["lib/Show/S2/a.mkv", "lib/mine.mkv", "lib/other.mkv"]));
    assert_eq!(choices.kept(), &paths(&["lib/Show/S2/a.mkv", "lib/mine.mkv"]), "only those that were queued");
    assert!(queued(&choices).is_empty() && choices.to_match(files, &paths(&[])).is_empty());
}

/// Not the first delay: the user asked just now.
#[test]
fn a_file_given_up_then_deleted_waits_again() {
    let mut choices = ticked(&[folder("lib/Show/S2")]);
    let files = local(&["lib/Show/S2/a.mkv", "lib/Show/S2/b.mkv"]);
    choices.untick(&[folder("lib/Show/S2")], &[show()], &files, 5).unwrap();
    choices.delete_files(&owned(&["lib/Show/S2/a.mkv"]), false, 9).unwrap();
    assert_eq!(dues(&choices, 10), [19, 15]);
}

#[test]
fn a_kept_file_is_followed_again_once_ticked_or_given_up() {
    let kept = ["lib/Show/S1/a.mkv", "lib/Show/S2/a.mkv", "lib/x.mkv"];
    let mut choices = ticked(&[folder("lib/Show/S1")]);
    choices.untick(&[folder("lib/Show/S1")], &[show()], &local(&kept[..1]), 5).unwrap();
    choices.delete_files(&owned(&kept[1..]), false, 5).unwrap();
    choices.keep(&owned(&kept));
    assert_eq!(choices.kept(), &paths(&kept));
    let block = choices.with(&[folder("lib/Show/S1")], &[show()]).unwrap();
    choices.change(block, &[], 6);
    assert_eq!(choices.kept(), &paths(&kept[1..]), "ticked");
    choices.delete_files(&owned(&kept[1..2]), false, 7).unwrap();
    assert_eq!(choices.kept(), &paths(&kept[2..]), "deleted");
    choices.forget(&owned(&kept[2..]));
    assert!(choices.kept().is_empty(), "gone");
    assert_eq!(queued(&choices), ["lib/Show/S2/a.mkv"]);
}

#[test]
fn unknown_units_are_refused() {
    let titles = [show(), only(&["Fog.mkv"], &[])];
    let mut choices = ticked(&[file("lib/Fog.mkv")]);
    for unit in [
        folder("lib"),
        folder("lib/Fog.mkv"),
        folder("lib/Show"),
        folder("lib/Show/S3"),
        file("lib/Show/S1/c.mkv"),
        file("lib/Rain.mkv"),
    ] {
        let error = Error::UnknownFile(unit.path().into());
        let units = [file("lib/Fog.mkv"), unit];
        assert_eq!(choices.with(&units, &titles), Err(error.clone()));
        assert_eq!(choices.untick(&units, &titles, &[], 5), Err(error));
        assert_eq!(ticks(&choices), ["lib/Fog.mkv"]);
    }
}

#[test]
fn saving_other_choices_queues_what_they_give_up() {
    let mut choices = ticked(&[folder("lib/Show/S1"), folder("Old/Fog")]);
    let files = local(&["lib/banner.jpg", "lib/poster.jpg", "Old/Fog/a.mkv"]);
    let artwork = ArtworkTypes { banner: false, ..ArtworkTypes::default() };
    choices.start(artwork, paths(&["Old"]), Some(&files), 5);
    assert_eq!(ticks(&choices), ["lib/Show/S1"]);
    assert_eq!(queued(&choices), ["Old/Fog/a.mkv", "lib/banner.jpg"]);
    assert_eq!((field(&choices, "taking_away"), field(&choices, "resume")), (json!(true), json!(false)));
}

/// Nothing was applied yet at this place: a retry after a failure, or a folder that moved.
#[test]
fn a_first_start_queues_nothing() {
    let mut choices = ticked(&[folder("lib/Show/S1"), folder("Old/Fog")]);
    choices.delete_files(&owned(&["lib/x.mkv", "lib/y.mkv"]), true, 5).unwrap();
    choices.keep(&owned(&["lib/y.mkv"]));
    let artwork = ArtworkTypes { banner: false, ..ArtworkTypes::default() };
    choices.start(artwork, paths(&["Old"]), None, 5);
    assert!(queued(&choices).is_empty() && choices.kept().is_empty());
    assert_eq!(ticks(&choices), ["lib/Show/S1"]);
    assert_eq!((choices.block().artwork, &choices.block().hidden), (artwork, &paths(&["Old"])));
    assert_eq!((field(&choices, "taking_away"), field(&choices, "resume")), (json!(true), json!(true)));
}

#[test]
fn saved_choices_come_back() {
    let mut choices = ticked(&[folder("lib/Show/S1")]);
    choices.untick(&[file("lib/Show/S1/a.mkv")], &[show()], &local(&ALL), 5).unwrap();
    choices.delete_files(&owned(&["lib/x.mkv", "lib/y.mkv"]), true, 5).unwrap();
    choices.keep(&owned(&["lib/y.mkv"]));
    start(&mut choices);
    let json = serde_json::to_string(&choices).unwrap();
    assert_eq!(serde_json::from_str::<Choices>(&json).unwrap(), choices);
}
