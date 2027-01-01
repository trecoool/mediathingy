//! Title and year guessed from a folder or file name, when no `.nfo` gives them.
use crate::numbering::episode;

const RELEASE: &[&str] = &[
    "480p", "576p", "720p", "1080p", "2160p", "4k", "uhd", "bluray", "brrip", "bdrip", "webrip", "web-dl", "hdtv",
    "dvdrip", "x264", "x265", "h264", "h265", "hevc", "multi", "vostfr",
];

fn as_year(text: &str) -> Option<u32> {
    if text.len() != 4 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok().filter(|y| (1880..=2040).contains(y))
}

fn after_parens(name: &str) -> impl Iterator<Item = (u32, &str)> {
    name.match_indices('(').filter_map(|(i, _)| {
        let after = &name[i + 1..];
        Some((as_year(after.get(..4)?)?, &after[4..]))
    })
}

/// "(1999)" anywhere in the name.
pub fn year_in(name: &str) -> Option<u32> {
    after_parens(name).find(|(_, rest)| rest.starts_with(')')).map(|(year, _)| year)
}

fn without_brackets(name: &str) -> String {
    let (mut out, mut closing) = (String::new(), None);
    for (i, c) in name.char_indices() {
        match (closing, c) {
            (Some(end), _) if c == end => closing = None,
            (Some(_), _) => {}
            (None, '[') if name[i..].contains(']') => closing = Some(']'),
            (None, '{') if name[i..].contains('}') => closing = Some('}'),
            (None, _) => out.push(c),
        }
    }
    out.trim().to_string()
}

/// "Some.Film.2010.1080p.x264-GRP" -> "Some Film", 2010
fn from_release(name: &str) -> (String, Option<u32>) {
    let words: Vec<&str> = name.split(['.', '_']).filter(|w| !w.is_empty()).collect();
    let mut end = words.len();
    for (i, word) in words.iter().enumerate().skip(1) {
        if episode(word).is_some() {
            return (words[..=i].join(" "), None);
        }
        if RELEASE.contains(&word.to_lowercase().as_str()) {
            end = i;
            break;
        }
    }
    let year = |i: usize| as_year(words[i].trim_matches(['(', ')']));
    match (1..end).rev().find(|i| year(*i).is_some()) {
        Some(i) => (words[..i].join(" "), year(i)),
        None => (words[..end].join(" "), None),
    }
}

fn without_year(title: &str) -> &str {
    let is_group = |text: &str| text.len() == 6 && year_in(text).is_some();
    let mut title = title.trim();
    if title.get(..6).is_some_and(is_group) {
        title = title[6..].trim_start();
    }
    match title.len().checked_sub(6).and_then(|i| title.split_at_checked(i)) {
        Some((before, last)) if is_group(last) => before.trim_end(),
        _ => title,
    }
}

pub fn title_and_year(name: &str) -> (String, Option<u32>) {
    let mut year = after_parens(name).next().map(|(year, _)| year);
    let mut title = without_brackets(name);
    if !name.trim().contains(' ') {
        let (words, found) = from_release(&title);
        title = words;
        year = year.or(found);
    }
    let title = without_year(&title);
    (if title.is_empty() { name } else { title }.to_string(), year)
}
