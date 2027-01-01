use mediathingy_core::place::{from_tree, internal, normal, relative};

#[test]
fn places_from_the_picker() {
    let tree = |id: &str| from_tree(&format!("content://com.android.externalstorage.documents/tree/{id}")).ok();
    let cases = [
        ("primary%3AMovies", Some("/storage/emulated/0/Movies")),
        ("primary%3AMovies%2FMes%20films%20%C3%A9t%C3%A9", Some("/storage/emulated/0/Movies/Mes films été")),
        ("primary%3AMovies/document/primary%3AMovies%2Fx", Some("/storage/emulated/0/Movies")),
        ("primary%3A", Some("/storage/emulated/0")),
        ("12AB-34cd%3AFilms", Some("/storage/12AB-34cd/Films")),
        ("home%3AFilms", None),
        ("..%3AFilms", None),
        ("raw%3A%2Fsdcard", None),
        ("primary", None),
        ("primary%3", None),
        ("primary%3A%FF", None),
        ("", None),
    ];
    for (id, path) in cases {
        assert_eq!(tree(id).as_deref(), path, "{id}");
    }
    assert!(from_tree("content://com.android.providers.downloads.documents/tree/primary%3AMovies").is_err());
}

#[test]
fn one_spelling_for_each_path() {
    let home = "/home/me";
    for path in ["~/Films", "/home/me/Films/", "/home//me/./Films", "/home/me/x/../Films"] {
        assert_eq!(normal(path, home), "/home/me/Films", "{path}");
    }
    assert_eq!(normal("~", home), home);
    assert_eq!(normal("/sdcard", home), "/sdcard");
}

#[test]
fn one_path_for_the_internal_storage() {
    assert_eq!(internal("/sdcard/Films"), "/storage/emulated/0/Films");
    assert_eq!(internal("/sdcard"), "/storage/emulated/0");
    for path in ["/storage/emulated/0/Films", "/data/sdcard", "/sdcard2/Films"] {
        assert_eq!(internal(path), path);
    }
}

#[test]
fn a_folder_in_another() {
    for any_case in [true, false] {
        let relative = |folder: &str, container: &str| relative(folder, container, any_case);
        assert_eq!(relative("/a/Films/Mine", "/a/Films").as_deref(), Some("Mine"));
        assert_eq!(relative("/a/b", "/").as_deref(), Some("a/b"));
        assert_eq!(relative("/a/Films2", "/a/Films"), None);
        assert_eq!(relative("/a", "/a/Films"), None);
    }
    assert_eq!(relative("/a/Films/Mine", "/A/films", true).as_deref(), Some("Mine"));
    assert_eq!(relative("/a/É", "/A/é", true).as_deref(), Some(""));
    assert_eq!(relative("/a/Films/Mine", "/a/films", false), None);
}
