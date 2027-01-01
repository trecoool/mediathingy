use crate::rules::{Rules, Verdict};
use crate::sample::lines;
use mediathingy_core::ignore::{compose, ArtworkTypes, Block, Tick};
use mediathingy_core::names::VIDEO;
use mediathingy_core::Choices;

const NONE: ArtworkTypes = ArtworkTypes { poster: false, banner: false };
const ALL: ArtworkTypes = ArtworkTypes { poster: true, banner: true };

#[test]
fn a_fresh_folder_keeps_videos_out() {
    for artwork in [NONE, ALL, ArtworkTypes::default()] {
        let rules = Rules::parse(&compose(&[], &Block { artwork, ..Block::default() }).unwrap());
        for ext in VIDEO {
            for name in ["fog", "poster", "movie", "Fog-poster", "banner", "fog.nfo"] {
                assert!(rules.ignores(&format!("lib/Fog/{name}.{ext}")), "{name}.{ext}");
                assert!(rules.ignores(&format!("{name}.{}", ext.to_uppercase())), "{name}.{ext}");
            }
        }
        for other in
            ["lib/Fog/fog.srt", "readme.txt", "lib/Fog/x.trickplay/320/0.jpg", ".old/Fog/poster.jpg", "lib/.p/a.nfo"]
        {
            assert!(rules.ignores(other), "{other}");
        }
        assert!(!rules.ignores("lib/Fog/Fog.NFO") && !rules.ignores("a.nfo"));
    }
}

#[test]
fn artwork_types() {
    let sets = [
        (
            ArtworkTypes { poster: true, ..NONE },
            vec!["poster.jpg", "Folder.PNG", "fog-poster.webp", "fog.poster.jpg", "season01-poster.jpg", "cover.jpeg"],
        ),
        (ArtworkTypes { banner: true, ..NONE }, vec!["banner.jpg", "fog-banner.jpg"]),
        (NONE, vec![]),
    ];
    for (filter, names) in &sets {
        for (_, others) in &sets {
            for name in others {
                let block = Block { artwork: *filter, ..Block::default() };
                assert_eq!(block.lets_in(&format!("lib/Fog/{name}")), names.contains(name), "{filter:?} {name}");
            }
        }
    }
    let never = ["fanart.jpg", "backdrop.jpg", "fog-fanart.jpg", "landscape.jpg", "logo.png", "clearlogo.webp"];
    let block = Block { artwork: ALL, ..Block::default() };
    assert!(never.iter().all(|name| !block.lets_in(&format!("lib/Fog/{name}"))));
}

const FOLDERS: &str =
    "|lib/|lib/Fog/|lib/fog/|lib/Fog/subs/|lib/Foggy/|lib/Fog/fog.mkv/|lib/Fog/x.nfo/|lib/Fog/poster.jpg/|\
lib/Season banner.old/|lib/.old/|.st/|Old/|old/|Old/Rain/|Older/|x [1]/|lib/Rain/";
const NAMES: &str = "poster|Folder|cover|movie|banner|fanart|fanart1|backdrop|landscape|clearlogo|logo|fog|Fog|fog.fr|\
fog-poster|fog.poster|fogposter|-poster|fog-Banner|fog.fanart|fog-fanart1|fog-clearlogo|fog-logo|fog-thumb|foggy|rain|\
season01-poster|season01-banner|Season.banner|seasonbanner|my season banner|season-specials-poster||.fog|.poster|\
poster.jpg|poster.nfo|fog.mkv|fog-folder|rain [x]|rain x";
const EXTS: &[&str] = &["jpg", "WebP", "gif", "nfo", "NFO", "mkv", "MP4", "srt", "SUB", "txt", "tmp", "srtx"];

