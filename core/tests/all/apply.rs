//! A folder that checks at every call that nothing unwanted can come in.
use crate::choices::{file, folder, local, show, start, ticked};
use crate::sample::lines;
use mediathingy_core::ignore::{compose, leftovers, read, ArtworkTypes, Block, List};
use mediathingy_core::{apply, clean, Choices, Error, Folder};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq)]
pub enum Failure {
    /// The call does nothing.
    Before,
    /// The call works but its answer is lost.
    After,
}

/// What Syncthing makes of the lines it is given.
type Keeps = fn(&[String]) -> Vec<String>;

pub struct Fake {
    pub list: RefCell<Vec<String>>,
    paused: Cell<bool>,
    pub saved: RefCell<Choices>,
    /// The block that has to be in place.
    wanted: Block,
    calls: RefCell<Vec<String>>,
    pub fails_at: Cell<Option<(usize, Failure)>>,
    keeps: Keeps,
}

fn trimmed(lines: &[String]) -> Vec<String> {
    lines.iter().map(|l| l.trim().to_string()).collect()
}

impl Fake {
    pub fn new(saved: &Choices, list: &str, paused: bool) -> Fake {
        Fake {
            list: RefCell::new(lines(list)),
            paused: Cell::new(paused),
            saved: RefCell::new(saved.clone()),
            wanted: saved.block().clone(),
            calls: RefCell::default(),
            fails_at: Cell::new(None),
            keeps: trimmed,
        }
    }

    fn call<T>(&self, name: &str, effect: impl FnOnce() -> T) -> Result<T, String> {
        let number = self.calls.borrow().len();
        self.calls.borrow_mut().push(name.into());
        let failure = self.fails_at.get().filter(|(at, _)| *at == number).map(|(_, failure)| failure);
        if failure == Some(Failure::Before) {
            return Err("no answer".into());
        }
        let result = effect();
        if failure == Some(Failure::After) {
            return Err("no answer".into());
        }
        Ok(result)
    }

    fn is_safe(&self) -> bool {
        self.list.borrow().starts_with(&compose(&[], &self.wanted).unwrap())
    }

    /// As after a restart of the app: only what was saved is known.
    pub fn run(&self) -> Result<(), Error> {
        let mut choices = self.saved.borrow().clone();
        self.calls.borrow_mut().clear();
        apply(&mut choices, self)
    }

    pub fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

impl Folder for Fake {
    fn list(&self) -> Result<List, String> {
        self.call("list", || List { ignore: Some(self.list.borrow().clone()), ..List::default() })
    }

    fn write(&self, lines: &[String]) -> Result<(), String> {
        self.call("write", || *self.list.borrow_mut() = (self.keeps)(lines))
    }

    fn is_paused(&self) -> Result<bool, String> {
        self.call("is paused", || self.paused.get())
    }

    fn set_paused(&self, paused: bool) -> Result<(), String> {
        assert!(paused || self.is_safe(), "resumed without its filter");
        assert!(!paused || pending(&self.saved.borrow()), "paused without being saved");
        self.call(if paused { "pause" } else { "resume" }, || self.paused.set(paused))
    }

