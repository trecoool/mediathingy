//! Commands and images given to the page.
mod checks;
mod common;
mod files;
mod folders;
mod library;
#[cfg(target_os = "linux")]
mod linux;
mod matching;
#[cfg(not(target_os = "android"))]
mod outside;
mod parallel;
mod queue;
mod settings;
mod setup;
mod space;
mod states;
mod store;
mod synced;
mod syncthing;
mod thumbs;
mod ticks;
mod worker;

use tauri::{Manager, RunEvent, WebviewWindowBuilder};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    linux::prepare();
    let builder = tauri::Builder::default();
    #[cfg(target_os = "android")]
    let builder = builder.plugin(tauri_plugin_android_fs::init()).manage(files::Media::default());
    // First of all: a second app would write the ignore list too.
    #[cfg(not(target_os = "android"))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| outside::show(app)));
    builder
        .manage(states::Seen::default())
        .manage(syncthing::Client::default())
        .register_asynchronous_uri_scheme_protocol("art", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                responder.respond(thumbs::art(&app, request.uri().path()));
            });
        })
        .setup(|app| {
            settings::open(app.handle());
            library::open(app.handle())?;
            worker::open(app.handle());
            // Last, not by Tauri itself ("create": false): the page calls commands as soon as it exists.
            WebviewWindowBuilder::from_config(app.handle(), &app.config().app.windows[0])?.build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            files::open_video,
            library::item,
            library::libraries,
            library::library,
            library::progress,
            library::refresh,
            #[cfg(not(target_os = "android"))]
            outside::visit,
            queue::delete_files,
            queue::keep,
            queue::queue,
            setup::accept,
            setup::choose,
            setup::clean_list,
            setup::connect,
            setup::folders,
            setup::limits,
            setup::place,
            setup::plan,
            setup::provider,
            setup::resume,
            setup::setup,
            setup::start,
            states::states,
            ticks::tick,
            ticks::untick,
        ])
        .build(tauri::generate_context!())
        .expect("error while starting the application")
        .run(|app, event| {
            // Never in the middle of a change: Syncthing's folder could be left paused.
            if cfg!(not(target_os = "android")) && matches!(event, RunEvent::Exit) {
                std::mem::forget(app.state::<worker::Worker>().turn());
            }
        });
}
