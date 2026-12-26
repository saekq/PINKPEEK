#![windows_subsystem = "windows"]
mod app;
mod config;
mod display;
mod game;
mod monitors;
mod shell;
use anyhow::Result;
use std::{fs, io::Write, path::PathBuf, time::SystemTime};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn text(buf: &[u16]) -> String {
    String::from_utf16_lossy(&buf[..buf.iter().position(|&n| n == 0).unwrap_or(buf.len())])
}
fn data() -> PathBuf {
    std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join("data")
}
fn log(msg: &str) {
    let file = data().join("session.log");
    if fs::metadata(&file).is_ok_and(|m| m.len() > 512 * 1024) {
        let _ = fs::rename(&file, data().join("previous.log"));
    }
    if let Ok(mut f) = fs::OpenOptions::new().append(true).create(true).open(file) {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default();
        let _ = writeln!(f, "{} {msg}", now.as_millis());
    }
}
fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "--monitor") {
        std::process::exit(monitors::helper(&args[1..]).unwrap_or(3));
    }
    unsafe {
        windows_sys::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
            windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        );
    }
    fs::create_dir_all(data())?;
    if args.iter().any(|a| a == "--diagnose") {
        fs::write(
            data().join("diagnostics.json"),
            serde_json::to_vec_pretty(&app::diagnostics()?)?,
        )?;
        return Ok(());
    }
    shell::run(args.iter().any(|a| a == "--smoke"))
}
fn main() {
    if let Err(e) = run() {
        log(&format!("{e:#}"));
        if !std::env::args().any(|a| a == "--smoke" || a == "--diagnose") {
            let message = if e.to_string().contains("WebView2") {
                "webviewError"
            } else {
                "launchError"
            };
            shell::alert(config::translated(
                message,
                &config::Config::load().language,
            ))
        }
        std::process::exit(1)
    }
}
