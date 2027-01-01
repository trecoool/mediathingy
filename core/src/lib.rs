//! Library model, `.nfo` parsing, artwork choice, local database, user's choices and how they are applied.
//! No Tauri, no network, no platform code.
pub mod apply;
pub mod artwork;
pub mod choices;
pub mod collection;
pub mod dates;
pub mod db;
pub mod error;
pub mod guess;
pub mod ignore;
pub mod marks;
pub mod markup;
pub mod matching;
pub mod names;
pub mod nfo;
pub mod numbering;
pub mod place;
pub mod provider;
pub mod queue;
pub mod rows;
pub mod sweep;
pub mod titles;
pub mod tree;
pub mod update;
pub mod versions;

pub use apply::{apply, clean, Folder};
pub use choices::Choices;
pub use db::Db;
pub use error::Error;
pub use rows::{Detail, Group, Row, Video};
pub use sweep::{in_force, sweep};
pub use update::Source;
