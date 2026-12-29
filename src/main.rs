//! sui: one small program with three roles. `daemon` holds the state, `ui` draws the dot, the rest are clients.
mod actions;
mod apps;
mod audio;
mod bus;
mod camera;
mod cat;
mod chat;
mod client;
mod clip;
mod config;
mod daemon;
mod hypr;
mod icons;
mod keyring;
mod launcher;
mod lock;
mod paint;
mod polkit;
mod props;
mod radio;
mod scene;
mod surface;
mod dot;
mod ui;
mod util;
mod wall;

fn main() {
    // One allocator arena keeps the resident size small; the threads here allocate very little.
    unsafe {
        libc::mallopt(libc::M_ARENA_MAX, 1);
        libc::mallopt(libc::M_TRIM_THRESHOLD, 128 * 1024);
        libc::mallopt(libc::M_MMAP_THRESHOLD, 64 * 1024);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The part of Hyprland that shares the screen starts its picker without a word, only with the list of windows.
    let picker = std::env::var("XDPH_WINDOW_SHARING_LIST").ok().filter(|_| args.iter().all(|a| a == "--allow-token"));
    let result = match args.first().map(String::as_str) {
        _ if picker.is_some() => client::share(&picker.unwrap_or_default(), !args.is_empty()),
        Some("daemon") => daemon::run(!args.iter().any(|a| a == "--no-ui")),
        Some("ui") => ui::run(),
        Some("check-password") => std::process::exit(lock::helper()),
        Some("mcp") => client::mcp(),
        Some(other) => client::run(other, &args[1..]),
        None => client::run("help", &[]),
    };
    if let Err(e) = result {
        eprintln!("sui: {e}");
        std::process::exit(1);
    }
}
