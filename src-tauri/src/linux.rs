//! Set before anything else starts.
use std::path::Path;

const RENDERER: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
/// In bytes.
const LARGE: i32 = 1 << 20;

pub fn prepare() {
    // With NVIDIA's driver, scrolling shows white lines and the header is drawn late.
    if Path::new("/proc/driver/nvidia/version").exists() && std::env::var_os(RENDERER).is_none() {
        std::env::set_var(RENDERER, "1");
    }
    // Images are decoded on many threads, and glibc would keep the memory of each.
    unsafe { libc::mallopt(libc::M_MMAP_THRESHOLD, LARGE) };
}
