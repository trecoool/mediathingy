//! What Syncthing's index knows of single files, as answered by `/rest/db/file` and `/rest/db/localchanged`.
use crate::dates::seconds;
use crate::error::Error;
use crate::queue::Local;
use serde::Deserialize;

/// Answer of `/rest/db/file`: the version to have, and the one of this device.
#[derive(Deserialize)]
struct Known {
    global: Version,
    local: Version,
}

/// Without a name when there is none.
#[derive(Deserialize)]
struct Version {
    name: String,
    deleted: bool,
    /// Such as a file ignored by the device it is on.
    invalid: bool,
    #[serde(default)]
    size: i64,
    #[serde(default)]
    modified: String,
    #[serde(rename = "localFlags", default)]
    flags: u32,
}

/// Flag of a file added or changed here in a receive-only folder: never sent as one to have.
const ONLY_HERE: u32 = 1 << 3;

impl Version {
    fn counts(&self) -> bool {
        !self.name.is_empty() && !self.deleted && !self.invalid
    }
}

fn read(json: &[u8]) -> Result<Known, Error> {
    serde_json::from_slice(json).map_err(|e| Error::Tree(e.to_string()))
}

/// The version that the index has of a file kept out here, from another device then.
fn shared(json: &[u8]) -> Result<Option<Version>, Error> {
    let file = read(json)?;
    // Not known as kept out yet: the version of the index may be this very file.
    if file.local.counts() {
        return Err(Error::NotScanned);
    }
    Ok(Some(file.global).filter(Version::counts))
}

/// Whether another device has a file that is kept out here.
pub fn is_shared(json: &[u8]) -> Result<bool, Error> {
    Ok(shared(json)?.is_some())
}

/// Whether it is this very file, as far as its size tells, and its date when `dated`.
pub fn is_same(json: &[u8], file: &Local, dated: bool) -> Result<bool, Error> {
    let has_date = |version: &Version| file.modified.is_some() && seconds(&version.modified) == file.modified;
    Ok(shared(json)?.is_some_and(|version| {
        version.name == file.path && i64::try_from(file.size) == Ok(version.size) && (!dated || has_date(&version))
    }))
}

/// Whether another device has any version of a file that is let in here, in a receive-only folder. Also true for
/// one that Syncthing counts as up to date: it takes care of it. An error until the file is scanned.
pub fn is_known(json: &[u8]) -> Result<bool, Error> {
    let Known { global, local } = read(json)?;
    if global.counts() || local.counts() {
        return Ok(true);
    }
    if local.name.is_empty() || local.deleted || local.flags & ONLY_HERE == 0 {
        return Err(Error::NotScanned);
    }
    Ok(false)
}

/// Answer of `/rest/db/localchanged`, page by page.
#[derive(Deserialize)]
struct Page {
    files: Vec<Version>,
}

/// What was added or changed here in a receive-only folder, and whether there can be more after this page of `size`.
pub fn changed(json: &[u8], size: usize) -> Result<(Vec<String>, bool), Error> {
    let page: Page = serde_json::from_slice(json).map_err(|e| Error::Tree(e.to_string()))?;
    let more = page.files.len() >= size;
    Ok((page.files.into_iter().filter(|file| !file.deleted).map(|file| file.name).collect(), more))
}
