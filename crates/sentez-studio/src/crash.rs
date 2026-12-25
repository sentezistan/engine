use std::{
    backtrace::Backtrace,
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    time::SystemTime,
};

fn log_dir() -> PathBuf {
    let home = env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir);
    let base = if cfg!(windows) {
        env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or(home)
    } else if cfg!(target_os = "macos") {
        home.join(sentez_types::text::get("studio_crash.library_logs"))
    } else {
        env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(sentez_types::text::get("studio_crash.local_state")))
    };
    base.join(sentez_types::text::get("studio_crash.sentez_logs"))
}
pub fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        static REPORTING: AtomicBool = AtomicBool::new(false);
        previous(info);
        if REPORTING.swap(true, Ordering::SeqCst) {
            return;
        }
        let stamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = log_dir();
        let path = dir.join(format!("panic-{stamp}.log"));
        let report = format!("{info}\n{}", Backtrace::force_capture());
        let text = match fs::create_dir_all(dir).and_then(|()| fs::write(&path, report)) {
            Ok(()) => sentez_types::text::fill(
                "studio_crash.unexpected_error_crash_report",
                &[&path.display()],
            ),
            Err(e) => sentez_types::text::fill("studio_crash.unexpected_error_cannot_write", &[&e]),
        };
        rfd::MessageDialog::new()
            .set_title(crate::config::editor_defaults().window_title.as_str())
            .set_description(text)
            .set_level(rfd::MessageLevel::Error)
            .show();
        REPORTING.store(false, Ordering::SeqCst);
    }));
}
