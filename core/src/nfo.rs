//! What the app keeps of an `.nfo` file. Many are not valid XML: any input gives an answer.
use crate::dates::{is_date, timestamp};
use crate::markup::{attribute, decode, plain, tokens, Token};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Nfo {
    /// Describes an episode, not a whole title.
    pub is_episode: bool,
    pub title: String,
    pub show: String,
    pub original: String,
    pub sort: String,
    pub year: Option<u32>,
    pub plot: String,
    pub rating: Option<f64>,
    pub critic: Option<f64>,
    pub runtime: Option<u32>,
    pub parental: String,
    pub genres: Vec<String>,
    pub directors: Vec<String>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub added: String,
    pub released: String,
    pub more: More,
}

/// What only the page of a title shows. Left empty for an episode: there are thousands.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct More {
    pub cast: Vec<Actor>,
    pub writers: Vec<String>,
    pub tagline: String,
    pub studios: Vec<String>,
    pub countries: Vec<String>,
    /// "" or `tt` and digits: it becomes part of a link.
    pub imdb: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Actor {
    pub name: String,
    pub role: String,
}

const ROOTS: &[&str] = &["movie", "tvshow", "episodedetails", "musicvideo", "season", "video"];
/// Read directly under the root only: actors, sets and streams have titles and names of their own.
const FIELDS: &[&str] = &[
    "title",
    "originaltitle",
    "showtitle",
    "sorttitle",
    "year",
    "premiered",
    "releasedate",
    "aired",
    "plot",
    "outline",
    "rating",
    "runtime",
    "genre",
    "director",
    "season",
    "episode",
    "dateadded",
    "criticrating",
    "mpaa",
    "actor",
    "credits",
    "writer",
    "tagline",
    "studio",
    "country",
    "imdbid",
    "imdb_id",
    "uniqueid",
    "id",
];
/// Read under an actor.
const ACTOR_FIELDS: &[&str] = &["name", "role", "type", "order", "sortorder"];
/// With these, all that an actor never closed can hold.
const ACTOR_OTHERS: &[&str] = &["thumb", "profile", "tmdbid", "imdbid", "tvdbid"];
const MOST_ACTORS: usize = 50;

#[derive(Default)]
struct Fields {
    values: HashMap<String, Vec<String>>,
    actors: Vec<Fields>,
}

impl Fields {
    fn every<'f>(&'f self, names: &'f [&'f str]) -> impl Iterator<Item = &'f String> {
        names.iter().filter_map(move |name| self.values.get(*name)).flatten()
    }

    fn first(&self, names: &[&str]) -> String {
        self.every(names).next().cloned().unwrap_or_default()
    }

    /// Without duplicates.
    fn list(&self, names: &[&str], max: usize) -> Vec<String> {
        let mut kept: Vec<String> = Vec::new();
        for value in self.every(names) {
            if kept.len() < max && !kept.contains(value) {
                kept.push(value.clone());
            }
        }
        kept
    }
}

pub fn parse(bytes: &[u8]) -> Nfo {
    let text = decode(bytes);
    let tokens = tokens(&text);
    let mut entries = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let Some((name, close)) = opening(&tokens[i]).filter(|(name, _)| ROOTS.contains(name)) else {
            i += 1;
            continue;
        };
        let same = |t: &Token| opening(t).is_some_and(|(n, _)| n == name);
        let cut = || tokens[i + 1..].iter().position(same).map_or(tokens.len(), |p| i + 1 + p);
        let end = close.unwrap_or_else(cut);
        entries.push((name == "episodedetails", fields(&tokens[i + 1..end], i + 1, FIELDS)));
        i = end;
    }
    if entries.is_empty() {
        entries.push((false, fields(&tokens, 0, FIELDS)));
    }
    merge(entries.iter().map(|(is_episode, fields)| read(*is_episode, fields)).collect())
}

fn opening<'t>(token: &'t Token) -> Option<(&'t str, Option<usize>)> {
    match token {
        Token::Open { name, close, .. } => Some((name.as_str(), *close)),
        _ => None,
    }
}

/// Values of the `wanted` tags found directly in a run of tokens that starts at `offset` in the file.
fn fields(tokens: &[Token], offset: usize, wanted: &[&str]) -> Fields {
    let mut found = Fields::default();
    let mut i = 0;
    while i < tokens.len() {
        let Some((name, close)) = opening(&tokens[i]) else {
            i += 1;
            continue;
        };
        let close = close.map(|c| c - offset).filter(|c| *c < tokens.len());
        // Never closed: only the text right after the tag belongs to it.
        let mut end = close.unwrap_or((i + 2).min(tokens.len()));
        let mut next = close.map_or(i + 1, |c| c + 1);
        let inner = &tokens[i + 1..end];
        let has = |names: &[&str]| inner.iter().filter_map(opening).any(|(n, _)| names.contains(&n));
        if name == "ratings" || (name == "rating" && has(&["value"])) {
            found.values.entry("rating".into()).or_default().extend(rating(&tokens[i..end]));
        } else if name == "actor" {
            end = close.unwrap_or_else(|| i + 1 + actor_length(&tokens[i + 1..]));
            next = next.max(end);
            found.actors.extend(actors(&tokens[i + 1..end], offset + i + 1));
        } else if wanted.contains(&name) {
            if close.is_some() && has(wanted) {
                (end, next) = (i + 2, i + 1);
            }
            let value = plain(&tokens[i + 1..end]);
            if !value.is_empty() && (name != "uniqueid" || is_imdb(&tokens[i])) {
                found.values.entry(name.into()).or_default().push(value);
            }
        }
        i = next;
    }
    found
}

