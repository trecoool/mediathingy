//! Syncthing's ignore list: the managed block, its ticks and its filter. Pure functions on lines.
pub mod block;
pub mod filter;
pub mod list;
pub mod ticks;

pub use block::{compose, leftovers, overruled, read, Block};
pub use filter::ArtworkTypes;
pub use list::{line_for, List};
pub(crate) use ticks::check;
pub use ticks::{Kind, Tick, Ticks};
