//! Current-user Open With and Default Apps registration. Windows owns UserChoice.
use crate::{
    data, shell,
    ui::{accent, section},
};
use std::{collections::BTreeSet, io, path::Path};
use winreg::{enums::*, transaction::Transaction, RegKey};
type Types = BTreeSet<&'static str>;
// Keep legacy registration IDs stable for existing Windows defaults.
const NAME: &str = "IVA View Rust";
const PROG: &str = "IVA.View.Rust.Image";
const BASE: &str = r"Software\Classes\IVA.View.Rust.Image";
const CAP: &str = r"Software\IVA\IVA View Rust\Capabilities";
const APPS: &str = r"Software\RegisteredApplications";

fn get(root: &RegKey, key: &str, name: &str) -> io::Result<Option<String>> {
    match root.open_subkey(key).and_then(|k| k.get_value(name)) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}
fn selected(root: &RegKey) -> io::Result<Types> {
    let mut result = Types::new();
    for ext in crate::mat::extensions() {
        if get(
            root,
            &format!(r"{CAP}\FileAssociations"),
            &format!(".{ext}"),
        )?
        .as_deref()
            == Some(PROG)
        {
            result.insert(ext);
        }
    }
    Ok(result)
}

fn apply(root: &RegKey, exe: &Path, icon: &str, types: &Types) -> io::Result<()> {
    let command = format!("\"{}\" \"%1\"", exe.display());
    let cmd = format!(r"{BASE}\shell\open\command");
    let tx = Transaction::new()?;
    let change = |key: &str, name: &str, value: Option<&str>| -> io::Result<()> {
        if let Some(s) = value {
            root.create_subkey_transacted_with_flags(key, &tx, KEY_SET_VALUE)?
                .0
                .set_value(name, &s)
        } else {
            root.open_subkey_transacted_with_flags(key, &tx, KEY_SET_VALUE)?
                .delete_value(name)
        }
    };
    let owner = get(root, APPS, NAME)?;
    if owner.as_deref().is_some_and(|s| s != CAP)
        || (owner.is_some()
            && get(root, &cmd, "")?.is_some_and(|s| !s.eq_ignore_ascii_case(&command)))
    {
        return Err(io::Error::other(
            "Another IVA View installation owns this registration. Remove its registration first.",
        ));
    }
    if !types.is_empty() {
        if !exe.is_file() {
            return Err(io::Error::other("Viewer executable missing"));
        }
        change(BASE, "", Some("IVA View image"))?;
        change(&format!(r"{BASE}\DefaultIcon"), "", Some(icon))?;
        change(&cmd, "", Some(&command))?;
        for key in [format!(r"{BASE}\Application"), CAP.to_string()] {
            change(&key, "ApplicationName", Some("IVA View"))?;
            change(&key, "ApplicationIcon", Some(icon))?;
            change(
                &key,
                "ApplicationDescription",
                Some("IVA View · image and scientific stack viewer"),
            )?;
        }
        change(APPS, NAME, Some(CAP))?;
    } else if owner.is_some() {
        change(APPS, NAME, None)?;
    }
    // Keep the open command usable for any existing Windows default.
    for ext in crate::mat::extensions() {
        let suffix = format!(".{ext}");
        let choices = format!(r"Software\Classes\{suffix}\OpenWithProgids");
        let assoc = format!(r"{CAP}\FileAssociations");
        let was = get(root, &assoc, &suffix)?;
        if types.contains(ext) {
            if was.as_deref().is_some_and(|s| s != PROG) {
                return Err(io::Error::other(format!(
                    "Conflicting registration for {suffix}"
                )));
            }
            change(&choices, PROG, Some(""))?;
            change(&assoc, &suffix, Some(PROG))?;
        } else if was.as_deref() == Some(PROG) {
            change(&assoc, &suffix, None)?;
            if get(root, &choices, PROG)?.as_deref() == Some("") {
                change(&choices, PROG, None)?;
            }
        }
    }
    tx.commit()
}
fn register(types: &Types) -> io::Result<()> {
    let exe = std::env::current_exe()?;
    let mut icon = format!("\"{}\",0", exe.display());
    if !types.is_empty() {
        if let Some(dir) = directories::ProjectDirs::from("org", "IVA", "IVA View Rust") {
            let dir = dir.data_local_dir();
            std::fs::create_dir_all(dir)?;
            let path = dir.join("IVAView.ico");
            let img =
                image::load_from_memory(include_bytes!("icon.png")).map_err(io::Error::other)?;
            img.resize_exact(256, 256, image::imageops::FilterType::Lanczos3)
                .save(&path)
                .map_err(io::Error::other)?;
            icon = format!("\"{}\",0", path.display());
        }
    }
    apply(&RegKey::predef(HKEY_CURRENT_USER), &exe, &icon, types)?;
    shell::notify();
    Ok(())
}

