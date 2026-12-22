//! Update checks and downloads only run in response to a user action.
use semver::Version;
use std::process::Command;
const RELEASES: &str = "https://github.com/kygwow/IVAView/releases";
const API: &str = "https://api.github.com/repos/kygwow/IVAView/releases?per_page=50";
const SETUP: &str = "IVA-View-Setup-x64.exe";
#[derive(serde::Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Asset>,
}
#[derive(serde::Deserialize)]
struct Asset {
    name: String,
    digest: Option<String>,
    size: u64,
}
#[derive(Default)]
pub enum State {
    #[default]
    Idle,
    Busy(&'static str),
    Done(String),
    #[cfg(windows)]
    Offer(String, String, u64),
    #[cfg(windows)]
    Ready(String, tempfile::TempDir, String),
}

fn curl() -> Option<Command> {
    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new(
            std::path::PathBuf::from(std::env::var_os("SystemRoot")?).join("System32/curl.exe"),
        );
        c.creation_flags(0x08000000);
        c
    };
    #[cfg(not(windows))]
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.args([
        "-q",
        "-fsS",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--connect-timeout",
        "8",
        "-A",
        "IVAView",
    ]);
    Some(cmd)
}

fn choose(body: &[u8], beta: bool, installed: bool) -> State {
    let Ok(list) = serde_json::from_slice::<Vec<Release>>(body) else {
        return State::Done("Invalid GitHub release response.".into());
    };
    let best = list
        .into_iter()
        .filter_map(|r| {
            let tag = r.tag_name.strip_prefix('v').unwrap_or(&r.tag_name);
            if r.draft || tag.len() > 64 {
                return None;
            }
            let v = Version::parse(tag).ok()?;
            if !beta && (r.prerelease || !v.pre.is_empty()) {
                return None;
            }
            Some((v, r))
        })
        .max_by(|a, b| a.0.cmp_precedence(&b.0));
    let Some((version, release)) = best else {
        return State::Done(
            if beta {
                "No published release found."
            } else {
                "No stable release found. Enable beta releases to check previews."
            }
            .into(),
        );
    };
    let current = Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
    if !version.cmp_precedence(&current).is_gt() {
        return State::Done(format!("No newer release · latest {version}"));
    }
    if installed {
        if let Some(a) = release
            .assets
            .iter()
            .find(|a| a.name == SETUP && a.size > 0 && a.size <= 256 * 1024 * 1024)
        {
            if let Some(hash) = a
                .digest
                .as_deref()
                .and_then(|s| s.strip_prefix("sha256:"))
                .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            {
                #[cfg(windows)]
                return State::Offer(release.tag_name, hash.into(), a.size);
                #[cfg(not(windows))]
                let _ = hash;
            }
        }
    }
    State::Done(format!(
        "Version {version} available. Download manually from GitHub Releases."
    ))
}

fn check(beta: bool, installed: bool) -> State {
    if let Some(mut cmd) = curl() {
        if let Ok(r) = cmd
            .args(["--max-time", "20", "--max-filesize", "4194304", API])
            .output()
        {
            if r.status.success() {
                return choose(&r.stdout, beta, installed);
            }
        }
    }
    State::Done("GitHub check failed. Check your network or try again later.".into())
}

#[cfg(windows)]
fn installed_dir() -> Option<std::path::PathBuf> {
    let dir = directories::BaseDirs::new()?
        .data_local_dir()
        .join("Programs/IVA/View");
    let exe = std::env::current_exe().ok()?;
    (exe == dir.join("IVAView.exe") && dir.join("unins000.exe").is_file()).then_some(dir)
}

#[cfg(windows)]
fn verified(path: &std::path::Path, hash: &str) -> Option<std::fs::File> {
    use sha2::{Digest, Sha256};
    use std::os::windows::fs::OpenOptionsExt;
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(path)
        .ok()?;
    let mut digest = Sha256::new();
    std::io::copy(&mut file, &mut digest).ok()?;
    format!("{:x}", digest.finalize())
        .eq_ignore_ascii_case(hash)
        .then_some(file)
}

