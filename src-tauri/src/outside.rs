//! The app among the others of the computer: its window, and what the user's other apps open.
use crate::common::{text, Res};
use gtk::prelude::WidgetExt;
use std::ffi::OsStr;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::time::Duration;
use tauri::{AppHandle, Manager, Url};

/// `xdg-open` tells sooner than this that no app was found. It can last as long as the app it starts.
const VERDICT: Duration = Duration::from_secs(1);

/// Brings the window to the front. `set_focus` does nothing when it is minimised, or was not used last.
pub fn show(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };
    let _ = window.unminimize();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = window.gtk_window().ok().and_then(|window| window.window()) {
            window.focus(gtk::gdk::ffi::GDK_CURRENT_TIME as u32);
        }
    });
}

/// Gives a file or an address to the default app, which goes on after this one is closed.
pub fn open(what: &OsStr) -> Res<()> {
    let mut command = Command::new("xdg-open");
    command.arg(what).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
    let mut child = command.spawn().map_err(|e| format!("xdg-open cannot be started: {e}"))?;
    let (ended, verdict) = channel();
    // Waited for to the end: no finished process is left behind.
    std::thread::spawn(move || ended.send(child.wait()));
    match verdict.recv_timeout(VERDICT) {
        Ok(Ok(status)) if !status.success() => Err("No app on this device can open this.".into()),
        _ => Ok(()),
    }
}

#[tauri::command(async)]
pub fn visit(address: String) -> Res<()> {
    let address = Url::parse(&address).map_err(text)?;
    if !["http", "https"].contains(&address.scheme()) {
        return Err("Only web addresses can be opened.".into());
    }
    open(address.as_str().as_ref())
}