    fn save(&self, choices: &Choices) -> Result<(), String> {
        self.call("save", || drop(self.saved.replace(choices.clone())))
    }
}

/// Season 1 loses its first episode, season 2 all it has.
pub fn unticked() -> Choices {
    let mut choices = ticked(&[folder("lib/Show/S1"), folder("lib/Show/S2")]);
    let files = local(&["lib/Show/S1/a.mkv", "lib/Show/S1/b.mkv", "lib/Show/S2/a.mkv"]);
    choices.untick(&[file("lib/Show/S1/a.mkv"), folder("lib/Show/S2")], &[show()], &files, 100).unwrap();
    choices
}

fn started() -> Choices {
    let mut choices = ticked(&[]);
    choices.start(ArtworkTypes::default(), BTreeSet::new(), None, 0);
    choices
}

/// The list these choices write above another.
fn list_of(choices: &Choices, below: &str) -> String {
    compose(&lines(below), choices.block()).unwrap().join("\n")
}

fn pending(choices: &Choices) -> bool {
    let saved = serde_json::to_value(choices).unwrap();
    saved["taking_away"] == true || saved["resume"] == true
}

#[test]
fn unticking_goes_in_order() {
    let fake = Fake::new(&unticked(), "/mine\n*", false);
    fake.run().unwrap();
    assert_eq!(fake.calls(), ["list", "is paused", "save", "pause", "write", "list", "resume", "save"]);
    assert!(fake.list.borrow().ends_with(&lines("/mine\n*")));
    assert!(!fake.paused.get() && !pending(&fake.saved.borrow()));
    assert_eq!(fake.saved.borrow().queue(), unticked().queue());
}

#[test]
fn ticking_does_not_pause() {
    let fake = Fake::new(&ticked(&[folder("lib/Show/S1")]), &list_of(&ticked(&[]), "/mine"), false);
    fake.run().unwrap();
    assert_eq!(fake.calls(), ["list", "write", "list", "save"]);
    fake.run().unwrap();
    assert_eq!(fake.calls(), ["list", "list", "save"]);
}

/// Lists that someone else changed: more than what is wanted may be coming.
fn loose_lists() -> Vec<String> {
    let wanted = list_of(&ticked(&[folder("lib/Show/S1")]), "/mine");
    vec![
        String::new(),
        "/mine\n*".into(),
        format!("!*.mkv\n{wanted}"),
        wanted.replacen('\n', "\n!*.mkv\n", 1),
        wanted.replacen("\n*\n", "\n", 1),
        wanted.replace("// tick", "// tick x"),
        wanted.replace("// <<<", "//"),
        list_of(&ticked(&[folder("lib/Show/S1"), folder("lib/Show/S2")]), ""),
    ]
}

#[test]
fn a_loose_list_is_written_again_with_a_pause() {
    let choices = ticked(&[folder("lib/Show/S1")]);
    for list in loose_lists() {
        let fake = Fake::new(&choices, &list, false);
        fake.run().unwrap();
        assert_eq!(fake.calls(), ["list", "is paused", "save", "pause", "write", "list", "resume", "save"], "{list}");
        assert!(!fake.paused.get());
        let fake = Fake::new(&choices, &list, true);
        fake.run().unwrap();
        assert!(fake.paused.get(), "paused by the user");
    }
}

/// The list is right, but a download still follows an older one.
#[test]
fn an_interruption_pauses_even_with_the_right_list() {
    let mut choices = ticked(&[folder("lib/Show/S1")]);
    let list = list_of(&choices, "");
    choices.interrupt();
    let fake = Fake::new(&choices, &list, false);
    fake.run().unwrap();
    assert_eq!(fake.calls(), ["list", "is paused", "save", "pause", "list", "resume", "save"]);
    assert!(!fake.paused.get() && !pending(&fake.saved.borrow()));
    let fake = Fake::new(&choices, &list, true);
    fake.run().unwrap();
    assert!(fake.paused.get(), "paused by the user");
}

#[test]
fn a_new_folder_runs_once_its_filter_is_there() {
    let fake = Fake::new(&started(), "", true);
    fake.run().unwrap();
    assert_eq!(fake.calls(), ["list", "is paused", "write", "list", "resume", "save"]);
    assert!(!fake.paused.get());
}

#[test]
fn a_folder_paused_by_the_user_stays_paused() {
    let fake = Fake::new(&unticked(), "", true);
    fake.run().unwrap();
    assert!(fake.paused.get() && !pending(&fake.saved.borrow()));
}

#[test]
fn saving_leaves_a_paused_folder_paused() {
    let mut choices = ticked(&[folder("lib/Show/S1")]);
    start(&mut choices);
    for paused in [false, true] {
        let fake = Fake::new(&choices, "/mine", paused);
        fake.run().unwrap();
        assert_eq!(fake.paused.get(), paused);
        assert!(!pending(&fake.saved.borrow()));
    }
}

#[test]
fn resuming_waits_for_our_list() {
    let mut choices = ticked(&[folder("lib/Show/S1")]);
    choices.resume();
    for list in loose_lists() {
        let fake = Fake::new(&choices, &list, true);
        fake.run().unwrap();
        assert_eq!(fake.calls(), ["list", "is paused", "write", "list", "resume", "save"], "{list}");
        assert!(!fake.paused.get() && !pending(&fake.saved.borrow()));
    }
    let fake = Fake { keeps: |_| Vec::new(), ..Fake::new(&choices, "", true) };
    assert_eq!(fake.run(), Err(Error::NotWritten));
    assert!(fake.paused.get());
}

/// Every call fails in turn, then it runs again from what was saved.
fn interrupt(new: &dyn Fn() -> Fake) {
    let whole = new();
    whole.run().unwrap();
    let calls = whole.calls();
    for (at, call) in calls.iter().enumerate() {
        for failure in [Failure::Before, Failure::After] {
            let fake = new();
            fake.fails_at.set(Some((at, failure)));
            assert_eq!(fake.run(), Err(Error::Source("no answer".into())), "{call}");
            assert_eq!(fake.calls(), calls[..=at], "went on after a failure");
            fake.fails_at.set(None);
            fake.run().unwrap();
            assert_eq!(fake.paused.get(), whole.paused.get(), "{call}");
            assert_eq!(*fake.list.borrow(), *whole.list.borrow());
            assert_eq!(*fake.saved.borrow(), *whole.saved.borrow());
        }
    }
}

#[test]
fn any_interruption_ends_right() {
    for choices in [unticked(), started(), ticked(&[folder("lib/Show/S1")])] {
        for paused in [false, true] {
            interrupt(&|| Fake::new(&choices, "/mine", paused));
        }
    }
}

#[test]
fn a_list_not_kept_as_written_stops_everything() {
    let altered: [Keeps; 4] = [
        |_| Vec::new(),
        |lines| lines[..lines.len() - 1].to_vec(),
        |lines| [&["!*.mkv".to_string()], lines].concat(),
        |lines| lines.iter().filter(|l| *l != "*").cloned().collect(),
    ];
    for keeps in altered {
        let fake = Fake { keeps, ..Fake::new(&unticked(), "", false) };
        assert_eq!(fake.run(), Err(Error::NotWritten));
        assert!(fake.paused.get());
        assert!(pending(&fake.saved.borrow()));
    }
}

/// It is not written, but nothing can come in either.
#[test]
fn a_refused_list_pauses() {
    let fake = Fake::new(&ticked(&[]), "#escape=|", false);
    assert_eq!(fake.run(), Err(Error::EscapeChanged));
    assert_eq!(fake.calls(), ["list", "is paused", "save", "pause"]);
    fake.list.borrow_mut().clear();
    fake.run().unwrap();
    assert!(!fake.paused.get());
}

#[test]
fn choices_are_read_back_from_the_list() {
    let fake = Fake::new(&unticked(), "", false);
    fake.run().unwrap();
    let block = read(&fake.list.borrow()).unwrap().unwrap();
    assert_eq!(block, *fake.saved.borrow().block());
}

#[test]
fn cleaning_leaves_only_the_block() {
    let choices = ticked(&[folder("lib/Show/S1")]);
    let below = "// mine\n!/lib/Other/**\n\n#include shared.txt\n*";
    let fake = Fake::new(&choices, &list_of(&choices, below), false);
    let seen = leftovers(&fake.list.borrow());
    assert_eq!(seen, ["// mine", "!/lib/Other/**", "#include shared.txt", "*"]);
    clean(&mut choices.clone(), &fake, &seen).unwrap();
    assert_eq!(fake.calls(), ["list", "write", "list", "save"]);
    assert_eq!(fake.list.borrow().join("\n"), list_of(&choices, ""));
}

#[test]
fn cleaning_removes_nothing_the_user_did_not_see() {
    let choices = ticked(&[folder("lib/Show/S1")]);
    let fake = Fake::new(&choices, &list_of(&choices, "/mine\n/new"), false);
    assert_eq!(clean(&mut choices.clone(), &fake, &lines("/mine")), Err(Error::ListChanged));
    assert_eq!(fake.calls(), ["list"]);
}
