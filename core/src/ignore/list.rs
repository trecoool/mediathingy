//! Answer of `/rest/db/ignores`, for the media folder or for a folder around it.
use super::ticks::escape;
use crate::error::Error;
use serde::Deserialize;

/// Syncthing gives `null` for what it does not have.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct List {
    /// The lines of the list, trimmed.
    pub ignore: Option<Vec<String>>,
    /// Every rule in order, with `#include` resolved.
    pub expanded: Option<Vec<String>>,
    pub error: Option<String>,
}

/// The line a list needs to ignore a folder, given by its path inside.
pub fn line_for(folder: &str) -> String {
    format!("/{}", escape(folder))
}

impl List {
    fn check(&self) -> Result<(), Error> {
        match self.error.as_deref() {
            None | Some("") => Ok(()),
            Some(error) => Err(Error::List(error.into())),
        }
    }

    /// Refused when Syncthing cannot apply them.
    pub fn lines(&self) -> Result<&[String], Error> {
        self.check()?;
        Ok(self.ignore.as_deref().unwrap_or_default())
    }

    /// Whether a plain line names this folder or one above it, before any `!` rule. In doubt: no.
    pub fn leaves_out(&self, folder: &str) -> Result<bool, Error> {
        self.check()?;
        let above = folder.match_indices('/').map(|(i, _)| &folder[..i]);
        let names: Vec<String> = above.chain([folder]).filter(|f| !f.is_empty()).map(escape).collect();
        for rule in self.expanded.iter().flatten() {
            let rule = rule.strip_prefix("(?d)").unwrap_or(rule);
            let (rule, any_case) = rule.strip_prefix("(?i)").map_or((rule, false), |rest| (rest, true));
            if rule.starts_with('!') {
                return Ok(false);
            }
            let rule = rule.strip_prefix('/').unwrap_or(rule);
            if names.iter().any(|name| name == rule || (any_case && name.to_lowercase() == rule)) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
