use crate::rules::{Rules, Verdict};
use crate::sample::lines;
use mediathingy_core::ignore::{compose, line_for, overruled, read, ArtworkTypes, Block, List, Tick, Ticks};
use mediathingy_core::Error;

fn block(ticks: &[Tick]) -> Block {
    let mut block = Block::default();
    ticks.iter().for_each(|t| block.ticks.tick(t.clone()));
    block
}

fn folder(path: &str) -> Tick {
    Tick::folder(path).unwrap()
}

fn file(path: &str) -> Tick {
    Tick::file(path).unwrap()
}

const BEGIN: &str = "// >>> mediathingy";
const END: &str = "// <<< mediathingy";

#[test]
fn the_block_goes_on_top_and_replaces_the_old_one() {
    let mine = lines("// mine  \n.*\n\n  *.bak\n#include more\n\t/after\n*");
    let trimmed = lines("// mine\n.*\n\n*.bak\n#include more\n/after\n*");
    let wanted = block(&[file("lib/Fog/fog.mkv"), folder("lib/Show/Season 1")]);
    let after = compose(&mine, &wanted).unwrap();
    assert_eq!(after[0], BEGIN);
    let end = after.iter().position(|line| line == END).unwrap();
    assert_eq!(after[end - 1], "*");
    assert_eq!(after[end + 1..], trimmed);
    assert_eq!(read(&after), Ok(Some(wanted.clone())));
    assert_eq!(compose(&after, &wanted).unwrap(), after);

    let old_below = [&trimmed[..2], &after[..=end], &trimmed[2..]].concat();
    assert_eq!(compose(&old_below, &wanted).unwrap(), after);
    let other = block(&[folder("lib/Rain")]);
    assert_eq!(compose(&old_below, &other).unwrap(), compose(&mine, &other).unwrap());
}

#[test]
fn damaged_markers_never_remove_a_line_of_the_user() {
    let fresh = compose(&lines("/a\n/b"), &Block::default()).unwrap();
    for list in [
        format!("{BEGIN}\n/a\n/b"),
        format!("/a\n/b\n{END}"),
        format!("{END}\n/a\n{BEGIN}\n/b"),
        format!("{BEGIN}\n/a\n{BEGIN}\n/old\n{END}\n/b\n{END}"),
    ] {
        assert_eq!(read(&lines(&list)), Err(Error::Markers), "{list}");
        assert_eq!(compose(&lines(&list), &Block::default()).unwrap(), fresh, "{list}");
    }
    assert_eq!(read(&lines("/a\n*")), Ok(None));
}

#[test]
fn exact_lines() {
    let mut wanted = block(&[file("lib/Fog [x]/fog.mkv"), folder("lib/Show")]);
    wanted.hidden = ["Old [x] ".to_string()].into();
    let list = compose(&[], &wanted).unwrap();
    let expected = [
        BEGIN,
        "// tick f \"lib/Fog [x]/fog.mkv\"",
        "!/lib/Fog \\[x\\]/fog.mkv",
        "(?i)!/lib/Fog \\[x\\]/fog*.{srt,ass,ssa,sub,idx,vtt}",
        "// tick v \"lib/Show\"",
        "(?i)!/lib/Show/*.{mkv,mp4,avi,m4v,ts,m2ts,mts,mov,wmv,iso,vob,webm,mpg,mpeg,flv,divx,ogm,rmvb,srt,ass,ssa,sub,idx,vtt}",
        "// skip \"Old [x] \"",
        "/Old \\[x\\] /",
        "// filter {\"poster\":true,\"banner\":true}",
        ".*",
    ];
    assert_eq!(list[..10], expected);
    assert!(list.iter().all(|line| line.trim() == line));
}

#[test]
fn damaged_lines_are_refused() {
    let bad = ["// tick v lib/Show", "// tick x \"lib\"", "// tick", "// skip x", "// filter {\"posters\":true}"];
    for line in bad {
        let list = lines(&format!("{BEGIN}\n{line}\n{END}"));
        assert!(matches!(read(&list), Err(Error::BadLine(_))), "{line}");
    }
    for line in ["// tick v \"../out\"", "// tick f \"lib/a.txt\"", "// skip \"a/b\"", "// skip \"..\""] {
        let list = lines(&format!("{BEGIN}\n{line}\n{END}"));
        assert!(matches!(read(&list), Err(Error::BadPath(_))), "{line}");
    }
}

