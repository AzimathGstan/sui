use std::{io, os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd}, path::PathBuf, sync::Arc};

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

pub fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(|| format!("/run/user/{}", unsafe { libc::getuid() }).into())
}
fn home() -> PathBuf { std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| "/".into()) }
fn xdg(var: &str, fallback: &str) -> PathBuf { std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| home().join(fallback)) }
pub fn config_dir() -> PathBuf { xdg("XDG_CONFIG_HOME", ".config").join("sui") }
pub fn state_dir() -> PathBuf { xdg("XDG_STATE_HOME", ".local/state").join("sui") }
pub fn cache_dir() -> PathBuf { xdg("XDG_CACHE_HOME", ".cache").join("sui") }
pub fn data_dirs() -> Vec<PathBuf> {
    let mut v = vec![xdg("XDG_DATA_HOME", ".local/share")];
    let sys = std::env::var("XDG_DATA_DIRS").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    v.extend(sys.split(':').map(PathBuf::from));
    v
}
/// One socket per desktop session, so a nested test session never talks to the real one.
/// This program. After an update the old file is gone, and the new one at the same place is the right one to start.
pub fn exe() -> std::io::Result<PathBuf> { let p = std::env::current_exe()?; Ok(p.to_str().and_then(|s| s.strip_suffix(" (deleted)")).map(PathBuf::from).unwrap_or(p)) }
pub fn socket_path() -> PathBuf {
    if let Some(p) = std::env::var_os("SUI_SOCKET") { return p.into(); }
    let d = std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "wayland-0".into());
    runtime_dir().join(format!("sui-{}.sock", d.rsplit('/').next().unwrap_or("wayland-0")))
}

/// Days since 1970 for a date, and back. Months run from 1, and one that is out of range moves the year.
pub fn days(y: i64, m: i64, d: i64) -> i64 {
    let (y, m) = (y + (m - 1).div_euclid(12), (m - 1).rem_euclid(12) + 1);
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * ((m + 9) % 12) + 2) / 5 + d - 1 - 719468
}
pub fn date(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let (era, doe) = (z.div_euclid(146097), z.rem_euclid(146097));
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1)
}

/// Wakes a poll loop from another thread.
#[derive(Clone)]
pub struct Wake(Arc<(OwnedFd, OwnedFd)>);
impl Wake {
    pub fn new() -> io::Result<Self> {
        let mut f = [0; 2];
        if unsafe { libc::pipe2(f.as_mut_ptr(), libc::O_NONBLOCK | libc::O_CLOEXEC) } < 0 { return Err(io::Error::last_os_error()); }
        Ok(unsafe { Wake(Arc::new((OwnedFd::from_raw_fd(f[0]), OwnedFd::from_raw_fd(f[1])))) })
    }
    pub fn fd(&self) -> RawFd { self.0 .0.as_raw_fd() }
    pub fn wake(&self) { unsafe { libc::write(self.0 .1.as_raw_fd(), b"x".as_ptr().cast(), 1); } }
    pub fn drain(&self) { let mut b = [0u8; 64]; while unsafe { libc::read(self.fd(), b.as_mut_ptr().cast(), 64) } == 64 {} }
}

/// Waits until one of the descriptors can be read. `None` waits forever.
pub fn poll(fds: &[RawFd], timeout: Option<std::time::Duration>) -> Vec<bool> {
    let mut p: Vec<libc::pollfd> = fds.iter().map(|&fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 }).collect();
    // Round up, or a loop would spin during the last part of a millisecond.
    let ms = timeout.map_or(-1, |d| d.as_micros().div_ceil(1000).min(i32::MAX as u128) as i32);
    let n = unsafe { libc::poll(p.as_mut_ptr(), p.len() as libc::nfds_t, ms) };
    p.iter().map(|f| n > 0 && f.revents != 0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates() {
        assert_eq!((days(1970, 1, 1), days(2000, 3, 1), days(2026, 12, 24)), (0, 11017, 20811));
        assert_eq!((days(2026, 13, 15), days(2026, 0, 15)), (days(2027, 1, 15), days(2025, 12, 15)));
        for z in -200_000..200_000 { let (y, m, d) = date(z); assert_eq!(days(y, m, d), z); assert!((1..=12).contains(&m) && (1..=31).contains(&d)); }
    }
}
