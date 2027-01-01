use crate::choices::{file, folder, show};
use crate::sample::only;
use mediathingy_core::ignore::{Tick, Ticks};
use mediathingy_core::marks::{marks, ticked, OnDisk};
use mediathingy_core::rows::Detail;
use serde_json::{json, Value};

fn ticks(units: &[Tick]) -> Ticks {
    let mut ticks = Ticks::default();
    units.iter().for_each(|t| ticks.tick(t.clone()));
    ticks
}

fn found(title: Detail, units: &[Tick], on_disk: &dyn Fn(&str) -> OnDisk) -> Value {
    serde_json::to_value(marks(&[title], &ticks(units), on_disk)).unwrap()
}

#[test]
fn a_title_partly_ticked() {
    let units = [folder("lib/Show/S1"), file("lib/Show/S2/a.mkv"), folder("lib/Show/trailers")];
    let on_disk = |path: &str| match path {
        "lib/Show/S1/a.mkv" | "lib/Show/trailers/t.mkv" => OnDisk::Here,
        "lib/Show/S1/b.mkv" => OnDisk::Partial(50),
        // On this device without being ticked: not told.
        "lib/Show/S2/b.mkv" => OnDisk::Here,
        _ => OnDisk::Missing,
    };
    let mark = |state: &str, percent: u64, ticked: u64, of: u64| json!({"state": state, "percent": percent, "ticked": ticked, "of": of});
    let expected = json!({
        "titles": {"lib/Show": mark("loading", 50, 3, 4)},
        "groups": {
            "lib/Show/S1": mark("loading", 75, 2, 2),
            "lib/Show/S2": mark("waiting", 0, 1, 2),
            "lib/Show/trailers": mark("here", 100, 1, 1),
        },
        "videos": {
            "lib/Show/S1/a.mkv": mark("here", 100, 1, 1),
            "lib/Show/S1/b.mkv": mark("loading", 50, 1, 1),
            "lib/Show/S2/a.mkv": mark("waiting", 0, 1, 1),
            "lib/Show/trailers/t.mkv": mark("here", 100, 1, 1),
        },
    });
    assert_eq!(found(show(), &units, &on_disk), expected);
    let titles = [show()];
    assert_eq!(ticked(&titles, &ticks(&units)).count(), 4);
}

#[test]
fn nothing_ticked_has_no_mark() {
    let empty = json!({"titles": {}, "groups": {}, "videos": {}});
    assert_eq!(found(show(), &[], &|_| OnDisk::Here), empty);
    let extras = found(show(), &[folder("lib/Show/trailers")], &|_| OnDisk::Here);
    assert_eq!(extras["titles"], json!({}));
}

#[test]
fn never_complete_before_the_last_byte() {
    let one =
        |on_disk| found(only(&["Fog.mkv"], &[]), &[file("lib/Fog.mkv")], &|_| on_disk)["titles"]["lib/Fog.mkv"].clone();
    assert_eq!(one(OnDisk::Partial(500)), json!({"state": "loading", "percent": 99, "ticked": 1, "of": 1}));
    assert_eq!(one(OnDisk::Partial(0))["state"], "loading");
    assert_eq!(one(OnDisk::Here)["percent"], 100);
}

#[test]
fn unknown_sizes_count_videos() {
    let mut title = show();
    title.groups.iter_mut().flat_map(|g| &mut g.videos).for_each(|v| v.size = 0);
    let on_disk = |path: &str| if path.ends_with("a.mkv") { OnDisk::Here } else { OnDisk::Missing };
    let marks = found(title, &[folder("lib/Show/S1")], &on_disk);
    assert_eq!(marks["titles"]["lib/Show"], json!({"state": "waiting", "percent": 50, "ticked": 2, "of": 4}));
}
