use mediathingy_core::provider::{provider, Device, Watch};
use mediathingy_core::Error;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

fn device(id: &str) -> Device {
    Device { id: id.into(), name: format!("Device {id}") }
}

#[test]
fn which_device_is_waited_for() {
    let others = [device("A"), device("B")];
    assert_eq!(provider("", &[]), Err(Error::NotShared));
    assert_eq!(provider("A", &[]), Err(Error::NotShared));
    for chosen in ["", "A", "B"] {
        assert_eq!(provider(chosen, &others[..1]), Ok(&others[0]), "the only one");
    }
    assert_eq!(provider("B", &others), Ok(&others[1]));
    assert_eq!(provider("", &others), Err(Error::NoProvider));
    assert_eq!(provider("C", &others), Err(Error::NoProvider), "not sharing any more");
}

/// What Syncthing says at 12:00:00.
struct Fake {
    state: &'static str,
    sequence: i64,
    connection: Value,
    events: Value,
}

/// Connected for long, last news at 11:54.
fn quiet() -> Fake {
    Fake {
        state: "valid",
        sequence: 70,
        connection: json!({"connected": true, "startedAt": "2024-01-02T10:00:00Z"}),
        events: json!([
            {"time": "2024-01-02T11:00:00.5Z", "type": "Starting", "data": null},
            update("11:54:00", "A", "media"),
        ]),
    }
}

fn update(time: &str, device: &str, folder: &str) -> Value {
    json!({"time": format!("2024-01-02T{time}.123Z"), "type": "RemoteIndexUpdated", "data": {"device": device, "folder": folder}})
}

fn with(event: Value) -> Fake {
    let mut fake = quiet();
    fake.events.as_array_mut().unwrap().push(event);
    fake
}

impl Fake {
    fn answer(&self, path: &str, query: &[(&str, &str)]) -> Result<Vec<u8>, String> {
        let answer = match path {
            "/rest/db/completion" => {
                assert!(query.contains(&("folder", "media")));
                json!({"remoteState": self.state, "sequence": self.sequence})
            }
            "/rest/system/connections" => {
                json!({"connections": {"A": self.connection}, "total": {"at": "2024-01-02T13:00:00+01:00"}})
            }
            // With "events" it would be another buffer, empty at first.
            "/rest/events" if !query.iter().any(|(name, _)| *name == "events") => self.events.clone(),
            _ => return Err(format!("unexpected {path}")),
        };
        Ok(serde_json::to_vec(&answer).unwrap())
    }

    fn check(&self, watch: &mut Watch, now: Instant) -> Result<(), Error> {
        watch.check("media", &device("A"), &|path, query| self.answer(path, query), now)
    }

    /// Once the app has seen it for long enough.
    fn settled(&self) -> Result<(), Error> {
        let (mut watch, start) = (Watch::default(), Instant::now());
        assert!(self.check(&mut watch, start).is_err(), "never at once");
        self.check(&mut watch, start + Duration::from_secs(60))
    }
}

fn settling() -> Result<(), Error> {
    Err(Error::Settling("Device A".into()))
}

#[test]
fn a_quiet_index_is_complete() {
    assert_eq!(quiet().settled(), Ok(()));
    assert_eq!(with(update("11:55:00", "A", "media")).settled(), Ok(()));
    assert_eq!(with(update("11:59:00", "B", "media")).settled(), Ok(()), "another device");
    assert_eq!(with(update("11:59:00", "A", "other")).settled(), Ok(()), "another folder");
}

#[test]
fn something_came_lately() {
    assert_eq!(with(update("11:55:01", "A", "media")).settled(), settling());
    assert_eq!(with(update("12:30:00", "A", "media")).settled(), settling(), "since the question, or the clock moved");
    let event = |kind: &str, data: Value| with(json!({"time": "2024-01-02T11:58:00Z", "type": kind, "data": data}));
    assert_eq!(event("ClusterConfigReceived", json!({"device": "A"})).settled(), settling());
    assert_eq!(event("ClusterConfigReceived", json!({"device": "B"})).settled(), Ok(()));
    assert_eq!(event("FolderResumed", json!({"id": "media", "label": ""})).settled(), settling());
    assert_eq!(event("FolderResumed", json!({"id": "other", "label": ""})).settled(), Ok(()));
    let undated = with(json!({"time": "?", "type": "RemoteIndexUpdated", "data": {"device": "A", "folder": "media"}}));
    assert_eq!(undated.settled(), settling());
}

#[test]
fn events_that_do_not_go_back_far_enough() {
    let late = json!([{"time": "2024-01-02T11:56:00Z", "type": "Starting", "data": {}}]);
    for events in [json!([]), late] {
        assert_eq!(Fake { events, ..quiet() }.settled(), settling());
    }
}

#[test]
fn connected_too_recently() {
    let (old, new) = ("2024-01-02T10:00:00Z", "2024-01-02T11:58:00Z");
    for connection in [
        json!({"connected": true, "startedAt": new}),
        json!({"connected": false, "startedAt": "0001-01-01T00:00:00Z"}),
        json!({"connected": true, "startedAt": old, "primary": {"startedAt": new}}),
        json!({"connected": true, "startedAt": old, "primary": {"startedAt": old}, "secondary": [{"startedAt": new}]}),
        json!({"connected": true, "startedAt": "?"}),
    ] {
        assert_eq!(Fake { connection: connection.clone(), ..quiet() }.settled(), settling(), "{connection}");
    }
    let connection = json!({"connected": true, "startedAt": old, "primary": {"startedAt": old}, "secondary": null});
    assert_eq!(Fake { connection, ..quiet() }.settled(), Ok(()));
}

#[test]
fn a_provider_that_is_not_there() {
    for (state, sequence) in [("unknown", 70), ("paused", 70), ("notSharing", 70), ("valid", 0)] {
        let fake = Fake { state, sequence, ..quiet() };
        assert_eq!(fake.settled(), Err(Error::Absent("Device A".into())));
    }
}

#[test]
fn the_app_has_to_see_it_still() {
    let (mut watch, start) = (Watch::default(), Instant::now());
    let at = |seconds: u64| start + Duration::from_secs(seconds);
    let moved = Fake { sequence: 71, ..quiet() };
    assert_eq!(quiet().check(&mut watch, at(0)), settling());
    assert_eq!(quiet().check(&mut watch, at(59)), settling());
    assert_eq!(moved.check(&mut watch, at(70)), settling(), "it moved");
    assert_eq!(moved.check(&mut watch, at(129)), settling());
    assert_eq!(moved.check(&mut watch, at(130)), Ok(()));
    assert_eq!(quiet().check(&mut watch, at(131)), settling(), "lower: another index");

    let gone = Fake { state: "unknown", ..quiet() };
    assert!(gone.check(&mut watch, at(200)).is_err());
    assert_eq!(quiet().check(&mut watch, at(201)), settling(), "from the start after an absence");
    let silent = |_: &str, _: &[(&str, &str)]| Err("no answer".to_string());
    assert_eq!(watch.check("media", &device("A"), &silent, at(270)), Err(Error::Source("no answer".into())));
    assert_eq!(quiet().check(&mut watch, at(271)), settling());
    let other = watch.check("media", &device("B"), &|path, query| quiet().answer(path, query), at(400));
    assert_eq!(other, Err(Error::Settling("Device B".into())), "another provider");
}
