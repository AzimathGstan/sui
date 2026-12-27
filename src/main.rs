//! sui: one small program with three roles. `daemon` holds the state, `ui` draws the dot, the rest are clients.
mod actions;
mod apps;
mod audio;
mod bus;
mod camera;
mod cat;
mod client;
mod clip;
mod config;
mod daemon;
mod hypr;
mod icons;
mod launcher;
mod paint;
mod polkit;
mod props;
mod radio;
mod surface;
mod dot;
mod ui;
mod util;

fn main() {
    // One allocator arena keeps the resident size small; the threads here allocate very little.
    unsafe {
        libc::mallopt(libc::M_ARENA_MAX, 1);
        libc::mallopt(libc::M_TRIM_THRESHOLD, 128 * 1024);
        libc::mallopt(libc::M_MMAP_THRESHOLD, 64 * 1024);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("daemon") => daemon::run(!args.iter().any(|a| a == "--no-ui")),
        Some("ui") => ui::run(),
        Some("mcp") => client::mcp(),
        Some(other) => client::run(other, &args[1..]),
        None => client::run("help", &[]),
    };
    if let Err(e) = result {
        eprintln!("sui: {e}");
        std::process::exit(1);
    }
}