#[test]
fn an_escape_line_is_refused() {
    assert_eq!(compose(&lines("#escape=|\n*"), &Block::default()), Err(Error::EscapeChanged));
}

#[test]
fn hidden_libraries_only_let_ticks_in() {
    let mut wanted = block(&[folder("Old/Fog")]);
    for name in ["Old", "a*b", "[x]"] {
        wanted.hidden.insert(name.into());
    }
    let list = compose(&[], &wanted).unwrap();
    let rules = Rules::parse(&list);
    for out in ["Old/Rain/rain.nfo", "Old/poster.jpg", "a*b/a.nfo", "[x]/a.nfo"] {
        assert!(rules.ignores(out), "{out}");
    }
    for kept in ["Old/Fog/fog.mkv", "axb/a.nfo", "x/a.nfo", "lib/Old/a.nfo"] {
        assert!(!rules.ignores(kept), "{kept}");
    }
    for bad in ["", "a/b", "..", "a\n!*"] {
        let block = Block { hidden: [bad.to_string()].into(), ..Block::default() };
        assert!(matches!(compose(&[], &block), Err(Error::BadPath(_))), "{bad:?}");
    }
}

#[test]
fn rules_without_effect_are_told() {
    let list = compose(&lines("// mine\n\n/lib\n!*.txt"), &block(&[folder("lib/Fog")])).unwrap();
    assert_eq!(overruled(&list), ["/lib", "!*.txt"]);
    assert_eq!(Rules::parse(&list).verdict("lib/a.nfo"), Verdict::Synced(Some(6)));
}

fn answer(json: &str) -> List {
    serde_json::from_str(json).unwrap()
}

