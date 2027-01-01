//! The device that provides the media, and whether its index can be trusted to be complete.
//!
//! Nothing tells that an index is complete. It has to be quiet for a while: Syncthing's own events tell it, as they
//! go on while the app is closed, and the app sees it for a moment too, as nothing comes to a sleeping device.
use crate::dates::seconds;
use crate::error::Error;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// In seconds, about what Syncthing takes to notice a dead connection.
const QUIET: i64 = 300;
/// Seen by the app, with a clock that stops while the device sleeps.
const STILL: Duration = Duration::from_secs(60);

/// Another device sharing the folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Device {
    pub id: String,
    pub name: String,
}

/// `others` = every other device sharing the folder. `chosen` only matters when there are several.
pub fn provider<'d>(chosen: &str, others: &'d [Device]) -> Result<&'d Device, Error> {
    match others {
        [] => Err(Error::NotShared),
        [only] => Ok(only),
        _ => others.iter().find(|device| device.id == chosen).ok_or(Error::NoProvider),
    }
}

/// Answer of `/rest/db/completion`.
#[derive(Deserialize)]
struct Completion {
    #[serde(rename = "remoteState")]
    state: String,
    /// That of the last entry received.
    sequence: i64,
}

/// Answer of `/rest/system/connections`.
#[derive(Deserialize)]
struct Connections {
    connections: BTreeMap<String, Connection>,
    total: Clock,
}

/// Syncthing's own.
#[derive(Deserialize)]
struct Clock {
    at: String,
}

#[derive(Deserialize)]
struct Connection {
    connected: bool,
    /// Of the oldest one when there are several to the same device.
    #[serde(rename = "startedAt")]
    started: String,
    #[serde(default)]
    primary: Option<Start>,
    #[serde(default)]
    secondary: Option<Vec<Start>>,
}

#[derive(Deserialize)]
struct Start {
    #[serde(rename = "startedAt")]
    started: String,
}

impl Connection {
    /// Of the newest one: the index could be coming through it.
    fn since(&self) -> Option<i64> {
        if !self.connected {
            return None;
        }
        let others = self.primary.iter().chain(self.secondary.iter().flatten()).map(|start| &start.started);
        let all: Option<Vec<i64>> = others.chain([&self.started]).map(|time| seconds(time)).collect();
        all?.into_iter().max()
    }
}

/// One of those `/rest/events` still has, oldest first.
#[derive(Deserialize)]
struct Event {
    time: String,
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    data: Value,
}

impl Event {
    /// Whether something of this index came, or can be about to come.
    fn concerns(&self, folder: &str, device: &str) -> bool {
        match self.kind.as_str() {
            "RemoteIndexUpdated" => self.data["device"] == device && self.data["folder"] == folder,
            // Its folders were announced again, maybe with another index.
            "ClusterConfigReceived" => self.data["device"] == device,
            "FolderResumed" => self.data["id"] == folder,
            _ => false,
        }
    }
}

/// In doubt, no.
fn is_quiet(connections: &Connections, events: &[Event], folder: &str, device: &str) -> bool {
    let Some(limit) = seconds(&connections.total.at).map(|now| now - QUIET) else { return false };
    let before = |time: Option<i64>| time.is_some_and(|time| time <= limit);
    before(connections.connections.get(device).and_then(Connection::since))
        // Otherwise older ones are missing: there were too many, or Syncthing has just started.
        && before(events.first().and_then(|event| seconds(&event.time)))
        && events.iter().filter(|event| event.concerns(folder, device)).all(|event| before(seconds(&event.time)))
}

/// Asks Syncthing: path and query.
pub type Get<'a> = &'a dyn Fn(&str, &[(&str, &str)]) -> Result<Vec<u8>, String>;

fn ask<T: DeserializeOwned>(get: Get, path: &str, query: &[(&str, &str)]) -> Result<T, Error> {
    let answer = get(path, query).map_err(Error::Source)?;
    serde_json::from_slice(&answer).map_err(|e| Error::Source(format!("Unexpected answer of Syncthing to {path}: {e}")))
}

/// What the app saw of the index of the provider.
#[derive(Default)]
pub struct Watch(Option<Seen>);

struct Seen {
    folder: String,
    device: String,
    sequence: i64,
    since: Instant,
}

impl Watch {
    /// Fails, with the reason, unless the index of this device can be trusted to be complete.
    pub fn check(&mut self, folder: &str, device: &Device, get: Get, now: Instant) -> Result<(), Error> {
        let last = self.0.take();
        let query = [("folder", folder), ("device", device.id.as_str())];
        let Completion { state, sequence } = ask(get, "/rest/db/completion", &query)?;
        if state != "valid" || sequence <= 0 {
            return Err(Error::Absent(device.name.clone()));
        }
        let same = |seen: &Seen| (seen.folder.as_str(), &seen.device, seen.sequence) == (folder, &device.id, sequence);
        let since = last.filter(same).map_or(now, |seen| seen.since);
        self.0 = Some(Seen { folder: folder.into(), device: device.id.clone(), sequence, since });
        let settling = || Err(Error::Settling(device.name.clone()));
        if now.duration_since(since) < STILL {
            return settling();
        }
        // The events last, so that none is missed.
        let connections = ask(get, "/rest/system/connections", &[])?;
        let events: Vec<Event> = ask(get, "/rest/events", &[("since", "0"), ("timeout", "0")])?;
        if !is_quiet(&connections, &events, folder, &device.id) {
            return settling();
        }
        Ok(())
    }
}
