//! Tells what an ignore list does with a path. A model of Syncthing's matching, to prove the patterns.
use crate::glob::Glob;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Index of the line that decides.
    Ignored(usize),
    /// Let through by a line, or by none.
    Synced(Option<usize>),
    /// This line cannot be evaluated here (`#include`, unreadable pattern).
    Unknown(usize),
}

#[derive(Debug)]
struct Rule {
    line: usize,
    ignores: bool,
    ignores_case: bool,
    /// Starts at the root rather than in any folder.
    rooted: bool,
    /// "folder/": what is in it, not itself.
    inside_only: bool,
    glob: Option<Glob>,
}

#[derive(Debug, Default)]
pub struct Rules(Vec<Rule>);

impl Rules {
    pub fn parse(lines: &[String]) -> Rules {
        Rules(lines.iter().enumerate().filter_map(|(i, line)| rule(i, line.trim())).collect())
    }

    /// The first matching rule wins.
    pub fn verdict(&self, path: &str) -> Verdict {
        let exact: Vec<char> = path.chars().collect();
        let lower: Vec<char> = path.to_lowercase().chars().collect();
        for rule in &self.0 {
            let Some(glob) = &rule.glob else { return Verdict::Unknown(rule.line) };
            let text = if rule.ignores_case { &lower } else { &exact };
            let mut found = glob.matches(text, rule.inside_only);
            if !rule.rooted {
                let mut folders = text.iter().enumerate().filter(|(_, c)| **c == '/');
                found = found || folders.any(|(i, _)| glob.matches(&text[i + 1..], rule.inside_only));
            }
            if found {
                return if rule.ignores { Verdict::Ignored(rule.line) } else { Verdict::Synced(Some(rule.line)) };
            }
        }
        Verdict::Synced(None)
    }

    pub fn ignores(&self, path: &str) -> bool {
        matches!(self.verdict(path), Verdict::Ignored(_))
    }
}

fn rule(line: usize, text: &str) -> Option<Rule> {
    if text.is_empty() || text.starts_with("//") {
        return None;
    }
    let mut rule = Rule { line, ignores: true, ignores_case: false, rooted: false, inside_only: false, glob: None };
    if text.starts_with("#include") || text.starts_with("#escape") {
        return Some(rule);
    }
    let mut pattern = text;
    loop {
        if let Some(rest) = pattern.strip_prefix('!').filter(|_| rule.ignores) {
            (rule.ignores, pattern) = (false, rest);
        } else if let Some(rest) = pattern.strip_prefix("(?i)") {
            (rule.ignores_case, pattern) = (true, rest);
        } else if let Some(rest) = pattern.strip_prefix("(?d)") {
            pattern = rest;
        } else {
            break;
        }
    }
    if let Some(rest) = pattern.strip_suffix('/') {
        (rule.inside_only, pattern) = (true, rest);
    }
    if let Some(rest) = pattern.strip_prefix('/') {
        (rule.rooted, pattern) = (true, rest);
    }
    let pattern = if rule.ignores_case { pattern.to_lowercase() } else { pattern.to_string() };
    rule.glob = Glob::parse(&pattern).filter(|_| !pattern.is_empty());
    Some(rule)
}
