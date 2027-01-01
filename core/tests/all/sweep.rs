use crate::apply::{unticked, Failure, Fake};
use crate::choices::{file, folder, show, start, ticked};
use mediathingy_core::versions::is_shared;
use mediathingy_core::{sweep, Choices, Error};
use serde_json::{json, Value};
use std::cell::RefCell;

const DELAY: i64 = 50;
const A: &str = "lib/Show/S1/a.mkv";
const B: &str = "lib/Show/S2/a.mkv";

/// Two files queued at 100, the list in place.
fn applied() -> Fake {
    let fake = Fake::new(&unticked(), "/mine", false);
    fake.run().unwrap();
    fake
}

/// The files it asked to delete, from what was saved. `stuck` cannot be deleted.
fn run(fake: &Fake, time: i64, delay: i64, stuck: &str) -> (Result<(), Error>, Vec<String>) {
    run_with(fake, &|_| Ok(true), time, delay, stuck)
}

type Shared<'a> = &'a dyn Fn(&str) -> Result<bool, String>;

fn run_with(fake: &Fake, shared: Shared, time: i64, delay: i64, stuck: &str) -> (Result<(), Error>, Vec<String>) {
    let asked = RefCell::new(Vec::new());
    let delete = |path: &str| {
        asked.borrow_mut().push(path.to_string());
        if path == stuck {
            Err("in use".to_string())
        } else {
            Ok(())
        }
    };
    let mut choices = fake.saved.borrow().clone();
    let result = sweep(&mut choices, fake, shared, &|_, _| Err("not unmatched".into()), &delete, time, delay);
    (result, asked.into_inner())
}

fn queued(fake: &Fake) -> Vec<String> {
    fake.saved.borrow().queue().keys().cloned().collect()
}

fn edit(fake: &Fake, change: impl FnOnce(&mut Choices)) {
    change(&mut fake.saved.borrow_mut());
}

#[test]
fn waits_for_the_delay() {
    let fake = applied();
    assert_eq!(run(&fake, 149, DELAY, ""), (Ok(()), vec![]));
    assert_eq!(queued(&fake), [A, B]);
    assert_eq!([149, 150].map(|time| fake.saved.borrow().going(DELAY, time)), [0, 2]);
    assert_eq!(run(&fake, 149, 49, ""), (Ok(()), vec![A.into(), B.into()]), "the delay was changed");
    assert!(queued(&fake).is_empty());
}

#[test]
fn only_the_files_due() {
    let fake = applied();
    edit(&fake, |choices| choices.delete_files(&[B.into(), "lib/x.mkv".into()], true, 100).unwrap());
    assert_eq!(run(&fake, 100, i64::MAX, ""), (Ok(()), vec![B.into(), "lib/x.mkv".into()]));
    assert_eq!(queued(&fake), [A]);
}

#[test]
fn a_failure_is_recorded_and_tried_again() {
    let fake = applied();
    assert_eq!(run(&fake, 150, DELAY, A), (Ok(()), vec![A.into(), B.into()]));
    assert_eq!(queued(&fake), [A]);
    assert_eq!(fake.saved.borrow().queue()[A].error, "in use");
    assert_eq!(fake.saved.borrow().going(DELAY, 150), 0, "told as a failure");
    edit(&fake, |choices| choices.delete_files(&[A.into()], true, 150).unwrap());
    assert_eq!(fake.saved.borrow().going(DELAY, 150), 1, "asked again by the user");
    assert_eq!(run(&fake, 151, DELAY, ""), (Ok(()), vec![A.into()]));
    assert!(queued(&fake).is_empty());
}

#[test]
fn an_only_copy_queued_by_the_app_waits_again_as_unmatched() {
    let fake = applied();
    let shared = |path: &str| Ok(path != A);
    assert_eq!(run_with(&fake, &shared, 149, DELAY, ""), (Ok(()), vec![]));
    assert_eq!(queued(&fake), [A, B], "not due yet");
    assert_eq!(run_with(&fake, &shared, 150, DELAY, ""), (Ok(()), vec![B.into()]));
    assert_eq!(queued(&fake), [A]);
    assert_eq!(fake.saved.borrow().queue()[A].due(DELAY), 200, "the whole delay again");
    assert_eq!(run(&fake, 199, DELAY, ""), (Ok(()), vec![]));
    assert_eq!(run(&fake, 200, DELAY, ""), (Ok(()), vec![]));
    assert_eq!(fake.saved.borrow().queue()[A].error, "not unmatched", "then checked as one");
}

#[test]
fn without_an_answer_of_the_index_nothing_goes() {
    let fake = applied();
    assert_eq!(run_with(&fake, &|_| Err("no answer".into()), 150, DELAY, ""), (Ok(()), vec![]));
    assert_eq!(queued(&fake), [A, B]);
    assert_eq!(fake.saved.borrow().queue()[A].error, "no answer");
    assert_eq!(run(&fake, 151, DELAY, ""), (Ok(()), vec![A.into(), B.into()]));
}

