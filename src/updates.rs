//! User-initiated release lookup. No credentials, image paths or installation.
use std::process::Command;

pub const RELEASES: &str = "https://github.com/kygwow/IVAView/releases";
const API: &str = "https://api.github.com/repos/kygwow/IVAView/releases/latest";

#[derive(Default)]
pub enum State {
    #[default]
    Idle,
    Checking,
    Done(String),
}

impl State {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        proxy: &winit::event_loop::EventLoopProxy<crate::Msg>,
    ) {
        ui.horizontal_wrapped(|ui| {
            let busy = matches!(self, Self::Checking);
            if ui
                .add_enabled(
                    !busy,
                    egui::Button::new(if busy {
                        "Checking…"
                    } else {
                        "Check for updates"
                    }),
                )
                .on_hover_text("Check GitHub for the latest public release. Nothing is installed.")
                .clicked()
            {
                let proxy = proxy.clone();
                *self = Self::Checking;
                if std::thread::Builder::new()
                    .name("release-check".into())
                    .spawn(move || {
                        let _ = proxy.send_event(crate::Msg::Release(check()));
                    })
                    .is_err()
                {
                    *self = Self::Done("Could not start the update check.".into());
                }
            }
            ui.hyperlink_to("GitHub Releases", RELEASES);
        });
        if let Self::Done(message) = self {
            ui.small(message.as_str());
        }
    }
}

fn check() -> String {
    #[cfg(windows)]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let Some(root) = std::env::var_os("SystemRoot") else {
            return "System curl unavailable. See GitHub Releases.".into();
        };
        let mut cmd = Command::new(std::path::PathBuf::from(root).join("System32/curl.exe"));
        cmd.creation_flags(0x08000000);
        cmd
    };
    #[cfg(not(windows))]
    let mut cmd = Command::new("/usr/bin/curl");

    // -q must come first: do not read user curl configuration or follow redirects.
    let result = cmd
        .args([
            "-q",
            "-s",
            "--proto",
            "=https",
            "--connect-timeout",
            "4",
            "--max-time",
            "10",
            "--max-filesize",
            "1048576",
            "-A",
            "IVAView",
            "-H",
            "Accept: application/vnd.github+json",
            "-w",
            "\n%{http_code}",
            API,
        ])
        .output();
    match result {
        Ok(r) if r.status.success() => describe(&r.stdout),
        _ => "Check failed. Try again or open GitHub Releases.".into(),
    }
}

fn describe(output: &[u8]) -> String {
    let invalid = "Could not verify the release version. See GitHub Releases.";
    let mut parts = output.rsplitn(2, |&b| b == b'\n');
    let (Some(status), Some(body)) = (parts.next(), parts.next()) else {
        return invalid.into();
    };
    match status {
        b"404" => return "No public release found. The repository may be private.".into(),
        b"403" | b"429" => return "GitHub limited access. Try again later.".into(),
        b"200" => {}
        _ => return "GitHub unavailable. Try again later.".into(),
    }
    #[derive(serde::Deserialize)]
    struct Release {
        tag_name: String,
        draft: bool,
        prerelease: bool,
    }
    let Ok(release) = serde_json::from_slice::<Release>(body) else {
        return invalid.into();
    };
    if release.draft || release.prerelease || release.tag_name.len() > 64 {
        return invalid.into();
    }
    let tag = release
        .tag_name
        .strip_prefix('v')
        .unwrap_or(&release.tag_name);
    let Ok(latest) = semver::Version::parse(tag) else {
        return invalid.into();
    };
    if !latest.pre.is_empty() {
        return invalid.into();
    }
    let current = semver::Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
    match latest.cmp_precedence(&current) {
        std::cmp::Ordering::Greater => {
            format!("Version {latest} available. Open GitHub Releases to download.")
        }
        std::cmp::Ordering::Less => format!("Your build is newer than release {latest}."),
        _ => format!("Up to date · {latest}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(tag: &str) -> String {
        let r = serde_json::json!({"tag_name":tag,"draft":false,"prerelease":false});
        describe(format!("{r}\n200").as_bytes())
    }

    #[test]
    fn compares_release_versions() {
        assert!(response("v99.10.0").contains("available"));
        assert!(response("0.0.1").contains("newer"));
        let current = semver::Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
        let stable = format!(
            "{}.{}.{}+local",
            current.major, current.minor, current.patch
        );
        let expected = if current.pre.is_empty() {
            "Up to date"
        } else {
            "available"
        };
        assert!(response(&stable).contains(expected));
    }

    #[test]
    fn cannot_report_unavailable_releases_as_current() {
        assert!(describe(b"{}\n404").contains("No public"));
        assert!(describe(b"{}\n429").contains("limited"));
        assert!(describe(b"bad\n200").contains("verify"));
        assert!(response("v99.0.0-rc.1").contains("verify"));
        assert!(response("bad").contains("verify"));
        assert!(
            describe(b"{\"tag_name\":\"99.0.0\",\"draft\":true,\"prerelease\":false}\n200")
                .contains("verify")
        );
    }

    #[test]
    #[ignore = "Explicit network check against the public GitHub endpoint"]
    fn live_lookup() {
        let status = check();
        println!("{status}");
        assert!(
            status.starts_with("No public")
                || status.contains("available.") && status.starts_with("Version")
                || status.starts_with("Up to date")
                || status.starts_with("Your build")
        );
    }
}
