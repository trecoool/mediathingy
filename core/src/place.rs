//! Where a folder is on the device: paths of Syncthing and of Android's folder picker, made comparable.
use crate::error::Error;

const INTERNAL: &str = "/storage/emulated/0";
const TREE: &str = "content://com.android.externalstorage.documents/tree/";

/// Absolute path of a folder chosen in the system's picker.
pub fn from_tree(uri: &str) -> Result<String, Error> {
    let id = uri.strip_prefix(TREE).and_then(|rest| decode(rest.split('/').next()?)).ok_or(Error::Place)?;
    let (volume, path) = id.split_once(':').ok_or(Error::Place)?;
    let root = match volume {
        "primary" => INTERNAL.to_string(),
        card if is_card(card) => format!("/storage/{card}"),
        _ => return Err(Error::Place),
    };
    Ok(normal(&format!("{root}/{path}"), ""))
}

/// Such as "ABCD-1234".
fn is_card(volume: &str) -> bool {
    volume.len() == 9 && volume.bytes().enumerate().all(|(i, b)| if i == 4 { b == b'-' } else { b.is_ascii_hexdigit() })
}

fn decode(text: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let mut parts = text.split('%');
    bytes.extend(parts.next()?.bytes());
    for part in parts {
        bytes.push(u8::from_str_radix(part.get(..2)?, 16).ok()?);
        bytes.extend(part[2..].bytes());
    }
    String::from_utf8(bytes).ok()
}

/// One spelling for each path. `tilde` = what Syncthing puts for `~`, from `/rest/system/status`.
pub fn normal(path: &str, tilde: &str) -> String {
    let path = match path.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => format!("{tilde}{rest}"),
        _ => path.to_string(),
    };
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => drop(parts.pop()),
            part => parts.push(part),
        }
    }
    format!("/{}", parts.join("/"))
}

/// The usual path of Android's internal storage instead of its other one. From `normal`.
pub fn internal(path: &str) -> String {
    match path.strip_prefix("/sdcard") {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => format!("{INTERNAL}{rest}"),
        _ => path.to_string(),
    }
}

/// Path of a folder relative to another it is in, "" when they are the same. Both from `normal`.
/// `any_case` = names that differ only by their case are the same.
pub fn relative(folder: &str, container: &str, any_case: bool) -> Option<String> {
    let same = |a: &str, b: &str| a == b || (any_case && a.to_lowercase() == b.to_lowercase());
    let mut parts = folder.split('/').filter(|part| !part.is_empty());
    for part in container.split('/').filter(|part| !part.is_empty()) {
        parts.next().filter(|own| same(own, part))?;
    }
    Some(parts.collect::<Vec<_>>().join("/"))
}