#[test]
fn a_file_the_user_wants_deleted_goes_even_if_it_is_the_only_copy() {
    let fake = applied();
    edit(&fake, |choices| {
        choices.delete_files(&[A.into()], true, 100).unwrap();
        choices.delete_files(&["lib/x.mkv".into()], false, 100).unwrap();
    });
    assert_eq!(run_with(&fake, &|_| Ok(false), 150, DELAY, ""), (Ok(()), vec![A.into(), "lib/x.mkv".into()]));
    assert_eq!(queued(&fake), [B], "queued by the app");
    assert_eq!(fake.saved.borrow().queue()[B].due(DELAY), 200);
}

/// Queues saved before the app knew who asked.
#[test]
fn in_doubt_the_app_queued_it() {
    let fake = applied();
    let mut json = serde_json::to_value(&*fake.saved.borrow()).unwrap();
    json["queue"] = json!({A: {"since": 0, "error": ""}});
    fake.saved.replace(serde_json::from_value(json).unwrap());
    assert_eq!(run_with(&fake, &|_| Ok(false), 150, DELAY, ""), (Ok(()), vec![]));
    assert_eq!((queued(&fake), fake.saved.borrow().queue()[A].due(0)), (vec![A.to_string()], 150));
}

fn version(name: &str, deleted: bool, invalid: bool) -> Value {
    json!({"name": name, "deleted": deleted, "invalid": invalid, "size": 1})
}

#[test]
fn what_the_index_says_of_a_file() {
    let ask = |global: Value, local: Value| {
        is_shared(&serde_json::to_vec(&json!({"global": global, "local": local})).unwrap())
    };
    let (none, ignored) = (version("", false, false), version(A, false, true));
    assert_eq!(ask(version(A, false, false), ignored.clone()), Ok(true));
    assert_eq!(ask(version(A, false, false), none.clone()), Ok(true));
    assert_eq!(ask(version(A, true, false), ignored.clone()), Ok(false), "deleted elsewhere");
    assert_eq!(ask(none.clone(), ignored.clone()), Ok(false));
    assert_eq!(ask(ignored.clone(), ignored), Ok(false), "only here");
    let own = version(A, false, false);
    assert_eq!(ask(own.clone(), own), Err(Error::NotScanned));
    assert!(ask(json!({}), none).is_err() && is_shared(b"").is_err());
}

#[test]
fn nothing_goes_unless_the_list_is_ours() {
    let good = applied().list.borrow().clone();
    let other = Fake::new(&ticked(&[folder("lib/Rain")]), "", false);
    other.run().unwrap();
    for list in [
        vec![],
        good[1..].to_vec(),
        good[..5].to_vec(),
        [&["!*.mkv".to_string()], &good[..]].concat(),
        other.list.borrow().clone(),
    ] {
        let fake = applied();
        fake.list.replace(list);
        assert_eq!(run(&fake, 999, DELAY, ""), (Err(Error::NotApplied), vec![]));
        assert_eq!(queued(&fake), [A, B]);
    }
    let fake = applied();
    fake.fails_at.set(Some((fake.calls().len(), Failure::Before)));
    assert_eq!(run(&fake, 999, DELAY, ""), (Err(Error::Source("no answer".into())), vec![]));
}

#[test]
fn nothing_goes_before_the_choices_are_applied() {
    let not_applied = (Err(Error::NotApplied), vec![]);
    assert_eq!(run(&Fake::new(&unticked(), "", false), 999, DELAY, ""), not_applied);
    let fake = applied();
    edit(&fake, |choices| {
        choices.untick(&[file("lib/Show/S1/b.mkv")], &[show()], &[], 200).unwrap();
    });
    assert_eq!(run(&fake, 999, DELAY, ""), not_applied);
    let fake = applied();
    edit(&fake, start);
    assert_eq!(run(&fake, 999, DELAY, ""), not_applied);
}

/// Even from damaged saved choices.
#[test]
fn never_a_file_wanted_outside_or_hidden() {
    let fake = applied();
    let mut json = serde_json::to_value(&*fake.saved.borrow()).unwrap();
    let bad =
        ["../out.mkv", "/a.mkv", "lib/Show/S1/b.mkv", "lib/Show/S1/b.srt", "lib/a.nfo", ".stfolder/a", "lib/.x/a"];
    for path in bad {
        json["queue"][path] = json!({"since": null, "error": ""});
    }
    fake.saved.replace(serde_json::from_value(json).unwrap());
    assert_eq!(run(&fake, 100, DELAY, ""), (Ok(()), vec![]));
    assert_eq!(queued(&fake), [A, B]);
}

/// Killed before the end is saved: the files already gone are asked for again.
#[test]
fn an_interruption_starts_over() {
    let fake = applied();
    fake.fails_at.set(Some((fake.calls().len() + 1, Failure::Before)));
    assert_eq!(run(&fake, 150, DELAY, "").0, Err(Error::Source("no answer".into())));
    assert_eq!(queued(&fake), [A, B]);
    fake.fails_at.set(None);
    assert_eq!(run(&fake, 150, DELAY, ""), (Ok(()), vec![A.into(), B.into()]));
    assert!(queued(&fake).is_empty());
}
