//! Local session logs. No pixel data, file names or full paths in navigation events.
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    time::{SystemTime, UNIX_EPOCH},
};
struct Log {
    file: fs::File,
    size: usize,
    keys: std::hash::RandomState,
}
static LOG: OnceLock<Mutex<Log>> = OnceLock::new();
pub fn directory() -> Option<PathBuf> {
    directories::ProjectDirs::from("org", "IVA", "IVA View Rust")
        .map(|p| p.data_local_dir().join("logs"))
}
fn now() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}
pub fn start() {
    let Some(dir) = directory() else { return };
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let mut prior: Vec<_> = fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let (time, pid) = name
                .strip_prefix("session-")?
                .strip_suffix(".log")?
                .split_once('-')?;
            pid.parse::<u32>().ok()?;
            Some((time.parse::<u128>().ok()?, e.path()))
        })
        .collect();
    prior.sort_unstable();
    let excess = prior.len().saturating_sub(9);
    for (i, (time, path)) in prior.into_iter().enumerate() {
        if i < excess || now().saturating_sub(time) > 14 * 86400000 {
            let _ = fs::remove_file(path);
        }
    }
    if !enabled() {
        return;
    }
    let path = dir.join(format!("session-{}-{}.log", now(), std::process::id()));
    let Ok(file) = fs::File::create_new(&path) else {
        return;
    };
    if LOG
        .set(Mutex::new(Log {
            file,
            size: 0,
            keys: Default::default(),
        }))
        .is_err()
    {
        return;
    }
    event(format_args!(
        "start version={} os={} pid={}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::process::id()
    ));
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let trace = std::backtrace::Backtrace::force_capture();
        event(format_args!("PANIC {info}\n{trace}"));
        old(info)
    }));
}
pub fn path(action: &str, p: &Path) {
    use std::hash::BuildHasher;
    let Some(log) = LOG.get() else { return };
    let Ok(lock) = log.lock() else { return };
    let id = lock.keys.hash_one(p);
    drop(lock);
    event(format_args!(
        "{action} id={id:016x} depth={}",
        p.components().count()
    ));
}
pub fn event(msg: std::fmt::Arguments<'_>) {
    let Some(log) = LOG.get() else { return };
    let line = format!("{} {:?} {msg}\n", now(), std::thread::current().id());
    let Ok(mut l) = log.lock() else { return };
    if l.size > 2 * 1024 * 1024 {
        if l.file.set_len(0).is_err() {
            return;
        }
        use std::io::Seek;
        if l.file.rewind().is_err() {
            return;
        }
        l.size = 0;
    }
    if l.file.write_all(line.as_bytes()).is_ok() {
        l.size += line.len()
    }
}
pub fn enabled() -> bool {
    directory().is_some_and(|p| !p.join("disabled").exists())
}
pub fn set_enabled(on: bool) -> std::io::Result<()> {
    if let Some(dir) = directory() {
        let marker = dir.join("disabled");
        if on {
            if marker.exists() {
                fs::remove_file(marker)?;
            }
        } else {
            fs::create_dir_all(dir)?;
            fs::write(marker, b"")?;
        }
    }
    Ok(())
}
pub fn reveal() {
    let Some(dir) = directory() else { return };
    let exe = if cfg!(windows) {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(exe).arg(dir).spawn();
}
