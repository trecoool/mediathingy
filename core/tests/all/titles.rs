use crate::sample::{ids, index, only, titles, DATE};
use mediathingy_core::tree;

#[test]
fn index_shapes() {
    for empty in ["null", "[]"] {
        assert!(tree::parse(empty.as_bytes()).unwrap().is_empty());
    }
    assert!(tree::parse(b"{").is_err());
    let nodes = tree::parse(
        br#"[{"name":"A","type":"directory","children":null},{"name":"b.mkv"},
        {"name":"L","type":"FILE_INFO_TYPE_SYMLINK_DIRECTORY"},{"name":"c.mkv","size":-1}]"#,
    );
    assert_eq!(tree::dirs(&nodes.unwrap()).count(), 1);
}

#[test]
fn folders_hold_titles() {
    let found = ids(&["Quiet Harbour (1999)/film.mkv", "Nothing here/readme.txt", ".hidden/x.mkv", "Fog/.x.mkv"]);
    assert_eq!(found, ["lib/Quiet Harbour (1999)"]);
}

#[test]
fn loose_videos_are_titles() {
    let found = titles(&[
        "Quiet.Harbour.1999.mkv",
        "Quiet.Harbour.1999.nfo",
        "quiet.harbour.1999-poster.jpg",
        "poster.jpg",
        "Fog.mp4",
    ]);
    assert_eq!(found.len(), 2);
    let harbour = found.iter().find(|t| t.id == "lib/Quiet.Harbour.1999.mkv").unwrap();
    assert!(harbour.is_loose());
    assert_eq!(harbour.base(), "lib");
    assert_eq!(harbour.files.len(), 2);
    assert_eq!(harbour.folders[0].path, harbour.id);
}

#[test]
fn collections_are_split() {
    assert_eq!(
        ids(&["Harbour Saga/Harbour (1999)/a.mkv", "Harbour Saga/Harbour 2 (2002)/b.mkv", "Harbour Saga/poster.jpg"]),
        ["lib/Harbour Saga/Harbour (1999)", "lib/Harbour Saga/Harbour 2 (2002)"]
    );
    assert_eq!(
        ids(&["Classics/(1937) Fog/a.mkv", "Classics/Rain/b.mkv", "Classics/Extras/c.mkv"]),
        ["lib/Classics/(1937) Fog", "lib/Classics/Rain"]
    );
    assert_eq!(
        ids(&[
            "Studio/Fog/movie.nfo",
            "Studio/Fog/a.mkv",
            "Studio/Saga/Rain (2001)/a.mkv",
            "Studio/Saga/Rain 2 (2003)/a.mkv"
        ]),
        ["lib/Studio/Fog", "lib/Studio/Saga/Rain (2001)", "lib/Studio/Saga/Rain 2 (2003)"]
    );
    assert_eq!(
        ids(&["World/Harbour/tvshow.nfo", "World/Harbour/Season 1/a.mkv", "World/Film (2001)/a.mkv"]),
        ["lib/World/Film (2001)", "lib/World/Harbour"]
    );
    assert_eq!(
        ids(&["Hunting Season/Hunting Season (2006)/a.mkv", "Hunting Season/Hunting Season 2 (2008)/a.mkv"]).len(),
        2
    );
}

#[test]
fn shows_are_never_split() {
    let shows: [&[&str]; 10] = [
        &["Show/tvshow.nfo", "Show/Fog (2001)/a.mkv", "Show/Rain (2002)/b.mkv"],
        &["Show/Season 01/a.mkv", "Show/Season 02/b.mkv"],
        &["Show/Saison 1 (2001)/a.mkv", "Show/Saison 2 (2002)/b.mkv"],
        &["Show/S01/a.mkv", "Show/Fog (2001)/b.mkv"],
        &["Show/Specials/a.mkv"],
        &["Show/2001/a.mkv", "Show/2002/b.mkv"],
        &["Show/First (2001)/Show S01E01.mkv", "Show/Second (2002)/Show S02E01.mkv"],
        &["Show/First (2001)/season.nfo", "Show/First (2001)/a.mkv", "Show/Second (2002)/b.mkv"],
        &["Show/Egypt/a.mkv", "Show/Greece/b.mkv", "Show/Rome (2001)/c.mkv"],
        &["Show/Volume 1/a.mkv", "Show/Volume 2/b.mkv"],
    ];
    for files in shows {
        assert_eq!(ids(files), ["lib/Show"], "{files:?}");
    }
}

#[test]
fn a_film_in_pieces_is_one_title() {
    assert_eq!(ids(&["Fog (2001)/CD1/a.avi", "Fog (2001)/CD2/b.avi"]), ["lib/Fog (2001)"]);
    assert_eq!(ids(&["Fog/VIDEO_TS/a.vob"]), ["lib/Fog"]);
    assert_eq!(ids(&["Fog (2001)/Fog.2001.1080p/a.mkv", "Fog (2001)/movie.nfo"]), ["lib/Fog (2001)"]);
}

#[test]
fn extras_and_order() {
    let detail = only(
        &[
            "Show/tvshow.nfo",
            "Show/Season 10/a.mkv",
            "Show/Season 2/e10.mkv",
            "Show/Season 2/e9.mkv",
            "Show/Extras/Making of/x.mkv",
            "Show/top.mkv",
        ],
        &[],
    );
    let names: Vec<(&str, bool)> = detail.groups.iter().map(|g| (g.name.as_str(), g.extra)).collect();
    assert_eq!(names, [("", false), ("Season 2", false), ("Season 10", false), ("Making of", true)]);
    let files: Vec<&str> = detail.groups[1].videos.iter().map(|v| v.file.as_str()).collect();
    assert_eq!(files, ["e9.mkv", "e10.mkv"]);
    assert_eq!((detail.row.count, detail.row.size), (4, 400));
}

#[test]
fn every_file_of_an_index() {
    let files = [("a/b/c.mkv", 1, DATE), ("a/d.nfo", 1, DATE), ("a/.st/x", 1, DATE), ("e.jpg", 1, DATE)];
    let nodes = tree::parse(&index(&files)).unwrap();
    assert_eq!(tree::paths("", &nodes), ["e.jpg", "a/d.nfo", "a/b/c.mkv"]);
    assert_eq!(tree::paths("lib", &nodes)[0], "lib/e.jpg");
}