pub struct Panel {
    chosen: Types,
    registered: Types,
    status: String,
}
impl Panel {
    pub fn load() -> Self {
        let mut status = String::new();
        let registered = selected(&RegKey::predef(HKEY_CURRENT_USER)).unwrap_or_else(|e| {
            status = e.to_string();
            Types::new()
        });
        Self {
            chosen: registered.clone(),
            registered,
            status,
        }
    }
    fn save(&mut self) {
        match register(&self.chosen) {
            Ok(()) => {
                self.registered = self.chosen.clone();
                self.status = if self.chosen.is_empty() {
                    "Registration removed. Existing defaults are preserved.".into()
                } else {
                    format!(
                        "Registered {} types. Choose defaults in Windows.",
                        self.chosen.len()
                    )
                };
            }
            Err(e) => {
                self.status = e.to_string();
                crate::diagnostics::event(format_args!("association error {e}"));
            }
        }
    }
    pub fn show(&mut self, ui: &mut egui::Ui) {
        section(ui, "WINDOWS  /  OPEN WITH");
        ui.label("Register IVA View for this account. Windows controls which app opens each file by default.");
        ui.add_space(5.);
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(format!(
                    "Register all ({})",
                    crate::mat::extensions().count()
                ))
                .clicked()
            {
                self.chosen = crate::mat::extensions().collect();
                self.save();
            }
            if ui.button("Windows defaults…").clicked() {
                let uri = if self.registered.is_empty() {
                    "ms-settings:defaultapps"
                } else {
                    "ms-settings:defaultapps?registeredAppUser=IVA%20View%20Rust"
                };
                if let Err(e) = std::process::Command::new("explorer.exe").arg(uri).spawn() {
                    self.status = e.to_string();
                }
            }
        });
        if !self.status.is_empty() {
            ui.colored_label(accent(ui), &self.status);
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label(format!(
                "{} selected  ·  {} registered",
                self.chosen.len(),
                self.registered.len()
            ));
            if ui.small_button("All").clicked() {
                self.chosen = crate::mat::extensions().collect()
            }
            if ui.small_button("TIFF").clicked() {
                self.chosen = Types::from(["tif", "tiff"])
            }
            if ui.small_button("None").clicked() {
                self.chosen.clear()
            }
        });
        for (title, exts) in [
            ("Common", data::BASIC),
            ("Arrays", crate::mat::EXTENSIONS),
            ("Extended", data::EXTRA),
            ("Camera RAW", data::RAW),
        ] {
            let n = exts.iter().filter(|e| self.chosen.contains(**e)).count();
            ui.horizontal(|ui| {
                let mut all = n == exts.len();
                let partial = n > 0 && !all;
                if ui
                    .add(egui::Checkbox::new(&mut all, "").indeterminate(partial))
                    .changed()
                {
                    for &ext in exts {
                        self.choose(ext, all);
                    }
                }
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    egui::CollapsingHeader::new(format!("{title}    {n} / {}", exts.len()))
                        .id_salt(title)
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                for &ext in exts {
                                    let mut checked = self.chosen.contains(ext);
                                    if ui.checkbox(&mut checked, format!(".{ext}")).changed() {
                                        self.choose(ext, checked);
                                    }
                                }
                            });
                        });
                });
            });
        }
        ui.add_space(4.);
        ui.horizontal(|ui| {
            let label = if self.chosen.is_empty() {
                "Remove registration"
            } else {
                "Apply selection"
            };
            if ui
                .add_enabled(self.chosen != self.registered, egui::Button::new(label))
                .clicked()
            {
                self.save();
            }
            if ui.button("Reset selection").clicked() {
                self.chosen = self.registered.clone();
            }
        });
        ui.small(
            "OME-TIFF and ImageJ use .tif / .tiff. Keep the viewer and its Codecs folder together.",
        );
    }
    fn choose(&mut self, e: &'static str, on: bool) {
        if on {
            self.chosen.insert(e);
        } else {
            self.chosen.remove(e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_is_scoped_and_atomic() -> io::Result<()> {
        let user = RegKey::predef(HKEY_CURRENT_USER);
        let key = format!(
            r"Software\IVA\ViewerTest-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let (root, _) = user.create_subkey(&key)?;
        struct Cleanup(RegKey, String);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = self.0.delete_subkey_all(&self.1);
            }
        }
        let _cleanup = Cleanup(user, key);
        let exe = std::env::current_exe()?;
        let choices = r"Software\Classes\.png\OpenWithProgids";
        root.create_subkey(choices)?
            .0
            .set_value("IVA.Analysis.Image", &"")?;
        let all: Types = crate::mat::extensions().collect();
        apply(&root, &exe, "icon", &all)?;
        assert_eq!(selected(&root)?, all);
        assert_eq!(get(&root, APPS, NAME)?.as_deref(), Some(CAP));
        assert_eq!(get(&root, choices, PROG)?.as_deref(), Some(""));
        assert_eq!(
            get(&root, &format!(r"{BASE}\shell\open\command"), "")?,
            Some(format!("\"{}\" \"%1\"", exe.display()))
        );
        let tiff = Types::from(["tif", "tiff"]);
        apply(&root, &exe, "icon", &tiff)?;
        assert_eq!(selected(&root)?, tiff);
        assert_eq!(get(&root, choices, PROG)?, None);
        assert_eq!(
            get(&root, choices, "IVA.Analysis.Image")?.as_deref(),
            Some("")
        );
        let types = format!(r"{CAP}\FileAssociations");
        root.create_subkey(&types)?.0.set_value(".raw", &"other")?;
        assert!(apply(&root, &exe, "icon", &all).is_err());
        assert_eq!(selected(&root)?, tiff);
        apply(&root, &exe, "icon", &Types::new())?;
        assert!(selected(&root)?.is_empty());
        assert_eq!(get(&root, APPS, NAME)?, None);
        assert_eq!(get(&root, &types, ".raw")?.as_deref(), Some("other"));
        Ok(())
    }
}