#[test]
fn a_list_syncthing_cannot_use_is_refused() {
    assert_eq!(answer(r#"{"ignore":null,"expanded":null,"error":null}"#).lines(), Ok(&[][..]));
    assert_eq!(answer(r#"{"ignore":["*"],"expanded":[],"error":""}"#).lines().unwrap(), ["*"]);
    let broken = answer(r#"{"ignore":["{"],"expanded":[],"error":"parse error"}"#);
    assert_eq!(broken.lines(), Err(Error::List("parse error".into())));
    assert_eq!(broken.leaves_out("a"), Err(Error::List("parse error".into())));
}

#[test]
fn only_a_plain_line_leaves_a_folder_out() {
    let leaves_out = |rules: &[&str], folder: &str| {
        let expanded = Some(rules.iter().map(|r| r.to_string()).collect());
        List { expanded, ..List::default() }.leaves_out(folder).unwrap()
    };
    for rules in [
        &["/Films"][..],
        &["Films", "**/Films"],
        &["/Other", "*.tmp", "/Films/Mine", "!/Films/Mine/x"],
        &["(?d)(?i)/films/mine"],
    ] {
        assert!(leaves_out(rules, "Films/Mine"), "{rules:?}");
    }
    for rules in [
        &[][..],
        &["/films"],
        &["/Films/Mine/x"],
        &["/Film"],
        &["/Films/*"],
        &["*"],
        &["Mine"],
        &["!/Films/x", "/Films"],
        &["(?d)(?i)!/x", "/Films"],
    ] {
        assert!(!leaves_out(rules, "Films/Mine"), "{rules:?}");
    }
    assert_eq!(line_for("My [films]"), "/My \\[films\\]");
    assert!(leaves_out(&["/My \\[films\\]"], "My [films]"));
    assert!(!leaves_out(&["/My [films]"], "My [films]"));
    assert!(!leaves_out(&["/"], ""));
}

#[test]
fn unsafe_paths_are_refused() {
    let bad = [
        "",
        "/lib/a.mkv",
        "lib//a.mkv",
        "lib/../a.mkv",
        "..",
        "./a.mkv",
        "lib/",
        "a\n*/x.mkv",
        "a\r/x.mkv",
        "a\0/x.mkv",
        "a\u{85}/x.mkv",
        "a\u{2028}/x.mkv",
    ];
    for path in bad {
        assert!(matches!(Tick::folder(path), Err(Error::BadPath(_))), "{path:?}");
        assert!(matches!(Tick::file(path), Err(Error::BadPath(_))), "{path:?}");
    }
    assert!(Tick::file("lib/notes.txt").is_err());
    assert!(Tick::file("lib/a.mkv\n!*").is_err());
}

#[test]
fn odd_names_round_trip_and_match_only_themselves() {
    let names = [
        "a*b",
        "[ab]",
        "{a,b}",
        "a\\b",
        "what?",
        "é 日本",
        "tick v \"x\"",
        "!not",
        "(?i)x",
        "#include y",
        "-",
        "a, b",
        "\"q\"",
    ];
    for name in names {
        let (dir, video) = (format!("lib/{name}"), format!("lib/{name}/{name}.mkv"));
        for tick in [folder(&dir), file(&video)] {
            let list = compose(&[], &block(&[tick])).unwrap();
            assert_eq!(compose(&list, &read(&list).unwrap().unwrap()).unwrap(), list, "{name}");
            let rules = Rules::parse(&list);
            assert!(!rules.ignores(&video), "{name}");
            assert!(!rules.ignores(&format!("lib/{name}/{name}.fr.srt")), "{name}");
            assert!(rules.ignores("lib/axb/axb.mkv") && rules.ignores("lib/a/a.mkv"), "{name}");
            assert!(rules.ignores(&format!("lib/{name}/sub/{name}.mkv")), "{name}");
        }
    }
}

#[test]
fn ticking_a_folder_absorbs_its_files() {
    let mut ticks = Ticks::default();
    ticks.tick(file("lib/Show/S1/a.mkv"));
    ticks.tick(file("lib/Show/S2/a.mkv"));
    ticks.tick(folder("lib/Show/S1"));
    ticks.tick(file("lib/Show/S1/b.mkv"));
    let paths: Vec<&str> = ticks.iter().map(Tick::path).collect();
    assert_eq!(paths, ["lib/Show/S1", "lib/Show/S2/a.mkv"]);
    assert!(ticks.covers("lib/Show/S1/any.mkv") && !ticks.covers("lib/Show/S1/sub/any.mkv"));
}

#[test]
fn unticking_a_file_keeps_its_siblings() {
    let mut ticks = Ticks::default();
    ticks.tick(folder("lib/Show/S1"));
    let siblings = ["lib/Show/S1/a.mkv", "lib/Show/S1/b.mkv", "lib/Show/S1/c.mkv", "lib/Show/S2/d.mkv"];
    let gone = file("lib/Show/S1/b.mkv");
    assert!(matches!(ticks.untick(&gone, &[]), Err(Error::UnknownFile(_))));
    assert!(ticks.covers("lib/Show/S1/b.mkv"));
    ticks.untick(&gone, &siblings).unwrap();
    let paths: Vec<&str> = ticks.iter().map(Tick::path).collect();
    assert_eq!(paths, ["lib/Show/S1/a.mkv", "lib/Show/S1/c.mkv"]);
    ticks.untick(&folder("lib/Show/S1"), &[]).unwrap();
    assert_eq!(ticks, Ticks::default());
}

#[test]
fn saved_blocks_come_back_checked() {
    let mut saved = block(&[file("lib/Fog/fog.mkv"), folder("lib/Show")]);
    saved.artwork = ArtworkTypes { banner: false, ..ArtworkTypes::default() };
    saved.hidden.insert("Old".into());
    let json = serde_json::to_string(&saved).unwrap();
    assert_eq!(serde_json::from_str::<Block>(&json).unwrap(), saved);
    let unit: Tick = serde_json::from_str(r#"{"kind":"f","path":"lib/Fog/fog.mkv"}"#).unwrap();
    assert_eq!(unit, file("lib/Fog/fog.mkv"));
    for bad in [r#"{"kind":"f","path":"lib/a.txt"}"#, r#"{"kind":"v","path":"../a"}"#, r#"{"kind":"x","path":"a"}"#] {
        assert!(serde_json::from_str::<Tick>(bad).is_err(), "{bad}");
    }
}