#[cfg(windows)]
fn cache() -> Option<std::path::PathBuf> {
    Some(
        directories::ProjectDirs::from("org", "IVA", "IVA View Rust")?
            .data_local_dir()
            .join("updates"),
    )
}

// The setup bootstrapper keeps the file open until the relaunched viewer starts.
#[cfg(windows)]
pub fn after_restart() {
    let _ = std::thread::Builder::new()
        .name("update-cleanup".into())
        .spawn(|| {
            let Some(cache) = cache() else { return };
            for _ in 0..15 {
                std::thread::sleep(std::time::Duration::from_secs(1));
                let Ok(items) = std::fs::read_dir(&cache) else {
                    return;
                };
                let mut pending = false;
                for item in items.flatten() {
                    if !item
                        .file_name()
                        .to_string_lossy()
                        .starts_with("IVAView-update-")
                        || !item.file_type().is_ok_and(|t| t.is_dir())
                    {
                        continue;
                    }
                    let file = item.path().join(SETUP);
                    if file.is_file() && std::fs::remove_file(file).is_err() {
                        pending = true;
                    }
                    let _ = std::fs::remove_dir(item.path());
                }
                if !pending {
                    break;
                }
            }
        });
}
#[cfg(windows)]
fn download(tag: String, hash: String, len: u64) -> State {
    let failed =
        || State::Done("Download or SHA-256 verification failed. Nothing was installed.".into());
    let Some(cache) = cache() else {
        return failed();
    };
    if std::fs::create_dir_all(&cache).is_err() {
        return failed();
    }
    let Ok(dir) = tempfile::Builder::new()
        .prefix("IVAView-update-")
        .tempdir_in(cache)
    else {
        return failed();
    };
    let path = dir.path().join(SETUP);
    let Some(mut cmd) = curl() else {
        return failed();
    };
    if cmd
        .args([
            "-L",
            "--max-redirs",
            "4",
            "--max-time",
            "300",
            "--max-filesize",
            &len.to_string(),
            "-o",
        ])
        .arg(&path)
        .arg(format!("{RELEASES}/download/{tag}/{SETUP}"))
        .status()
        .is_ok_and(|s| s.success())
        && path.metadata().is_ok_and(|m| m.len() == len)
        && verified(&path, &hash).is_some()
    {
        State::Ready(tag, dir, hash)
    } else {
        failed()
    }
}