/// Tokens belonging to an actor that is never closed.
fn actor_length(tokens: &[Token]) -> usize {
    let own = |name: &str| ACTOR_FIELDS.contains(&name) || ACTOR_OTHERS.contains(&name);
    tokens.iter().position(|t| opening(t).is_some_and(|(name, _)| !own(name))).unwrap_or(tokens.len())
}

/// The content of an actor, and of those nested in it because one is not closed.
fn actors(tokens: &[Token], offset: usize) -> Vec<Fields> {
    let nested = |t: &Token| opening(t).is_some_and(|(name, _)| name == "actor");
    let mut from = 0;
    let run = |run: &[Token]| {
        let actor = fields(run, offset + from, ACTOR_FIELDS);
        from += run.len() + 1;
        actor
    };
    tokens.split(nested).map(run).collect()
}

fn is_imdb(token: &Token) -> bool {
    let Token::Open { attributes, .. } = token else { return false };
    attribute(attributes, "type").is_some_and(|of| of.eq_ignore_ascii_case("imdb"))
}

/// Best of `<rating max=".." default=".."><value>`, brought back to 10.
fn rating(tokens: &[Token]) -> Option<String> {
    let (mut best, mut rank, mut current) = (None, 0, "");
    for (i, token) in tokens.iter().enumerate() {
        let Token::Open { name, attributes, .. } = token else { continue };
        if name == "rating" {
            current = attributes;
        } else if name == "value" {
            let Some(value) = tokens.get(i + 1..i + 2).and_then(|t| number(&plain(t))) else { continue };
            let max = attribute(current, "max").and_then(number).filter(|m| *m > 0.0).unwrap_or(10.0);
            let score = match attribute(current, "default") {
                Some("true") => 3,
                _ if max <= 10.0 => 2,
                _ => 1,
            };
            if score > rank {
                (best, rank) = (Some((value * 10.0 / max).to_string()), score);
            }
        }
    }
    best
}

fn number(text: &str) -> Option<f64> {
    text.trim().replace(',', ".").parse().ok().filter(|n: &f64| n.is_finite())
}

/// "120" or "120 min".
fn minutes(text: &str) -> Option<u32> {
    let end = text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len());
    if text[end..].trim_start().starts_with(['h', ':']) {
        return None;
    }
    text[..end].parse().ok().filter(|n| *n > 0)
}

fn year(text: &str) -> Option<u32> {
    text.get(..4)?.parse().ok().filter(|y| (1800..2200).contains(y))
}

/// The main ones first, without the directors and writers some files list as actors.
fn cast(actors: &[Fields]) -> Vec<Actor> {
    let mut sorted: Vec<&Fields> = actors.iter().collect();
    sorted.sort_by_key(|actor| actor.first(&["order", "sortorder"]).parse().unwrap_or(u32::MAX));
    let mut cast: Vec<Actor> = Vec::new();
    for actor in sorted {
        let (name, of) = (actor.first(&["name"]), actor.first(&["type"]).to_ascii_lowercase());
        let is_crew = of == "director" || of == "writer";
        if cast.len() < MOST_ACTORS && !name.is_empty() && !is_crew && cast.iter().all(|a| a.name != name) {
            cast.push(Actor { name, role: actor.first(&["role"]) });
        }
    }
    cast
}

fn is_imdb_id(text: &str) -> bool {
    text.strip_prefix("tt").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

fn more(fields: &Fields) -> More {
    let mut ids = fields.every(&["imdbid", "imdb_id", "uniqueid", "id"]);
    More {
        cast: cast(&fields.actors),
        writers: fields.list(&["credits", "writer"], 5),
        tagline: fields.first(&["tagline"]),
        studios: fields.list(&["studio"], 3),
        countries: fields.list(&["country"], 3),
        imdb: ids.find(|id| is_imdb_id(id)).cloned().unwrap_or_default(),
    }
}

fn read(is_episode: bool, fields: &Fields) -> Nfo {
    let first = |names: &[&str]| fields.first(names);
    let date = first(&["premiered", "releasedate", "aired"]);
    let day = date.get(..10).filter(|d| is_date(d) && *d >= "1800").unwrap_or_default();
    let in_range = |name: &str, max: f64| number(&first(&[name])).filter(|n| *n > 0.0 && *n <= max);
    Nfo {
        is_episode,
        title: first(&["title"]),
        show: first(&["showtitle"]),
        original: first(&["originaltitle"]),
        sort: first(&["sorttitle"]),
        year: year(&first(&["year"])).or_else(|| year(day)),
        plot: first(&["plot", "outline"]),
        rating: in_range("rating", 10.0).map(|n| (n * 10.0).round() / 10.0),
        critic: in_range("criticrating", 100.0),
        runtime: minutes(&first(&["runtime"])),
        parental: first(&["mpaa"]),
        genres: fields.list(&["genre"], 6),
        directors: fields.list(&["director"], 3),
        season: first(&["season"]).parse().ok(),
        episode: first(&["episode"]).parse().ok(),
        added: timestamp(&first(&["dateadded"])),
        released: day.to_string(),
        more: if is_episode { More::default() } else { more(fields) },
    }
}

/// One file can hold several episodes: the first one, with the titles and plots of all.
fn merge(entries: Vec<Nfo>) -> Nfo {
    let join = |get: fn(&Nfo) -> &String, separator: &str| {
        let mut parts: Vec<&str> = Vec::new();
        for part in entries.iter().map(|e| get(e).as_str()) {
            if !part.is_empty() && !parts.contains(&part) {
                parts.push(part);
            }
        }
        parts.join(separator)
    };
    let (title, plot) = (join(|e| &e.title, " / "), join(|e| &e.plot, "\n\n"));
    let first = entries.into_iter().next().unwrap_or_default();
    if first.is_episode {
        Nfo { title, plot, ..first }
    } else {
        first
    }
}
