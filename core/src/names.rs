//! File and folder names: extensions, extras, natural order. Case never matters.

pub const VIDEO: &[&str] = &[
    "mkv", "mp4", "avi", "m4v", "ts", "m2ts", "mts", "mov", "wmv", "iso", "vob", "webm", "mpg", "mpeg", "flv", "divx",
    "ogm", "rmvb",
];
pub const SUBTITLE: &[&str] = &["srt", "ass", "ssa", "sub", "idx", "vtt"];
/// In order of preference.
pub const IMAGE: &[&str] = &["jpg", "png", "webp", "jpeg"];
const EXTRAS: &[&str] = &[
    "extras",
    "extra",
    "featurettes",
    "behind the scenes",
    "deleted scenes",
    "shorts",
    "clips",
    "interviews",
    "scenes",
    "trailers",
    "trailer",
    "samples",
    "sample",
    "other",
    "bonus",
];

/// Lower case, without the dot.
pub fn ext(path: &str) -> String {
    base_name(path).rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default()
}

/// The path without its extension.
pub fn stem(path: &str) -> &str {
    let start = path.len() - base_name(path).len();
    match path[start..].rfind('.') {
        Some(i) if i > 0 => &path[..start + i],
        _ => path,
    }
}

pub fn base_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

pub fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

pub fn is_video(path: &str) -> bool {
    !base_name(path).starts_with('.') && VIDEO.contains(&ext(path).as_str())
}

pub fn is_image(path: &str) -> bool {
    IMAGE.contains(&ext(path).as_str())
}

pub fn is_extras(folder: &str) -> bool {
    EXTRAS.contains(&folder.to_lowercase().as_str())
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Chunk {
    /// Digit count without leading zeros, then the digits: any length compares right.
    Number(usize, String),
    Text(String),
}

/// Sort key putting "2" before "10".
pub fn natural(text: &str) -> Vec<Chunk> {
    let text = text.to_lowercase();
    let mut rest = text.as_str();
    let mut chunks = Vec::new();
    while let Some(first) = rest.chars().next() {
        let digits = first.is_ascii_digit();
        let end = rest.find(|c: char| c.is_ascii_digit() != digits).unwrap_or(rest.len());
        let (chunk, after) = rest.split_at(end);
        chunks.push(if digits {
            let number = chunk.trim_start_matches('0');
            Chunk::Number(number.len(), number.into())
        } else {
            Chunk::Text(chunk.into())
        });
        rest = after;
    }
    chunks
}