impl State {
    fn start(
        &mut self,
        proxy: &winit::event_loop::EventLoopProxy<crate::Msg>,
        msg: &'static str,
        work: impl FnOnce() -> State + Send + 'static,
    ) {
        let proxy = proxy.clone();
        *self = Self::Busy(msg);
        if std::thread::Builder::new()
            .name("iva-update".into())
            .spawn(move || {
                let _ = proxy.send_event(crate::Msg::Release(work()));
            })
            .is_err()
        {
            *self = Self::Done("Cannot start update task.".into());
        }
    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        proxy: &winit::event_loop::EventLoopProxy<crate::Msg>,
        beta: &mut bool,
        exporting: bool,
    ) {
        #[cfg(windows)]
        let installed = installed_dir().is_some();
        #[cfg(not(windows))]
        let installed = false;
        let busy = matches!(self, Self::Busy(_));
        ui.add_enabled_ui(!busy, |ui| {
            if ui.checkbox(beta, "Include beta releases").changed() {
                *self = Self::Idle;
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button("Check for updates").clicked() {
                    let b = *beta;
                    self.start(proxy, "Checking GitHub…", move || check(b, installed));
                }
                ui.hyperlink_to("GitHub Releases", RELEASES);
            });
        });
        match self {
            Self::Done(s) => {
                ui.label(s.as_str());
            }
            Self::Busy(s) => {
                ui.label(*s);
            }
            #[cfg(windows)]
            Self::Offer(tag, hash, len) => {
                let (t, h, n) = (tag.clone(), hash.clone(), *len);
                if ui
                    .button(format!("Download {tag} · {:.1} MB", n as f64 / 1e6))
                    .clicked()
                {
                    self.start(proxy, "Downloading and verifying…", move || {
                        download(t, h, n)
                    });
                }
            }
            #[cfg(windows)]
            Self::Ready(tag, dir, hash) => {
                ui.label(format!(
                    "{tag} · SHA-256 verified. Close other IVA View windows first."
                ));
                if ui
                    .add_enabled(!exporting, egui::Button::new("Install and restart"))
                    .clicked()
                {
                    let path = dir.path().join(SETUP);
                    let lock = verified(&path, hash);
                    if lock.is_some()
                        && installed
                        && Command::new(&path)
                            .current_dir(dir.path())
                            .args(["/IVAUPDATE=1", "/SILENT", "/NORESTART"])
                            .spawn()
                            .is_ok()
                    {
                        // Inno must be able to read its own payload after the viewer exits.
                        let old = std::mem::take(self);
                        if let Self::Ready(_, folder, _) = old {
                            let _ = folder.keep();
                        }
                        let _ = proxy.send_event(crate::Msg::MaintenanceExit);
                    } else {
                        *self = Self::Done("Could not verify or start Setup.".into());
                    }
                }
            }
            _ => {}
        }
        #[cfg(windows)]
        if let Some(dir) = installed_dir() {
            if ui
                .add_enabled(
                    !busy && !exporting,
                    egui::Button::new("Uninstall IVA View…"),
                )
                .clicked()
            {
                if Command::new(dir.join("unins000.exe")).spawn().is_ok() {
                    let _ = proxy.send_event(crate::Msg::MaintenanceExit);
                } else {
                    *self = Self::Done("Cannot open uninstaller. Use Windows Settings.".into())
                }
            }
        } else {
            ui.small("Portable · extract updates into a separate folder.");
        }
        #[cfg(not(windows))]
        let _ = exporting;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn channels_and_precedence() {
        let response=br#"[{"tag_name":"v99.0.0","draft":true,"prerelease":false},{"tag_name":"v9.0.0-beta.4","draft":false,"prerelease":true},{"tag_name":"v8.0.0","draft":false,"prerelease":false},{"tag_name":"v1.0.0","draft":false,"prerelease":false}]"#;
        assert!(matches!(choose(response,false,false),State::Done(s) if s.contains("8.0.0")));
        assert!(matches!(choose(response,true,false),State::Done(s) if s.contains("9.0.0-beta.4")));
        assert!(matches!(choose(b"[]",false,false),State::Done(s) if s.contains("No stable")));
    }
    #[cfg(windows)]
    #[test]
    fn install_only_verified_newer_setup() {
        use sha2::{Digest, Sha256};
        let hash = format!("{:x}", Sha256::digest(b"payload"));
        let response = |tag: &str, h: &str| {
            serde_json::to_vec(&serde_json::json!([{"tag_name":tag,"draft":false,"prerelease":false,"assets":[{"name":SETUP,"size":7,"digest":format!("sha256:{h}")}]}])).unwrap()
        };
        assert!(matches!(
            choose(&response("v9.0.0", &hash), false, true),
            State::Offer(..)
        ));
        for (tag, h, installed) in [
            ("v0.0.1", &hash, true),
            ("v9.0.0", &hash, false),
            ("v9.0.0", &String::new(), true),
            ("../evil", &hash, true),
        ] {
            assert!(matches!(
                choose(&response(tag, h), true, installed),
                State::Done(_)
            ));
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(SETUP);
        std::fs::write(&path, b"payload").unwrap();
        assert!(verified(&path, &hash).is_some());
        std::fs::write(&path, b"tampered").unwrap();
        assert!(verified(&path, &hash).is_none());
    }
    #[test]
    #[ignore = "Explicit GitHub network request"]
    fn live_lookup() {
        assert!(
            matches!(check(true,false),State::Done(s) if s.contains("release") || s.contains("available"))
        );
    }
}
