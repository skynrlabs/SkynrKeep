//! Start-up: runs the window in a child process so a graphics driver crash can be
//! caught and the window reopened with the other renderer.

use crate::app::App;
use crate::vault::{unix_secs, vault_path};
use eframe::egui;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Set by the launcher on the app process: which renderer to use ("glow" or "wgpu").
pub const RENDERER_ENV: &str = "SKYNR_KEEP_RENDERER";
/// Set by the launcher on the app process: a file to create once the window is up.
const READY_ENV: &str = "SKYNR_KEEP_READY";
const LOG_FILE: &str = "skynr-keep.log";
/// How long to wait for the first frame before treating the graphics setup as stuck.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(10);
/// Exit code the app process uses when its renderer failed or stalled before the window appeared.
const RENDERER_FAILED: i32 = 3;

/// Set once the first frame has been drawn.
static FIRST_FRAME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// When the first frame was drawn.
static FIRST_FRAME_AT: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
/// Set once the launcher has been told the window is working.
static REPORTED_READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// How long the window must run before a crash no longer counts as a start-up problem.
const READY_AFTER: Duration = Duration::from_secs(3);

/// Called on every frame. Tells the launcher once the window has been running steadily.
pub fn mark_frame(ctx: &egui::Context) {
    use std::sync::atomic::Ordering::SeqCst;
    FIRST_FRAME.store(true, SeqCst);
    let first = *FIRST_FRAME_AT.get_or_init(Instant::now);
    if REPORTED_READY.load(SeqCst) {
        return;
    }
    if first.elapsed() >= READY_AFTER {
        REPORTED_READY.store(true, SeqCst);
        if let Ok(path) = std::env::var(READY_ENV) {
            let _ = std::fs::write(path, b"ready");
        }
    } else {
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

fn run(renderer: eframe::Renderer) -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).ok();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Skynr Keep")
        .with_inner_size([1040.0, 720.0])
        .with_min_inner_size([820.0, 560.0]);
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        renderer,
        ..Default::default()
    };
    eframe::run_native(
        "Skynr Keep",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(App::new(cc)))
        }),
    )
}

/// Where the log goes: next to the program, or the temp folder if that isn't writable.
fn log_path() -> PathBuf {
    let beside = vault_path().with_file_name(LOG_FILE);
    if std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&beside)
        .is_ok()
    {
        beside
    } else {
        std::env::temp_dir().join(LOG_FILE)
    }
}

/// Add a line to the log.
fn log(msg: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path())
    {
        let _ = writeln!(f, "[{}] {msg}", unix_secs());
    }
}

/// Tell the user the app couldn't start. The app has no console window on Windows, so use a message box.
fn show_fatal(msg: &str) {
    let text = format!(
        "Skynr Keep couldn't start.\n\n{msg}\n\nDetails were saved to:\n{}",
        log_path().display()
    );
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        let wide = |s: &str| {
            s.encode_utf16()
                .chain(std::iter::once(0))
                .collect::<Vec<u16>>()
        };
        let (t, c) = (wide(&text), wide("Skynr Keep"));
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                t.as_ptr(),
                c.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    #[cfg(not(windows))]
    eprintln!("{text}");
}

fn renderer_name(r: &str) -> &'static str {
    if r == "glow" { "OpenGL" } else { "wgpu" }
}

/// The app itself, running in a process started by the launcher.
pub fn run_app(renderer: &str) -> i32 {
    std::panic::set_hook(Box::new(|info| log(&format!("panic: {info}"))));
    log(&format!(
        "app process: starting with the {} renderer",
        renderer_name(renderer)
    ));

    // Some graphics drivers hang instead of failing, and the window stays hidden until
    // the first frame is drawn. If nothing has been drawn in time, let the launcher retry.
    std::thread::spawn(|| {
        std::thread::sleep(STARTUP_TIMEOUT);
        if !FIRST_FRAME.load(std::sync::atomic::Ordering::SeqCst) {
            log("app process: no window after 10 seconds");
            std::process::exit(RENDERER_FAILED);
        }
    });

    let r = if renderer == "glow" {
        eframe::Renderer::Glow
    } else {
        eframe::Renderer::Wgpu
    };
    let error = match std::panic::catch_unwind(|| run(r)) {
        Ok(Ok(())) => return 0,
        Ok(Err(e)) => e.to_string(),
        Err(p) => p
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()))
            .unwrap_or_else(|| "unknown error".into()),
    };
    log(&format!(
        "app process: {} renderer failed: {error}",
        renderer_name(renderer)
    ));
    if REPORTED_READY.load(std::sync::atomic::Ordering::SeqCst) {
        1
    } else {
        RENDERER_FAILED
    }
}

fn describe_exit(status: std::process::ExitStatus) -> String {
    match status.code() {
        Some(c) => format!("exit code {c} (0x{:08X})", c.cast_unsigned()),
        None => "a signal".into(),
    }
}

/// The launcher: runs the app in a separate process, so a crash inside a graphics
/// driver can be caught and the app restarted with the other renderer.
pub fn launch() -> i32 {
    log(&format!(
        "launcher: Skynr Keep {} starting",
        env!("CARGO_PKG_VERSION")
    ));
    let Ok(exe) = std::env::current_exe() else {
        show_fatal("Couldn't find the program's own location.");
        return 1;
    };
    // OpenGL is the most widely compatible choice on Windows; elsewhere wgpu first.
    let order: [&str; 2] = if cfg!(windows) {
        ["glow", "wgpu"]
    } else {
        ["wgpu", "glow"]
    };
    let mut failures = Vec::new();
    for renderer in order {
        let ready = std::env::temp_dir().join(format!(
            "skynr-keep-{}-{renderer}.ready",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&ready);
        let status = std::process::Command::new(&exe)
            .args(std::env::args_os().skip(1))
            .env(RENDERER_ENV, renderer)
            .env(READY_ENV, &ready)
            .status();
        let was_ready = ready.exists();
        let _ = std::fs::remove_file(&ready);
        match status {
            Ok(s) if s.success() => return 0,
            Ok(s) => {
                let what = describe_exit(s);
                log(&format!(
                    "launcher: {} app process ended with {what}",
                    renderer_name(renderer)
                ));
                if was_ready {
                    // The window was up, so this wasn't a start-up problem. Don't reopen it.
                    show_fatal(&format!("The program closed unexpectedly ({what})."));
                    return 1;
                }
                failures.push(format!("{}: {what}", renderer_name(renderer)));
            }
            Err(e) => {
                log(&format!("launcher: couldn't start the app process: {e}"));
                failures.push(format!("{}: couldn't start ({e})", renderer_name(renderer)));
            }
        }
    }
    show_fatal(&format!(
        "The graphics setup failed in both drawing modes.\n\n{}\n\nUpdating your graphics driver usually fixes this.",
        failures.join("\n")
    ));
    1
}
