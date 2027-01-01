//! Syncthing's folders: those it has, and those other devices offer.
use crate::files::real;
pub use crate::synced::Synced;
use crate::syncthing::{Failure, Link};
use mediathingy_core::ignore::List;
use mediathingy_core::place::normal;
use mediathingy_core::provider::Device;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const CONFIG: &str = "/rest/config/folders";

#[derive(Clone)]
pub struct SyncthingFolder {
    pub id: String,
    /// Its label, or its id without one.
    pub name: String,
    /// "" for an offered folder.
    pub path: String,
    pub kind: String,
    /// By other devices, and not in this Syncthing yet.
    pub offered: bool,
    /// The other devices sharing or offering it.
    pub others: Vec<Device>,
}

#[derive(Deserialize)]
struct Offer {
    #[serde(rename = "offeredBy")]
    offered_by: BTreeMap<String, Value>,
}

fn field(value: &Value, name: &str) -> String {
    value[name].as_str().unwrap_or_default().into()
}

fn name(label: String, id: &str) -> String {
    if label.is_empty() {
        id.into()
    } else {
        label
    }
}

/// Its name is its id when it has none.
fn device(devices: &[Value], id: String) -> Device {
    let found = devices.iter().find(|d| d["deviceID"] == id.as_str());
    Device { name: name(found.map(|d| field(d, "name")).unwrap_or_default(), &id), id }
}

pub fn all(link: &Link) -> Result<Vec<SyncthingFolder>, Failure> {
    let status: Value = link.get("/rest/system/status", &[])?;
    let (tilde, own) = (field(&status, "tilde"), field(&status, "myID"));
    let devices: Vec<Value> = link.get("/rest/config/devices", &[])?;
    let folders: Vec<Value> = link.get(CONFIG, &[])?;
    let mut all: Vec<SyncthingFolder> = folders
        .iter()
        .map(|f| {
            let id = field(f, "id");
            let path = real(normal(&field(f, "path"), &tilde));
            let sharing = f["devices"].as_array().into_iter().flatten().map(|d| field(d, "deviceID"));
            let others = sharing.filter(|id| *id != own).map(|id| device(&devices, id)).collect();
            let (name, kind) = (name(field(f, "label"), &id), field(f, "type"));
            SyncthingFolder { id, name, path, kind, offered: false, others }
        })
        .collect();

    let offers: Option<BTreeMap<String, Offer>> = link.get("/rest/cluster/pending/folders", &[])?;
    for (id, offer) in offers.unwrap_or_default() {
        if all.iter().all(|f| f.id != id) {
            let label = offer.offered_by.values().map(|o| field(o, "label")).find(|l| !l.is_empty());
            let others = offer.offered_by.into_keys().map(|id| device(&devices, id)).collect();
            let name = name(label.unwrap_or_default(), &id);
            all.push(SyncthingFolder { id, name, path: String::new(), kind: String::new(), offered: true, others });
        }
    }
    Ok(all)
}

/// The other devices sharing or offering this folder. Empty when Syncthing does not know it.
pub fn others(link: &Link, id: &str) -> Result<Vec<Device>, Failure> {
    let found = all(link)?.into_iter().find(|folder| folder.id == id);
    Ok(found.map(|folder| folder.others).unwrap_or_default())
}

/// Makes the folder download one file after the other, by path. Tells whether it did not before.
pub fn in_order(config: &mut Value) -> bool {
    let before = config.clone();
    config["order"] = json!("alphabetic");
    config["copiers"] = json!(1);
    *config != before
}

/// Accepts an offered folder, paused: it has no filter yet.
pub fn create(link: &Link, folder: &SyncthingFolder, place: &str) -> Result<(), Failure> {
    let mut config: Value = link.get("/rest/config/defaults/folder", &[])?;
    config["id"] = json!(folder.id);
    config["label"] = json!(folder.name);
    config["path"] = json!(place);
    config["type"] = json!("receiveonly");
    config["paused"] = json!(true);
    in_order(&mut config);
    config["devices"] = folder.others.iter().map(|device| json!({ "deviceID": device.id })).collect();
    link.post(CONFIG, &[], &config)
}

pub fn ignores(link: &Link, id: &str) -> Result<List, Failure> {
    link.get("/rest/db/ignores", &[("folder", id)])
}
