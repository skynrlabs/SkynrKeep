#![cfg_attr(windows, windows_subsystem = "windows")] // no console window on Windows

mod app;
mod crypto;
mod launcher;
mod starter;
mod theme;
mod vault;

use launcher::{RENDERER_ENV, launch, run_app};

fn main() {
    let code = match std::env::var(RENDERER_ENV) {
        Ok(renderer) => run_app(&renderer),
        Err(_) => launch(),
    };
    std::process::exit(code);
}
