//! Free space on the storage of the media folder.
use crate::common::Res;
use crate::settings::{self, Settings};
use crate::{library, states};
use mediathingy_core::ignore::Ticks;
use mediathingy_core::marks::ticked;
use std::ffi::CString;
use std::mem::MaybeUninit;
use std::path::Path;
use tauri::AppHandle;

const GB: f64 = 1e9;

/// Asked on the folder itself. On Android, else on the closest one above that answers, down to the root of its
/// storage; elsewhere that could be another disk.
pub fn free(settings: &Settings) -> Option<u64> {
    if cfg!(not(target_os = "android")) {
        return available(Path::new(&settings.place));
    }
    let above = ["", "/", "/storage", "/storage/emulated"].map(Path::new);
    Path::new(&settings.place).ancestors().take_while(|folder| !above.contains(folder)).find_map(available)
}

fn available(folder: &Path) -> Option<u64> {
    let path = CString::new(folder.to_str()?).ok()?;
    let mut stat = MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: `path` ends with a zero, `stat` is only read once the call has filled it.
    let stat = unsafe {
        if libc::statvfs(path.as_ptr(), stat.as_mut_ptr()) != 0 {
            return None;
        }
        stat.assume_init()
    };
    Some(stat.f_bavail as u64 * stat.f_frsize as u64)
}

/// Refuses ticks whose missing videos would leave less than the space to keep free.
pub fn check(app: &AppHandle, ticks: &Ticks) -> Res<()> {
    let settings = settings::get(app);
    let Some(free) = free(&settings) else { return Ok(()) };
    let titles = library::titles(app, ticks.iter())?;
    let videos: Vec<_> = ticked(&titles, ticks).collect();
    let here = states::here(app, &videos.iter().map(|v| v.path.as_str()).collect::<Vec<_>>())?;
    let coming = states::downloading(app);
    let done = |path: &String| coming.get(path).map_or(0, |progress| progress.bytes_done);
    let missing: u64 =
        videos.iter().filter(|v| !here.contains(&v.path)).map(|v| v.size.saturating_sub(done(&v.path))).sum();
    let (missing, free) = (missing as f64 / GB, free as f64 / GB);
    if missing == 0.0 || missing + settings.keep_free <= free {
        return Ok(());
    }
    Err(format!(
        "Not enough space: {missing:.1} GB to download, {free:.1} GB free, {} GB to keep free",
        settings.keep_free
    ))
}
