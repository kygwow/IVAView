//! Optional per-user Explorer integration with the existing IVA thumbnail provider.
use std::{io, path::PathBuf};
use winreg::{enums::*, RegKey};
const ID: &str = "{76042778-7292-4256-B837-3D4EB60420B9}";
const SLOT: &str = r"ShellEx\{e357fccd-a995-4576-b01f-234630154e96}";
fn keys() -> [String; 2] {
    [".tif", ".tiff"].map(|s| format!(r"Software\Classes\{s}\{SLOT}"))
}
fn provider() -> String {
    format!(r"Software\Classes\CLSID\{ID}\InprocServer32")
}
fn value(path: &str) -> io::Result<String> {
    let get = || {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(path)?
            .get_value("")
    };
    match get() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        other => other,
    }
}
pub fn enabled() -> bool {
    keys().iter().all(|k| value(k).is_ok_and(|x| x == ID))
}
fn dll() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let path = exe.parent()?.join("IVAThumb.dll");
    path.is_file().then_some(path)
}
#[link(name = "shell32")]
extern "system" {
    fn SHChangeNotify(event: i32, flags: u32, item1: *const (), item2: *const ());
}
pub fn toggle(on: bool) -> io::Result<()> {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let mut changes = vec![];
    for k in keys() {
        let v = value(&k)?;
        if on && !v.is_empty() && v != ID {
            return Err(io::Error::other("Another TIFF provider is installed"));
        }
        if (on && v.is_empty()) || (!on && v == ID) {
            changes.push(k);
        }
    }
    if on {
        let existing = value(&provider())?;
        let lib = dll().ok_or_else(|| io::Error::other("IVAThumb.dll missing"))?;
        // Explicit enable also migrates a provider registered by an older installation.
        if PathBuf::from(&existing) != lib {
            let (key, _) = root.create_subkey(provider())?;
            key.set_value("", &lib.as_os_str())?;
            key.set_value("ThreadingModel", &"Apartment")?;
        }
    }
    for (i, k) in changes.iter().enumerate() {
        let change = |path: &str, enable: bool| -> io::Result<()> {
            if enable {
                root.create_subkey(path)?.0.set_value("", &ID)
            } else {
                root.open_subkey_with_flags(path, KEY_SET_VALUE)?
                    .delete_value("")
            }
        };
        if let Err(e) = change(k, on) {
            for old in &changes[..i] {
                let _ = change(old, !on);
            }
            return Err(e);
        }
    }
    // The class may be shared by the C++ viewer. Only detach the TIFF slots.
    notify();
    Ok(())
}
pub fn notify() {
    unsafe {
        SHChangeNotify(0x08000000, 0, std::ptr::null(), std::ptr::null());
    }
}
