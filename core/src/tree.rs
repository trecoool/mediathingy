//! Syncthing's index of a folder, as answered by `/rest/db/browse`.
use crate::error::Error;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Node {
    pub name: String,
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(rename = "modTime", default)]
    pub modified: String,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    children: Option<Vec<Node>>,
}

/// An absent or `null` list is an empty one.
pub fn parse(json: &[u8]) -> Result<Vec<Node>, Error> {
    let nodes: Option<Vec<Node>> = serde_json::from_slice(json).map_err(|e| Error::Tree(e.to_string()))?;
    Ok(nodes.unwrap_or_default())
}

impl Node {
    pub fn is_dir(&self) -> bool {
        let kind = self.kind.to_uppercase();
        kind.ends_with("DIRECTORY") && !kind.contains("SYMLINK")
    }

    fn is_visible(&self) -> bool {
        !self.name.is_empty() && !self.name.starts_with('.') && !self.name.contains('/')
    }

    pub fn dirs(&self) -> impl Iterator<Item = &Node> {
        dirs(self.children.as_deref().unwrap_or_default())
    }

    pub fn files(&self) -> impl Iterator<Item = &Node> {
        files(self.children.as_deref().unwrap_or_default())
    }
}

/// Path of every file, from the nodes of a folder ("" = the media folder).
pub fn paths(folder: &str, nodes: &[Node]) -> Vec<String> {
    let path = |node: &Node| if folder.is_empty() { node.name.clone() } else { format!("{folder}/{}", node.name) };
    let inside = dirs(nodes).flat_map(|d| paths(&path(d), d.children.as_deref().unwrap_or_default()));
    files(nodes).map(path).chain(inside).collect()
}

pub fn dirs(nodes: &[Node]) -> impl Iterator<Item = &Node> {
    nodes.iter().filter(|n| n.is_visible() && n.is_dir())
}

pub fn files(nodes: &[Node]) -> impl Iterator<Item = &Node> {
    nodes.iter().filter(|n| n.is_visible() && !n.is_dir())
}
