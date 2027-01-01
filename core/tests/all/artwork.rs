use crate::sample::{index, only, titles, DATE};
use mediathingy_core::rows::{detail, referred};
use mediathingy_core::titles::build;
use mediathingy_core::tree::parse;

fn poster(files: &[&str]) -> Option<String> {
    let mut all = vec!["Fog (2001)/Fog.mkv"];
    all.extend(files);
    only(&all, &[]).row.poster.map(|p| p.replace("100-1714551630/lib/Fog (2001)/", ""))
}

#[test]
fn poster_order() {
    assert_eq!(poster(&[]), None);
    assert_eq!(poster(&["Fog (2001)/other.jpg"]), None);
    assert_eq!(poster(&["Fog (2001)/fanart.jpg", "Fog (2001)/landscape.jpg"]), None, "never synced");
    assert_eq!(poster(&["Fog (2001)/fog.jpg", "Fog (2001)/fog-thumb.jpg"]), None, "never synced");
    assert_eq!(poster(&["Fog (2001)/fanart.jpg", "Fog (2001)/Fog-Poster.webp"]).as_deref(), Some("Fog-Poster.webp"));
    assert_eq!(poster(&["Fog (2001)/Fog-poster.jpg", "Fog (2001)/Folder.png"]).as_deref(), Some("Folder.png"));
    assert_eq!(
        poster(&["Fog (2001)/Folder.jpg", "Fog (2001)/poster.png", "Fog (2001)/Poster.jpg"]).as_deref(),
        Some("Poster.jpg")
    );
}

#[test]
fn banner() {
    let found = only(&["Fog/Fog.mkv", "Fog/Fog-banner.jpg"], &[]);
    assert_eq!(found.banner.as_deref(), Some("100-1714551630/lib/Fog/Fog-banner.jpg"));
}

#[test]
fn loose_video_ignores_the_library_poster() {
    let found = only(&["Fog.mkv", "poster.jpg", "folder.jpg"], &[]);
    assert_eq!(found.row.poster, None);
    let found = only(&["Fog.mkv", "poster.jpg", "Fog-poster.jpg"], &[]);
    assert_eq!(found.row.poster.as_deref(), Some("100-1714551630/lib/Fog-poster.jpg"));
}

#[test]
fn season_posters() {
    let found = only(
        &[
            "Show/tvshow.nfo",
            "Show/Season 01/a.mkv",
            "Show/Season 01/poster.jpg",
            "Show/season01-poster.jpg",
            "Show/Season 2/a.mkv",
            "Show/Season 2/folder.jpg",
            "Show/Specials/a.mkv",
            "Show/season-specials-poster.png",
            "Show/Season 3/a.mkv",
            "Show/top.mkv",
            "Show/poster.jpg",
        ],
        &[],
    );
    let posters: Vec<(&str, Option<&str>)> =
        found.groups.iter().map(|g| (g.name.as_str(), g.poster.as_deref())).collect();
    let expected = [
        ("", None),
        ("Season 01", Some("100-1714551630/lib/Show/season01-poster.jpg")),
        ("Season 2", Some("100-1714551630/lib/Show/Season 2/folder.jpg")),
        ("Season 3", None),
        ("Specials", Some("100-1714551630/lib/Show/season-specials-poster.png")),
    ];
    assert_eq!(posters, expected);
}

#[test]
fn images_never_synced_here_are_skipped() {
    let title = &titles(&["Fog/Fog.mkv", "Fog/poster.jpg", "Fog/folder.jpg"])[0];
    let found = detail(title, &|_| None, &|image| !image.ends_with("poster.jpg"));
    assert_eq!(found.row.poster.as_deref(), Some("100-1714551630/lib/Fog/folder.jpg"));
}

#[test]
fn a_replaced_image_has_another_reference() {
    let title = |size, date| {
        let files = [("Fog/fog.mkv", 1, DATE), ("Fog/poster.jpg", size, date)];
        let found = &build("lib", &parse(&index(&files)).unwrap())[0];
        detail(found, &|_| None, &|_| true).row.poster.unwrap()
    };
    let first = title(7, "2024-05-01T08:20:30Z");
    assert_eq!(first, title(7, DATE));
    assert_eq!(referred(&first), Some((7, "lib/Fog/poster.jpg")));
    assert_ne!(first, title(8, DATE));
    assert_ne!(first, title(7, "2024-05-01T08:20:31Z"));
    assert_eq!(title(7, "unknown"), "7-0/lib/Fog/poster.jpg");
    for bad in ["", "7/lib/a.jpg", "x-1/a.jpg", "7-1"] {
        assert_eq!(referred(bad), None, "{bad}");
    }
}
