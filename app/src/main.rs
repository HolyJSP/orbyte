//! Orbyte: streaming and recording studio.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
mod accounts;
#[cfg(windows)]
mod app;
#[cfg(windows)]
mod audio;
#[cfg(windows)]
mod bell;
#[cfg(windows)]
mod camera;
#[cfg(windows)]
mod capture;
#[cfg(windows)]
mod crash;
#[cfg(windows)]
mod desk;
#[cfg(windows)]
mod encoder;
#[cfg(windows)]
mod frame;
#[cfg(windows)]
mod gpu;
#[cfg(windows)]
mod player;
#[cfg(windows)]
mod selftest;
#[cfg(windows)]
mod studio;
#[cfg(windows)]
mod tracks;
#[cfg(windows)]
mod web;

#[cfg(windows)]
fn main() {
    let has = |x: &str| std::env::args().any(|a| a == x);
    if has("--camera-add") || has("--camera-remove") {
        std::process::exit(camera::install(has("--camera-add")));
    } else if has("--selftest") {
        selftest::run();
    } else {
        app::run();
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Orbyte runs on Windows only for now.");
}
