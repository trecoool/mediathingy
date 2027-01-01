//! Every failure of the crate. The text is fit to show in the page.
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Db(String),
    /// The caller's source failed.
    Source(String),
    /// Syncthing knows files without knowing their folders, and then lists nothing.
    Arriving,
    /// The index of a library is not readable.
    Tree(String),
    /// A library that had titles now lists nothing: the old rows were kept.
    Emptied(String),
    NotFound(String),
    BadPath(String),
    /// Markers alone, repeated or reversed.
    Markers,
    /// A line of the block is not understood.
    BadLine(String),
    /// The list changes the escape character, which the block relies on.
    EscapeChanged,
    /// A file is not among the videos given for its ticked folder.
    UnknownFile(String),
    /// Syncthing cannot apply the ignore list.
    List(String),
    /// The list read back is not the one written.
    NotWritten,
    /// A file that cannot be put in the deletion queue.
    NotToDelete(String),
    /// The list in force is not the one of the choices.
    NotApplied,
    /// The choices are not those the caller looked at.
    Changed,
    /// The ignore list is not the one the user looked at.
    ListChanged,
    /// Syncthing has not seen a file, or the last list, yet.
    NotScanned,
    /// No other device shares the folder.
    NotShared,
    /// Several devices share it, and none is chosen as the one that provides the media.
    NoProvider,
    /// This device is not connected, or gives no index.
    Absent(String),
    /// The index of this device can still be arriving.
    Settling(String),
    /// This place cannot be used as a folder of Syncthing.
    Place,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Db(e) => write!(f, "Local database: {e}"),
            Error::Source(e) => write!(f, "{e}"),
            Error::Arriving => write!(f, "Syncthing's file list is not complete: folders are missing"),
            Error::Tree(e) => write!(f, "Syncthing's file list cannot be read: {e}"),
            Error::Emptied(library) => write!(f, "Syncthing lists nothing in {library}; the known titles were kept"),
            Error::NotFound(id) => write!(f, "Not in the library: {id}"),
            Error::BadPath(path) => write!(f, "This path cannot be used: {path:?}"),
            Error::Markers => write!(f, "The markers in the ignore list are damaged"),
            Error::BadLine(line) => write!(f, "Unknown line in the managed block of the ignore list: {line}"),
            Error::EscapeChanged => write!(f, "The ignore list uses #escape, which is not supported"),
            Error::UnknownFile(path) => write!(f, "Not in the library any more: {path}"),
            Error::List(e) => write!(f, "Syncthing cannot use the ignore list: {e}"),
            Error::NotWritten => write!(f, "Syncthing did not save the ignore list as asked"),
            Error::NotToDelete(path) => write!(f, "This file has to stay here, or is not one to delete: {path}"),
            Error::NotApplied => write!(f, "The last changes are not applied yet: nothing was deleted"),
            Error::Changed => write!(f, "Your picks have just changed"),
            Error::ListChanged => write!(f, "The ignore list has just changed: look at it again"),
            Error::NotScanned => write!(f, "Syncthing has not finished scanning this folder"),
            Error::NotShared => write!(f, "This folder is not shared with any other device"),
            Error::NoProvider => write!(f, "Choose your main device in the settings"),
            Error::Absent(name) => write!(f, "“{name}” has to be connected, and to send its file list"),
            Error::Settling(name) => write!(
                f,
                "Checking that the file list of “{name}” is complete. \
                 Takes about 5 minutes while it is connected"
            ),
            Error::Place => write!(f, "Choose a location in the internal storage or on the SD card"),
        }
    }
}

impl std::error::Error for Error {}

impl Error {
    /// From the text Syncthing gives when it refuses to list a folder: it has no other sign than its wording.
    pub fn refused(text: String) -> Error {
        if text.contains("could not find child '") {
            Error::Arriving
        } else {
            Error::Source(text)
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Db(e.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Db(e.to_string())
    }
}
