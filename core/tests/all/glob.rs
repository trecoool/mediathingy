//! Glob patterns as Syncthing reads them: `*`, `**`, `?`, `[a-z]`, `{a,b}`, `\` to escape.
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq)]
enum Part {
    Char(char),
    /// `?`
    One,
    /// `*`
    Many,
    /// `**`
    Any,
    Class {
        not: bool,
        ranges: Vec<(char, char)>,
    },
}

/// Beyond this many `{a,b}` combinations a pattern is refused.
const MAX_CHOICES: usize = 1024;

#[derive(Debug, Clone)]
pub struct Glob {
    /// Plain characters every match starts with.
    start: Vec<char>,
    /// One sequence per combination of `{a,b}`.
    choices: Vec<Vec<Part>>,
}

impl Glob {
    pub fn parse(pattern: &str) -> Option<Glob> {
        let choices = sequence(&mut pattern.chars().peekable(), false)?;
        let mut start = plain_start(&choices[0]);
        for choice in &choices[1..] {
            let common = start.iter().zip(plain_start(choice)).take_while(|(a, b)| *a == b).count();
            start.truncate(common);
        }
        Some(Glob { start, choices })
    }

    /// Matches the whole text, or a folder it is in. `inside_only` leaves out the whole text.
    pub fn matches(&self, text: &[char], inside_only: bool) -> bool {
        text.starts_with(&self.start) && self.choices.iter().any(|parts| run(parts, text, inside_only))
    }
}

fn plain_start(parts: &[Part]) -> Vec<char> {
    parts.iter().map_while(|p| if let Part::Char(c) = p { Some(*c) } else { None }).collect()
}

fn sequence(input: &mut Peekable<Chars>, in_braces: bool) -> Option<Vec<Vec<Part>>> {
    let mut done = Vec::new();
    let mut open: Vec<Vec<Part>> = vec![Vec::new()];
    while let Some(c) = input.next() {
        let part = match c {
            '\\' => Part::Char(input.next()?),
            '?' => Part::One,
            '*' => {
                let mut stars = 1;
                while input.next_if_eq(&'*').is_some() {
                    stars += 1;
                }
                if stars == 1 {
                    Part::Many
                } else {
                    Part::Any
                }
            }
            '[' => class(input)?,
            '{' => {
                let inner = sequence(input, true)?;
                if open.len() * inner.len() > MAX_CHOICES {
                    return None;
                }
                open = open.iter().flat_map(|a| inner.iter().map(move |b| [a.as_slice(), b].concat())).collect();
                continue;
            }
            ',' if in_braces => {
                done.append(&mut open);
                open.push(Vec::new());
                continue;
            }
            '}' if in_braces => {
                done.append(&mut open);
                return Some(done);
            }
            c => Part::Char(c),
        };
        open.iter_mut().for_each(|parts| parts.push(part.clone()));
    }
    if in_braces {
        None
    } else {
        Some(open)
    }
}

fn class(input: &mut Peekable<Chars>) -> Option<Part> {
    let not = input.next_if(|c| *c == '!' || *c == '^').is_some();
    let mut ranges = Vec::new();
    loop {
        let from = match input.next()? {
            ']' if !ranges.is_empty() => return Some(Part::Class { not, ranges }),
            '\\' => input.next()?,
            c => c,
        };
        let mut to = from;
        if input.peek() == Some(&'-') {
            input.next();
            match input.next()? {
                ']' => {
                    ranges.extend([(from, from), ('-', '-')]);
                    return Some(Part::Class { not, ranges });
                }
                '\\' => to = input.next()?,
                c => to = c,
            }
        }
        ranges.push((from, to));
    }
}

/// Follows every possible position in the pattern at once.
fn run(parts: &[Part], text: &[char], inside_only: bool) -> bool {
    let mut at = vec![false; parts.len() + 1];
    at[0] = true;
    skip_stars(parts, &mut at);
    for &c in text {
        if c == '/' && at[parts.len()] {
            return true;
        }
        let mut next = vec![false; parts.len() + 1];
        for (i, part) in parts.iter().enumerate().filter(|(i, _)| at[*i]) {
            match part {
                Part::Char(wanted) => next[i + 1] |= c == *wanted,
                Part::One => next[i + 1] |= c != '/',
                Part::Class { not, ranges } => {
                    next[i + 1] |= c != '/' && ranges.iter().any(|(from, to)| (*from..=*to).contains(&c)) != *not
                }
                Part::Many => next[i] |= c != '/',
                Part::Any => next[i] = true,
            }
        }
        if !next.contains(&true) {
            return false;
        }
        skip_stars(parts, &mut next);
        at = next;
    }
    at[parts.len()] && !inside_only
}

/// A star can also match nothing.
fn skip_stars(parts: &[Part], at: &mut [bool]) {
    for (i, part) in parts.iter().enumerate() {
        if at[i] && matches!(part, Part::Many | Part::Any) {
            at[i + 1] = true;
        }
    }
}
