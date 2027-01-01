//! What Syncthing answers of single files.
use mediathingy_core::queue::Local;
use mediathingy_core::versions::{changed, is_known, is_same};
use mediathingy_core::Error;
use serde_json::{json, Value};

const FOG: &str = "lib/Fog/Fog.mkv";
const RAIN: &str = "lib/Rain/Rain.mkv";

#[test]
fn what_was_changed_here() {
    let files =
        json!([{"name": FOG, "deleted": false, "invalid": true}, {"name": RAIN, "deleted": true, "invalid": true}]);
    let page = serde_json::to_vec(&json!({"files": files, "page": 1, "perpage": 2})).unwrap();
    assert_eq!(changed(&page, 2), Ok((vec![FOG.to_string()], true)));
    assert_eq!(changed(&page, 3), Ok((vec![FOG.to_string()], false)));
    assert!(changed(b"{}", 2).is_err());
}

#[test]
fn whether_another_device_knows_a_file_let_in() {
    let path = "lib/Show/S1/a.mkv";
    let version = |name: &str, deleted: bool, flags: u32| -> Value {
        json!({"name": name, "deleted": deleted, "invalid": flags & 0b100_1111 != 0, "size": 1, "localFlags": flags})
    };
    let ask = |global: &Value, local: &Value| {
        is_known(&serde_json::to_vec(&json!({"global": global, "local": local})).unwrap())
    };
    let (none, theirs) = (version("", false, 0), version(path, false, 0));
    // Flags of Syncthing: 2 = ignored, 8 = changed in a receive-only folder, 16 = global, 64 = invalid elsewhere.
    let (ignored, own) = (version(path, false, 2), version(path, false, 8 | 16));
    assert_eq!(ask(&own, &own), Ok(false));
    assert_eq!(ask(&version(path, true, 0), &own), Ok(false), "deleted elsewhere");
    assert_eq!(ask(&version(path, false, 64), &own), Ok(false), "ignored elsewhere");
    assert_eq!(ask(&theirs, &own), Ok(true), "whatever its size");
    assert_eq!(ask(&theirs, &theirs), Ok(true), "up to date, or sent from here");
    assert_eq!(ask(&theirs, &none), Ok(true), "being downloaded");
    assert_eq!(ask(&version(path, true, 0), &theirs), Ok(true), "Syncthing is about to delete it");
    for local in [&none, &ignored, &version(path, true, 8)] {
        assert_eq!(ask(&none, local), Err(Error::NotScanned));
        assert_eq!(ask(local, local), Err(Error::NotScanned));
    }
    assert!(is_known(b"").is_err() && is_known(b"{}").is_err());
}

#[test]
fn the_same_file() {
    let here = Local { path: FOG.into(), size: 100, modified: Some(1_704_164_645) };
    let version = |name: &str, size: i64, date: &str, invalid: bool| -> Value {
        json!({"name": name, "deleted": false, "invalid": invalid, "size": size, "modified": date})
    };
    let none = version("", 0, "0001-01-01T00:00:00Z", false);
    let ask = |global: &Value, local: &Value, file: &Local, dated: bool| {
        is_same(&serde_json::to_vec(&json!({"global": global, "local": local})).unwrap(), file, dated)
    };
    let theirs = version(FOG, 100, "2024-01-02T04:04:05.678+01:00", false);
    let newer = version(FOG, 100, "2024-01-02T03:04:06Z", false);
    assert_eq!(ask(&theirs, &none, &here, true), Ok(true));
    assert_eq!(ask(&newer, &none, &here, true), Ok(false), "it could replace theirs");
    assert_eq!(ask(&newer, &none, &here, false), Ok(true));
    let undated = Local { modified: None, ..here.clone() };
    assert_eq!(ask(&version(FOG, 100, "", false), &none, &undated, true), Ok(false));
    assert_eq!(ask(&version(FOG, 101, "", false), &none, &here, false), Ok(false), "another size");
    assert_eq!(ask(&version("lib/fog/fog.mkv", 100, "", false), &none, &here, false), Ok(false));
    assert_eq!(ask(&none, &version(FOG, 100, "", true), &here, false), Ok(false));
    assert_eq!(ask(&version(FOG, 100, "", true), &none, &here, false), Ok(false), "only here, or ignored there");
    assert_eq!(ask(&theirs, &theirs, &here, false), Err(Error::NotScanned), "maybe this very file");
}