/// Ticks of each kind, hidden libraries, every choice of artwork.
fn blocks() -> Vec<Block> {
    let folder = |path| Tick::folder(path).unwrap();
    let file = |path| Tick::file(path).unwrap();
    let ticks = [
        vec![],
        vec![folder("lib/Fog"), file("Old/Rain/rain.mkv")],
        vec![file("lib/Fog/fog.mkv"), file("lib/Rain/rain [x].mkv"), folder("x [1]")],
        vec![file("fog.mkv"), folder("Old"), folder("lib/.old"), file("lib/Fog/Fog.MP4")],
    ];
    let mut blocks = Vec::new();
    for ticks in ticks {
        for bits in 0..8 {
            let mut block = Block::default();
            ticks.iter().for_each(|t| block.ticks.tick(t.clone()));
            block.artwork = ArtworkTypes { poster: bits & 1 > 0, banner: bits & 2 > 0 };
            if bits & 4 > 0 {
                block.hidden = ["Old".to_string(), "x [1]".to_string()].into();
            }
            blocks.push(block);
        }
    }
    blocks
}

fn candidates() -> Vec<String> {
    let mut paths = Vec::new();
    for folder in FOLDERS.split('|') {
        for name in NAMES.split('|') {
            paths.extend(EXTS.iter().map(|ext| format!("{folder}{name}.{ext}")));
        }
        paths.extend(["poster", "mkv", "fog.mkv.srt.txt"].map(|name| format!("{folder}{name}")));
    }
    paths
}

#[test]
fn what_is_wanted_is_what_the_patterns_let_in() {
    let paths = candidates();
    for block in blocks() {
        let rules = Rules::parse(&compose(&[], &block).unwrap());
        for path in &paths {
            assert_eq!(block.lets_in(path), !rules.ignores(path), "{path} {block:?}");
        }
    }
}

/// Downloads are stopped by any change that takes a file away.
#[test]
fn a_change_that_takes_away_is_noticed() {
    let paths = candidates();
    let change = |old: &Block, new: &Block| {
        let mut choices = Choices::from(old.clone());
        choices.change(new.clone(), &[], 0);
        choices
    };
    let blocks = blocks().into_iter().map(|b| change(&b, &b).block().clone());
    let blocks: Vec<(Block, Vec<bool>)> =
        blocks.map(|b| (b.clone(), paths.iter().map(|p| b.lets_in(p)).collect())).collect();
    let mut kept = 0;
    for (old, before) in &blocks {
        for (new, after) in &blocks {
            if serde_json::to_value(change(old, new)).unwrap()["taking_away"] == false {
                kept += 1;
                assert!(before.iter().zip(after).all(|(before, after)| after >= before), "{old:?} {new:?}");
            }
        }
    }
    assert!(kept > blocks.len());
}

/// Cases from Syncthing's documentation of ignore patterns.
#[test]
fn patterns_match_as_documented() {
    let cases: [(&str, &[&str], &[&str]); 11] = [
        ("foo", &["foo", "a/foo", "a/foo/b"], &["food", "a/food"]),
        ("/foo", &["foo", "foo/bar"], &["a/foo"]),
        ("te*ne", &["telephone", "a/telephone"], &["te/ne"]),
        ("te**ne", &["telephone", "te/x/ne"], &["ten"]),
        ("te?t", &["test"], &["te/t", "tet"]),
        ("[a-c]x", &["ax", "a/cx"], &["dx"]),
        ("[!a-c]x", &["dx"], &["ax"]),
        ("*.{a,b{c,d}}", &["x.a", "y/x.bd"], &["x.b", "x.c"]),
        ("(?i)(?d)FOO", &["foo", "FoO"], &["fo"]),
        ("foo/", &["foo/a", "b/foo/a"], &["foo"]),
        ("/a/**/z", &["a/b/z", "a/b/c/z"], &["a/z", "z"]),
    ];
    for (pattern, inside, outside) in cases {
        let rules = Rules::parse(&lines(pattern));
        inside.iter().for_each(|path| assert!(rules.ignores(path), "{pattern} {path}"));
        outside.iter().for_each(|path| assert!(!rules.ignores(path), "{pattern} {path}"));
    }
    let first_wins = Rules::parse(&lines("// c\n!/a/keep\n/a\n#include x\n/b"));
    assert_eq!(first_wins.verdict("a/keep"), Verdict::Synced(Some(1)));
    assert_eq!(first_wins.verdict("a/x"), Verdict::Ignored(2));
    assert_eq!(first_wins.verdict("b"), Verdict::Unknown(3));
    assert_eq!(Rules::parse(&lines("{a")).verdict("b"), Verdict::Unknown(0));
}
