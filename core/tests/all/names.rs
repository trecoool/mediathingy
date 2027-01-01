use mediathingy_core::dates::{seconds, timestamp};
use mediathingy_core::guess::title_and_year;
use mediathingy_core::names::{ext, is_extras, is_video, natural, parent, stem};
use mediathingy_core::numbering::{episode, is_part, season};

#[test]
fn extensions_and_stems() {
    assert_eq!(ext("a.b/Film.MKV"), "mkv");
    assert_eq!(ext("a.b/film"), "");
    assert_eq!(stem("a.b/film"), "a.b/film");
    assert_eq!(stem("a.b/film.part.mkv"), "a.b/film.part");
    assert_eq!(stem("a/.hidden"), "a/.hidden");
    assert_eq!((parent("a/b/c"), parent("a")), ("a/b", ""));
    assert!(is_video("x/Film.Mp4") && !is_video("x/.film.mkv") && !is_video("mkv") && !is_video("film.srt"));
    assert!(is_extras("Behind The Scenes") && !is_extras("Season 1"));
}

#[test]
fn natural_order() {
    let mut names = ["Part 10", "part 2", "Part 1", "Part 002b", "Épisode 3", "Part"];
    names.sort_by_cached_key(|n| natural(n));
    assert_eq!(names, ["Part", "Part 1", "part 2", "Part 002b", "Part 10", "Épisode 3"]);
    assert!(natural("99999999999999999999998") < natural("99999999999999999999999"));
}

#[test]
fn seasons() {
    let known = [
        ("Season 01", 1),
        ("saison 2 (Le Phare)", 2),
        ("SEASON_12", 12),
        ("Season 3b Special", 3),
        ("Lost Harbour Season 4 1080p", 4),
        ("Lost.Harbour.S05.1080p", 5),
        ("S06", 6),
        ("Series 7", 7),
        ("Specials", 0),
        ("Season 00 - Bonus", 0),
        ("8", 8),
        ("Season 2019", 2019),
    ];
    for (name, number) in known {
        assert_eq!(season(name), Some(number), "{name}");
    }
    for name in ["", "Extras", "Captain's 11", "The Animated Series 2 pack", "Season", "Bass 5", "S1mple"] {
        assert_eq!(season(name), None, "{name}");
    }
}

#[test]
fn episodes() {
    assert_eq!(episode("Lost.Harbour.S02E05.mkv"), Some((2, 5)));
    assert_eq!(episode("lost harbour s2 - e13.mkv"), Some((2, 13)));
    assert_eq!(episode("Lost Harbour 1x07.mkv"), Some((1, 7)));
    for name in ["Film.1920x1080.mkv", "Film.DDP5.1x264.mkv", "Film (1999).mkv", "Sea.mkv", "S01.mkv", "S01EX.mkv"] {
        assert_eq!(episode(name), None, "{name}");
    }
}

#[test]
fn parts_of_a_title() {
    for name in ["Season 1", "Specials", "CD1", "Disc 2", "Volume 3", "Part 1", "VIDEO_TS", "2019", "Harbour S01"] {
        assert!(is_part(name), "{name}");
    }
    for name in ["Hunting Season 2 (2008)", "Harbour (1999)", "Parting Ways", "Captain's 11", "Book Club (2018)"] {
        assert!(!is_part(name), "{name}");
    }
}

#[test]
fn title_and_year_from_a_name() {
    let known = [
        ("Quiet Harbour (1999)", "Quiet Harbour", Some(1999)),
        ("(1937) Quiet Harbour", "Quiet Harbour", Some(1937)),
        ("Quiet Harbour (1999) [1080p] {edition-Long}", "Quiet Harbour", Some(1999)),
        ("Harbour, The 1 (1964) Night", "Harbour, The 1 (1964) Night", Some(1964)),
        ("Quiet.Harbour.2010.1080p.x264-GRP", "Quiet Harbour", Some(2010)),
        ("2050.A.Harbour.1968.2160p", "2050 A Harbour", Some(1968)),
        ("Quiet.Harbour.S01E02.720p", "Quiet Harbour S01E02", None),
        ("Harbour", "Harbour", None),
        ("(1999)", "(1999)", Some(1999)),
        ("[x]", "[x]", None),
        ("Été (", "Été (", None),
        ("é(20é", "é(20é", None),
    ];
    for (name, title, year) in known {
        assert_eq!(title_and_year(name), (title.to_string(), year), "{name}");
    }
}

#[test]
fn dates() {
    assert_eq!(timestamp("2024-05-01T10:20:30.123+02:00"), "2024-05-01 10:20:30");
    assert_eq!(timestamp("2024-05-01"), "2024-05-01 00:00:00");
    assert_eq!(timestamp("0001-01-01T00:00:00Z"), "");
    assert_eq!(timestamp("yesterday é"), "");
    assert_eq!(seconds("1970-01-02T00:00:01Z"), Some(86_401));
    assert_eq!(seconds("2024-02-29T12:00:00Z"), Some(1_709_208_000));
    assert_eq!(seconds("2024-05-01T10:20:30.5+02:00"), seconds("2024-05-01T04:20:30.5-04:00"));
    assert_eq!(seconds("2024-05-01T10:20:30"), None);
}
