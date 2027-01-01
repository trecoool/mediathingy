//! Season, episode and part numbers written in names: "Season 01", "S01E02", "Disc 2".
use crate::guess::year_in;

const SEASONS: &[&str] = &["season", "saison", "staffel", "temporada", "stagione"];
const PARTS: &[&str] = &[
    "series", "special", "specials", "volume", "vol", "book", "livre", "tome", "chapter", "chapitre", "part", "partie",
    "arc", "episode", "ep", "cd", "dvd", "disc", "disk",
];

/// A word and the number after it: `rest` follows the digits.
struct Marker<'a> {
    start: usize,
    word: &'a str,
    gap: usize,
    digits: &'a str,
    rest: &'a str,
}

fn lead(text: &str, keep: impl Fn(char) -> bool) -> &str {
    &text[..text.find(|c: char| !keep(c)).unwrap_or(text.len())]
}

fn is_gap(c: char) -> bool {
    " ._-".contains(c)
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

fn markers(text: &str) -> Vec<Marker<'_>> {
    let (mut found, mut start) = (Vec::new(), 0);
    while let Some(c) = text[start..].chars().next() {
        let run = lead(&text[start..], char::is_alphanumeric);
        if run.is_empty() {
            start += c.len_utf8();
            continue;
        }
        let word = lead(run, char::is_alphabetic);
        let after = &text[start + word.len()..];
        let gap = lead(after, is_gap).len();
        let digits = lead(&after[gap..], is_digit);
        found.push(Marker { start, word, gap, digits, rest: &after[gap + digits.len()..] });
        start += run.len();
    }
    found
}

impl Marker<'_> {
    fn number(&self, max_digits: usize) -> Option<u32> {
        if self.digits.len() > max_digits {
            return None;
        }
        self.digits.parse().ok()
    }

    /// "Season 1", anywhere in a name.
    fn long_season(&self) -> Option<u32> {
        let known = SEASONS.contains(&self.word) || (self.start == 0 && self.word == "series");
        self.number(4).filter(|_| known)
    }

    /// "S01", alone or followed by an episode.
    fn short_season(&self) -> Option<u32> {
        let mut after = self.rest.chars();
        let ends = match after.next() {
            None => true,
            Some('e') => after.next().is_some_and(is_digit),
            Some(c) => !c.is_alphanumeric(),
        };
        self.number(2).filter(|_| self.word == "s" && self.gap == 0 && ends)
    }

    /// "S01E02", "s1.e2" or "1x02".
    fn episode(&self) -> Option<(u32, u32)> {
        let season = self.number(4).filter(|_| self.gap == 0)?;
        let digits = match self.word {
            "s" => lead(self.rest.trim_start_matches(is_gap).strip_prefix('e')?, is_digit),
            "" if self.digits.len() < 3 => lead(self.rest.strip_prefix('x')?, is_digit),
            _ => return None,
        };
        if self.word.is_empty() && digits.len() != 2 || digits.len() > 4 {
            return None;
        }
        Some((season, digits.parse().ok()?))
    }
}

fn plain_number(name: &str) -> Option<u32> {
    if name.len() > 4 || !name.chars().all(is_digit) {
        return None;
    }
    name.parse().ok()
}

/// Number of a season folder; specials are 0.
pub fn season(folder: &str) -> Option<u32> {
    let name = folder.to_lowercase();
    if name == "specials" || name == "special" {
        return Some(0);
    }
    let found = markers(&name).iter().find_map(|m| m.long_season().or(m.short_season()));
    found.or(plain_number(&name))
}

/// Season and episode written in a file name.
pub fn episode(file: &str) -> Option<(u32, u32)> {
    markers(&file.to_lowercase()).iter().find_map(Marker::episode)
}

/// A folder that is a piece of its parent (season, disc, volume), never a title of its own.
pub fn is_part(folder: &str) -> bool {
    let name = folder.to_lowercase();
    if plain_number(&name).is_some() || name == "bdmv" || name == "video_ts" {
        return true;
    }
    let found = markers(&name);
    let leads = found.first().is_some_and(|m| {
        let alone = m.word.len() + m.gap == name.len();
        m.start == 0 && (PARTS.contains(&m.word) || SEASONS.contains(&m.word)) && (alone || !m.digits.is_empty())
    });
    let has_year = year_in(folder).is_some();
    leads || found.iter().any(|m| m.short_season().is_some() || (!has_year && m.long_season().is_some()))
}
