//! Images given to the page: thumbnails kept in the app cache, and original files.
use crate::common::{text, Res};
use crate::files::root;
use image::codecs::jpeg::JpegEncoder;
use mediathingy_core::rows::referred;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use tauri::{http::Response, AppHandle, Manager};

const WIDTH: u32 = 360;

fn cache_file(app: &AppHandle, reference: &str) -> Res<PathBuf> {
    let mut hash = DefaultHasher::new();
    reference.hash(&mut hash);
    let dir = app.path().app_cache_dir().map_err(text)?.join("thumbs");
    Ok(dir.join(format!("{:016x}.jpg", hash.finish())))
}

fn shrink(data: &[u8]) -> Res<Vec<u8>> {
    let small = image::load_from_memory(data).map_err(text)?.thumbnail(WIDTH, WIDTH * 2).to_rgb8();
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, 80).encode_image(&small).map_err(text)?;
    Ok(out)
}

/// "/thumb/<reference>" is made on first use, "/full/<reference>" is the file itself.
pub fn art(app: &AppHandle, uri_path: &str) -> Response<Vec<u8>> {
    let found = || -> Option<Vec<u8>> {
        let decoded = percent_encoding::percent_decode_str(uri_path).decode_utf8().ok()?;
        let (kind, reference) = decoded.trim_start_matches('/').split_once('/')?;
        let (size, path) = referred(reference)?;
        let original = || root(app).ok()?.read(path).ok();
        match kind {
            "thumb" => {
                let cached = cache_file(app, reference).ok()?;
                std::fs::read(&cached).ok().or_else(|| {
                    let data = original()?;
                    let small = shrink(&data).ok()?;
                    // Another size than announced: the previous version, still to be replaced.
                    if data.len() as u64 == size {
                        keep(&cached, &small);
                    }
                    Some(small)
                })
            }
            "full" => original(),
            _ => None,
        }
    };
    answer(found())
}

/// Written aside then renamed, so that no half image is ever served.
fn keep(file: &Path, data: &[u8]) {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let aside = file.with_extension(format!("{}.part", COUNT.fetch_add(1, Ordering::Relaxed)));
    let done = file.parent().map_or(Ok(()), std::fs::create_dir_all);
    let done = done.and_then(|_| std::fs::write(&aside, data)).and_then(|_| std::fs::rename(&aside, file));
    if done.is_err() {
        let _ = std::fs::remove_file(&aside);
    }
}

fn answer(found: Option<Vec<u8>>) -> Response<Vec<u8>> {
    let (cache, status) = if found.is_some() { ("max-age=3600", 200) } else { ("no-store", 404) };
    let body = found.unwrap_or_default();
    let mime = match body.get(..4) {
        Some(b"\x89PNG") => "image/png",
        Some(b"RIFF") => "image/webp",
        _ => "image/jpeg",
    };
    Response::builder()
        .status(status)
        .header("Content-Type", mime)
        .header("Cache-Control", cache)
        .body(body)
        .unwrap_or_default()
}
