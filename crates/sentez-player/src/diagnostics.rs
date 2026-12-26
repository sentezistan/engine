//! Error and panic logging shared by the Studio and the player. Release builds on Windows have no
//! console, so failures go to a log file and fatal ones are shown in a window.

use std::{
    backtrace::Backtrace,
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, SystemTime},
};

use sentez_types::text;

/// Directory holding `sentez.log` and the panic reports.
pub fn log_dir() -> PathBuf {
    let home = env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir);
    let base = if cfg!(windows) {
        env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or(home)
    } else if cfg!(target_os = "macos") {
        home.join(text::get("studio_crash.library_logs"))
    } else {
        env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(text::get("studio_crash.local_state")))
    };
    base.join(text::get("studio_crash.sentez_logs"))
}
fn since_epoch() -> Duration {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
}

fn append(dir: &Path, message: &str) -> std::io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = dir.join(text::get("diagnostics.log_file"));
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?;
    writeln!(file, "[{}] {message}", since_epoch().as_secs())?;
    Ok(path)
}

/// Prints the error and appends it to the log file; returns the file when it could be written.
pub fn record(message: &str) -> Option<PathBuf> {
    eprintln!("{message}");
    append(&log_dir(), message).ok()
}

fn show(title: &str, description: String) {
    rfd::MessageDialog::new()
        .set_title(title)
        .set_description(description)
        .set_level(rfd::MessageLevel::Error)
        .show();
}

/// Logs a failure that stops the application and shows it in a window.
pub fn fatal(title: &str, message: &str) {
    let description = match record(message) {
        Some(path) => text::fill("diagnostics.error_with_log", &[&message, &path.display()]),
        None => message.to_owned(),
    };
    show(title, description);
}

/// Reconnects a windowed executable to the terminal it was started from, so that `bench` and
/// error output stay visible there. Redirected output is left as it is.
pub fn attach_parent_console() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn AttachConsole(process_id: u32) -> i32;
        }
        const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
        // SAFETY: takes no pointers; it fails harmlessly when there is no parent console.
        unsafe {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

/// Writes a report with a backtrace for every panic and tells the user where it is.
pub fn install(title: String) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        static REPORTING: AtomicBool = AtomicBool::new(false);
        previous(info);
        if REPORTING.swap(true, Ordering::SeqCst) {
            return;
        }
        let dir = log_dir();
        let path = dir.join(format!("panic-{}.log", since_epoch().as_nanos()));
        let report = format!("{info}\n{}", Backtrace::force_capture());
        let message = match fs::create_dir_all(&dir).and_then(|()| fs::write(&path, report)) {
            Ok(()) => text::fill(
                "studio_crash.unexpected_error_crash_report",
                &[&path.display()],
            ),
            Err(e) => text::fill("studio_crash.unexpected_error_cannot_write", &[&e]),
        };
        show(&title, message);
        REPORTING.store(false, Ordering::SeqCst);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_are_appended_to_one_log_file() {
        let dir = env::temp_dir().join(format!("sentez-log-{}", since_epoch().as_nanos()));
        let path = append(&dir, "first").unwrap();
        assert_eq!(append(&dir, "second").unwrap(), path);
        let log = fs::read_to_string(&path).unwrap();
        assert!(log.contains("] first\n") && log.contains("] second\n"));
        fs::remove_dir_all(dir).unwrap();
    }
}
