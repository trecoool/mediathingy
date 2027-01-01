//! Deletes the queued files whose delay is over. The only code that deletes files.
use crate::apply::Folder;
use crate::choices::Choices;
use crate::error::Error;
use crate::ignore::compose;
use crate::queue::Entry;

/// Fails unless the list in force is exactly the one of the choices.
pub fn in_force(choices: &Choices, folder: &dyn Folder) -> Result<(), Error> {
    let list = folder.list().map_err(Error::Source)?;
    let lines = list.lines()?;
    if choices.taking_away || choices.resume || compose(lines, &choices.block)? != lines {
        return Err(Error::NotApplied);
    }
    Ok(())
}

/// Refused as a whole unless the list in force is exactly the one of the choices.
///
/// - `shared`: whether the index has a file queued by the app itself. Otherwise it may exist nowhere else: it waits
///   again for the whole delay, as an unmatched one.
/// - `same`: whether another device has an unmatched file by now, which then leaves the queue and is ticked. The
///   second value tells that the list lets it in.
/// - `delete` succeeds when the file is already absent, and refuses a folder.
///
/// An error of any of them is kept with the file, tried again next time.
pub fn sweep(
    choices: &mut Choices,
    folder: &dyn Folder,
    shared: &dyn Fn(&str) -> Result<bool, String>,
    same: &dyn Fn(&str, bool) -> Result<bool, String>,
    delete: &dyn Fn(&str) -> Result<(), String>,
    time: i64,
    delay: i64,
) -> Result<(), Error> {
    if choices.next_due(delay).is_none_or(|due| due > time) {
        return Ok(());
    }
    in_force(choices, folder)?;
    let mut matched = Vec::new();
    choices.queue.retain(|path, entry| {
        if !entry.can_go(&choices.block, path) {
            return false;
        }
        if entry.due(delay) > time {
            return true;
        }
        let goes = match (entry.unmatched, entry.asked) {
            (true, _) => same(path, choices.block.lets_in(path)).map(|same| !same),
            (_, true) => Ok(true),
            _ => shared(path),
        };
        let result = match goes {
            Ok(true) => delete(path),
            Ok(false) if entry.unmatched => {
                matched.push(path.clone());
                return false;
            }
            Ok(false) => {
                *entry = Entry::unmatched(time);
                return true;
            }
            Err(e) => Err(e),
        };
        entry.error = result.clone().err().unwrap_or_default();
        result.is_err()
    });
    choices.matched(matched, time);
    folder.save(choices).map_err(Error::Source)
}
