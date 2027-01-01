//! Makes the ignore list equal to the choices. The only code that writes it.
use crate::choices::Choices;
use crate::error::Error;
use crate::ignore::{compose, leftovers, List};

/// The media folder, as Syncthing gives it, and where the choices are saved.
pub trait Folder {
    fn list(&self) -> Result<List, String>;

    fn write(&self, lines: &[String]) -> Result<(), String>;

    fn is_paused(&self) -> Result<bool, String>;

    /// Pausing returns once the downloads have stopped.
    fn set_paused(&self, paused: bool) -> Result<(), String>;

    fn save(&self, choices: &Choices) -> Result<(), String>;
}

/// Can be repeated after a failure or a crash at any step. `choices` have to be saved before.
pub fn apply(choices: &mut Choices, folder: &dyn Folder) -> Result<(), Error> {
    write(choices, folder, None)
}

/// The same, leaving only our block. `seen` = the other lines, as the user saw them.
pub fn clean(choices: &mut Choices, folder: &dyn Folder, seen: &[String]) -> Result<(), Error> {
    write(choices, folder, Some(seen))
}

fn write(choices: &mut Choices, folder: &dyn Folder, seen: Option<&[String]>) -> Result<(), Error> {
    let read = || folder.list().map_err(Error::Source)?.lines().map(<[String]>::to_vec);
    let list = read()?;
    if seen.is_some_and(|seen| leftovers(&list) != seen) {
        return Err(Error::ListChanged);
    }
    // A download already running keeps the list it started with.
    if choices.taking_away || !choices.block.includes_list(&list) {
        pause(choices, folder).map_err(Error::Source)?;
    }
    let wanted = compose(if seen.is_some() { &[] } else { &list }, &choices.block)?;
    if list != wanted {
        folder.write(&wanted).map_err(Error::Source)?;
    }
    // From here on nothing unwanted can come in.
    if read()? != wanted {
        return Err(Error::NotWritten);
    }
    if choices.resume {
        folder.set_paused(false).map_err(Error::Source)?;
    }
    (choices.taking_away, choices.resume) = (false, false);
    folder.save(choices).map_err(Error::Source)
}

/// Saved first: after a crash the folder is known to be paused by the app, not by the user.
fn pause(choices: &mut Choices, folder: &dyn Folder) -> Result<(), String> {
    if folder.is_paused()? {
        return Ok(());
    }
    choices.resume = true;
    folder.save(choices)?;
    folder.set_paused(true)
}
