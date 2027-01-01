//! wgpu 22 treats a failed queue submission as fatal, including eframe's final present.
//! Restart once in a clean process because the native window loop cannot be unwound safely.

use sentez_player::diagnostics;
use sentez_types::text;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};

const SAFE: &str = "SENTEZ_STUDIO_SAFE_VIEWPORT";
static SOURCE: Mutex<Option<PathBuf>> = Mutex::new(None);
static LOST: AtomicBool = AtomicBool::new(false);
static RETRIED: AtomicBool = AtomicBool::new(false);

pub fn safe() -> bool {
    std::env::var_os(SAFE).is_some()
}

pub fn track(path: Option<&Path>) {
    if let Ok(mut current) = SOURCE.try_lock() {
        if current.as_deref() != path {
            *current = path.map(Path::to_owned);
        }
    }
}

fn device_error(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains(text::get("studio_gpu.parent_lost"))
        || (lower.contains("queue::submit") && lower.contains(text::get("studio_gpu.lost")))
}

fn restart(message: &str) -> bool {
    if RETRIED.swap(true, Ordering::AcqRel) {
        return false;
    }
    diagnostics::record(message);
    let Ok(executable) = std::env::current_exe() else {
        return false;
    };
    let mut command = std::process::Command::new(executable);
    command.env(SAFE, "1");
    if let Ok(current) = SOURCE.try_lock() {
        if let Some(path) = current.as_ref().filter(|p| p.exists()) {
            command.arg(path);
        }
    }
    match command.spawn() {
        Ok(_) => true,
        Err(error) => {
            diagnostics::record(&error.to_string());
            false
        }
    }
}

pub fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = info.to_string();
        if device_error(&message) && restart(&message) {
            std::process::exit(1);
        }
        previous(info);
    }));
}

pub fn watch(device: &wgpu::Device, ctx: egui::Context) {
    device.set_device_lost_callback(move |reason, message| {
        if matches!(reason, wgpu::DeviceLostReason::Unknown) {
            diagnostics::record(&message);
            LOST.store(true, Ordering::Release);
            ctx.request_repaint();
        }
    });
}

pub fn before_frame() {
    if LOST.swap(false, Ordering::AcqRel) && restart(text::get("studio_gpu.lost")) {
        std::process::exit(1);
    }
}

#[test]
fn only_device_loss_enters_recovery() {
    assert!(device_error(
        "Error in Queue::submit\nCaused by: Parent device is lost"
    ));
    assert!(device_error("Queue::submit: Device Lost"));
    assert!(!device_error("Queue::submit: incompatible texture format"));
    assert!(!device_error("device lost property"));
}
