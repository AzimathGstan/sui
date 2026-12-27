//! Which programs have a camera open. The kernel tells when one is opened or closed, so nothing is polled and no camera is ever touched.
use crate::{daemon::{Link, Msg}, util::poll};
use serde_json::json;
use std::{ffi::CString, os::unix::ffi::OsStrExt, path::{Path, PathBuf}, time::Duration};

/// The programs of this user that hold a camera, by name.
fn users(cams: &[PathBuf]) -> Vec<String> {
    let mut l = vec![];
    for p in std::fs::read_dir("/proc").into_iter().flatten().flatten().filter(|p| p.file_name().as_bytes()[0].is_ascii_digit()) {
        let holds = std::fs::read_dir(p.path().join("fd")).into_iter().flatten().flatten().any(|f| std::fs::read_link(f.path()).is_ok_and(|t| cams.contains(&t)));
        if holds { l.push(std::fs::read_to_string(p.path().join("comm")).unwrap_or_default().trim().to_string()); }
    }
    l.sort();
    l.dedup();
    l
}

pub fn run(link: Link) {
    let dir = std::env::var_os("SUI_CAMERAS").map_or("/dev".into(), PathBuf::from);
    let fd = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
    if fd < 0 { return; }
    let watch = |p: &Path, what: u32| if let Ok(p) = CString::new(p.as_os_str().as_bytes()) { unsafe { libc::inotify_add_watch(fd, p.as_ptr(), what); } };
    // A camera that is plugged in appears first, and may be watched once its rights are set.
    watch(&dir, libc::IN_CREATE | libc::IN_ATTRIB);
    let mut last = vec![];
    loop {
        let cams: Vec<PathBuf> = std::fs::read_dir(&dir).into_iter().flatten().flatten().filter(|f| f.file_name().as_bytes().starts_with(b"video")).map(|f| f.path()).collect();
        for c in &cams { watch(c, libc::IN_OPEN | libc::IN_CLOSE | libc::IN_DELETE_SELF); }
        let now = if cams.is_empty() { vec![] } else { users(&cams) };
        if now != last { link.send(Msg::Set("camera", json!(now))); last = now; }
        poll(&[fd], None);
        // Many programs look at every camera for a moment when they start. Only one that stays open counts.
        std::thread::sleep(Duration::from_millis(400));
        let mut b = [0u8; 4096];
        while unsafe { libc::read(fd, b.as_mut_ptr().cast(), b.len()) } > 0 {}
    }
}
