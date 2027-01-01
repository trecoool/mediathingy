use crate::sample::only;
use mediathingy_core::nfo::More;
use serde_json::Value;

#[test]
fn contract_of_a_show() {
    let found = only(
        &["Harbour (2001)/tvshow.nfo", "Harbour (2001)/poster.jpg", "Harbour (2001)/Season 01/Harbour S01E02.mkv",
          "Harbour (2001)/Season 01/Harbour S01E02.nfo", "Harbour (2001)/extras/x.mkv"],
        &[("Harbour (2001)/tvshow.nfo", "<tvshow><title>Harbour</title><plot>Boats.</plot><genre>Sea</genre></tvshow>"),
          ("Harbour (2001)/Season 01/Harbour S01E02.nfo",
           "<episodedetails><title>Fog</title><plot>Fog comes.</plot><season>1</season><episode>2</episode></episodedetails>")],
    );
    let expected = r#"{
        "id": "lib/Harbour (2001)", "title": "Harbour", "year": 2001, "original": "", "sort": "",
        "poster": "100-1714551630/lib/Harbour (2001)/poster.jpg", "added": "2024-05-01 10:20:30", "latest": "2024-05-01 10:20:30",
        "released": "2001", "rating": null, "critic": null, "parental": "", "runtime": null, "count": 1, "size": 100,
        "plot": "Boats.", "genres": ["Sea"], "directors": [], "cast": [], "writers": [], "tagline": "",
        "studios": [], "countries": [], "imdb": "", "banner": null,
        "groups": [
            {"path": "lib/Harbour (2001)/Season 01", "name": "Season 01", "season": 1, "extra": false, "poster": null,
             "videos": [{"path": "lib/Harbour (2001)/Season 01/Harbour S01E02.mkv", "file": "Harbour S01E02.mkv",
                         "title": "Fog", "season": 1, "episode": 2, "plot": "Fog comes.", "size": 100}]},
            {"path": "lib/Harbour (2001)/extras", "name": "extras", "season": null, "extra": true, "poster": null,
             "videos": [{"path": "lib/Harbour (2001)/extras/x.mkv", "file": "x.mkv", "title": "", "season": null,
                         "episode": null, "plot": "", "size": 100}]}
        ]
    }"#;
    let expected: Value = serde_json::from_str(expected).unwrap();
    assert_eq!(serde_json::to_value(&found).unwrap(), expected);
}

#[test]
fn row_has_only_its_own_fields() {
    let row = serde_json::to_value(only(&["Fog/a.mkv"], &[]).row).unwrap();
    let Value::Object(fields) = row else { panic!() };
    assert_eq!(fields.len(), 15);
}

#[test]
fn episode_titles_do_not_name_the_show() {
    let nfo = (
        "Harbour/a.nfo",
        "<episodedetails><title>Pilot</title><plot>P</plot><showtitle>Quiet Harbour</showtitle></episodedetails>",
    );
    let files = ["Harbour/a.mkv", "Harbour/a.nfo", "Harbour/b.mkv"];
    let found = only(&files, &[nfo]);
    assert_eq!((found.row.title.as_str(), found.plot.as_str()), ("Quiet Harbour", ""));
    assert_eq!(found.groups[0].videos[0].title, "Pilot");
    let found = only(&files, &[("Harbour/a.nfo", "<episodedetails><title>Pilot</title></episodedetails>")]);
    assert_eq!(found.row.title, "Harbour");
}

#[test]
fn episodes_give_no_cast_nor_id_to_the_show() {
    let episode = "<episodedetails><title>Fog</title><imdbid>tt222</imdbid><uniqueid type='imdb'>tt222</uniqueid>
        <actor><name>Guest</name></actor><credits>X</credits></episodedetails>";
    let files = ["Harbour/tvshow.nfo", "Harbour/S01E01.mkv", "Harbour/S01E01.nfo"];
    let show = "<tvshow><title>Harbour</title><imdb_id>tt111</imdb_id><actor><name>Main</name></actor></tvshow>";
    let found = only(&files, &[("Harbour/tvshow.nfo", show), ("Harbour/S01E01.nfo", episode)]).more;
    assert_eq!((found.imdb.as_str(), found.cast.len(), found.cast[0].name.as_str()), ("tt111", 1, "Main"));
    let show = "<tvshow><title>Harbour</title></tvshow>";
    let found = only(&files, &[("Harbour/tvshow.nfo", show), ("Harbour/S01E01.nfo", episode)]).more;
    assert_eq!(found, More::default());
    assert_eq!(only(&files, &[("Harbour/S01E01.nfo", episode)]).more, More::default());
}

#[test]
fn nfo_order_and_fallbacks() {
    let files = ["Fog.2001.1080p/fog.mkv", "Fog.2001.1080p/fog.nfo", "Fog.2001.1080p/movie.nfo"];
    let found = only(&files, &[]);
    assert_eq!((found.row.title.as_str(), found.row.year), ("Fog", Some(2001)));
    let empty = ("Fog.2001.1080p/fog.nfo", "scene text");
    let found =
        only(&files, &[empty, ("Fog.2001.1080p/movie.nfo", "<movie><title>The Fog</title><year>2002</year></movie>")]);
    assert_eq!(
        (found.row.title.as_str(), found.row.year, found.row.released.as_str()),
        ("The Fog", Some(2002), "2002")
    );
}

#[test]
fn loose_video() {
    let found = only(&["Quiet Harbour (1999).mkv"], &[]);
    assert_eq!((found.row.title.as_str(), found.row.year), ("Quiet Harbour", Some(1999)));
    assert_eq!(found.groups[0].path, found.row.id);
    assert_eq!(found.groups[0].videos[0].path, found.row.id);
}

#[test]
fn seasons_come_from_the_folder_or_its_videos() {
    let found = only(&["Show/Show S03E01.mkv", "Show/Show S03E02.mkv", "Show/Saison 4/a.mkv"], &[]);
    let seasons: Vec<Option<u32>> = found.groups.iter().map(|g| g.season).collect();
    assert_eq!(seasons, [Some(3), Some(4)]);
    assert_eq!(only(&["Show/Show S03E01.mkv", "Show/Show S04E01.mkv"], &[]).groups[0].season, None);
}

#[test]
fn extras_only() {
    let found = only(&["Fog/extras/a.mkv"], &[]);
    assert_eq!((found.row.count, found.groups.len()), (1, 1));
}
