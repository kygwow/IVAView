use super::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    #[default]
    Dark,
    Light,
    System,
}
impl Theme {
    pub fn apply(self, ctx: &egui::Context) {
        ctx.set_theme(match self {
            Self::Dark => egui::ThemePreference::Dark,
            Self::Light => egui::ThemePreference::Light,
            Self::System => egui::ThemePreference::System,
        });
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Background {
    #[default]
    Checkerboard = 0,
    Black = 1,
    White = 2,
}
impl Background {
    pub const OPTIONS: [(Self, &'static str); 3] = [
        (Self::Checkerboard, "Checkerboard"),
        (Self::Black, "Black"),
        (Self::White, "White"),
    ];
    pub fn level(self, x: usize, y: usize) -> u32 {
        match self {
            Self::Checkerboard => {
                if ((x / 12) ^ (y / 12)) & 1 == 0 {
                    232
                } else {
                    188
                }
            }
            Self::Black => 0,
            Self::White => 255,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ArrayView {
    pub automatic: bool,
    pub threshold: usize,
    pub default_matrix: bool,
}
impl Default for ArrayView {
    fn default() -> Self {
        Self {
            automatic: true,
            threshold: 8,
            default_matrix: false,
        }
    }
}
impl ArrayView {
    pub fn matrix(self, (rows, cols): (usize, usize)) -> bool {
        if self.automatic {
            rows.min(cols) <= self.threshold.max(1)
        } else {
            self.default_matrix
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub favorites: Option<Vec<(String, PathBuf)>>,
    pub array_view: ArrayView,
    pub theme: Theme,
    pub background: Background,
    pub input: crate::input::Map,
    pub beta_updates: bool,
    pub pin_stack: bool,
    pub remember: bool,
    pub osd: bool,
    pub seconds: u32,
    pub filters: [usize; 2],
    pub cache: usize,
    pub geometry_scale: Option<f64>,
    pub geometry: Option<(i32, i32, u32, u32)>,
    pub display_height: Option<f32>,
    pub array_size: [Option<f32>; 2],
    pub tree_width: f32,
    pub tree_height: f32,
    pub grid_width: f32,
    pub thumb: f32,
    pub fps: f32,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            favorites: None,
            theme: Theme::Dark,
            array_view: Default::default(),
            background: Default::default(),
            input: Default::default(),
            beta_updates: false,
            pin_stack: false,
            remember: true,
            osd: true,
            seconds: 3,
            filters: [0; 2],
            cache: 96,
            geometry_scale: None,
            geometry: None,
            display_height: None,
            array_size: [None; 2],
            tree_width: 220.,
            tree_height: 400.,
            grid_width: 510.,
            thumb: 110.,
            fps: 12.,
        }
    }
}
impl Prefs {
    pub fn folder_width(&self, window: f32) -> f32 {
        self.tree_width.clamp(220., (window - 70.).max(220.))
    }
    pub fn beside_tree(&self, window: f32) -> f32 {
        self.folder_width(window) + 44.
    }
    pub(crate) fn path() -> Option<PathBuf> {
        if std::env::var_os("IVA_SMOKE").is_some() {
            return None;
        }
        directories::ProjectDirs::from("org", "IVA", "IVA View Rust")
            .map(|d| d.config_dir().join("settings.json"))
    }
    pub fn load() -> Self {
        let mut p: Self = Self::path()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        p.array_view.threshold = p.array_view.threshold.clamp(1, u32::MAX as usize);
        p.seconds = p.seconds.clamp(1, 60);
        p.cache = p.cache.clamp(16, 512);
        p.thumb = p.thumb.clamp(72., 180.);
        p.fps = p.fps.clamp(1., 60.);
        p.filters = p.filters.map(|v| v.min(4));
        p
    }
    pub fn save(&self) -> std::io::Result<()> {
        if let Some(p) = Self::path() {
            std::fs::create_dir_all(p.parent().unwrap())?;
            std::fs::write(p, serde_json::to_vec_pretty(self)?)?;
        }
        Ok(())
    }
}
#[derive(Default)]
pub struct Tools {
    pub display_hover: bool,
    pub display_expanded: Option<bool>,
    pub display_bounds: Option<egui::Rect>,
    pub loading: loading::Loading,
    pub editor: Option<edit::Editor>,
    pub exporting: bool,
    pub archive: Option<archive::Selection>,
    pub edit_favorites: bool,
    pub update: crate::updates::State,
    pub point: Option<usize>,
    pub settings_tab: usize,
    #[cfg(windows)]
    pub associations: Option<crate::associations::Panel>,
    pub stack_until: Option<Instant>,
    pub seeking: bool,
    pub modifiers: winit::keyboard::ModifiersState,
    pub control_click: bool,
    pub settings: bool,
    pub help: bool,
    pub menu: bool,
    pub top: bool,
    pub slides: Option<Instant>,
    pub osd: Option<Instant>,
    pub lock_view: bool,
    pub auto: bool,
    pub previous: Option<&'static str>,
    pub reference: Option<(Arc<Frame>, View)>,
    pub hold: bool,
    pub show: bool,
    pub message: String,
    pub until: Option<Instant>,
    pub histogram: Option<(std::sync::Weak<Frame>, [u32; 128])>,
    pub metadata: String,
    pub supported_font: bool,
    pub restore_zoom: Option<f32>,
}
impl App {
    pub fn save(&mut self) {
        if !self.args.is_empty() {
            return;
        }
        self.pref.fps = self.fps;
        if let Some(w) = &self.win {
            if !self.pref.remember {
                self.pref.geometry_scale = None;
                self.pref.geometry = None
            } else if !w.is_maximized()
                && w.fullscreen().is_none()
                && !w.is_minimized().unwrap_or(false)
            {
                if let Ok(pos) = w.outer_position() {
                    let s = w.inner_size();
                    self.pref.geometry_scale = Some(w.scale_factor());
                    self.pref.geometry = Some((pos.x, pos.y, s.width, s.height));
                }
            }
        }
        if let Err(e) = self.pref.save() {
            self.error = e.to_string()
        }
    }
    pub fn flash(&mut self, text: impl Into<String>) {
        self.tools.message = text.into();
        self.tools.until = Some(Instant::now() + Duration::from_secs(2));
    }
    pub fn fullscreen(&self) {
        let w = self.win.as_ref().unwrap();
        w.set_fullscreen(if w.fullscreen().is_some() {
            None
        } else {
            Some(winit::window::Fullscreen::Borderless(None))
        });
    }
    pub fn topmost(&mut self) {
        self.tools.top = !self.tools.top;
        self.win
            .as_ref()
            .unwrap()
            .set_window_level(if self.tools.top {
                winit::window::WindowLevel::AlwaysOnTop
            } else {
                winit::window::WindowLevel::Normal
            });
    }
    pub fn slides(&mut self) {
        self.tools.slides = if self.tools.slides.is_some() {
            None
        } else {
            Some(Instant::now() + Duration::from_secs(self.pref.seconds as u64))
        };
    }
    pub fn analyze(&mut self) {
        if archive::accepts(&self.file) {
            return self.flash("Extract the image before opening in Analysis");
        }
        if self.mat.is_some() {
            self.flash("Array files are currently supported in IVA View only");
            return;
        }
        let Some(mut command) = std::env::current_exe()
            .ok()
            .and_then(|exe| analysis_command(&exe))
        else {
            self.flash("Install IVA Analysis alongside IVA View to use this feature");
            return;
        };
        if let Err(e) = command.arg(&self.file).spawn() {
            self.flash(e.to_string());
        }
    }
    pub fn reveal(&mut self) {
        #[cfg(windows)]
        let result = std::process::Command::new("explorer.exe")
            .arg("/select,")
            .arg(&self.file)
            .spawn();
        #[cfg(target_os = "macos")]
        let result = std::process::Command::new("open")
            .arg("-R")
            .arg(&self.file)
            .spawn();
        #[cfg(not(any(windows, target_os = "macos")))]
        let result = std::process::Command::new("xdg-open")
            .arg(&self.nav.folder)
            .spawn();
        if let Err(e) = result {
            self.flash(e.to_string())
        }
    }
    pub fn recycle(&mut self) {
        if archive::accepts(&self.file) {
            return self.flash("ZIP archives are read-only");
        }
        self.playing = false;
        self.tools.slides = None;
        if self.file.to_string_lossy().starts_with(r"\\") || !self.file.is_file() {
            self.flash("Local files only");
            return;
        }
        if rfd::MessageDialog::new()
            .set_title("IVA View")
            .set_description(format!(
                "Move this entire file to the trash?\n{}",
                self.file.display()
            ))
            .set_buttons(rfd::MessageButtons::YesNo)
            .show()
            != rfd::MessageDialogResult::Yes
        {
            return;
        }
        if let Err(e) = trash::delete(&self.file) {
            self.flash(e.to_string());
            return;
        }
        self.tools.loading.finish();
        self.request = None;
        self.generation += 1;
        self.frame = None;
        self.file.clear();
        if let Some(m) = self.mat.take() {
            self.view.palette = m.old_palette;
        }
        if let Some(i) = self.nav.index.take() {
            self.nav.files.remove(i);
            if !self.nav.files.is_empty() {
                self.open(self.nav.files[i.min(self.nav.files.len() - 1)].clone());
            }
        }
    }
    pub fn tick(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        if self.tools.loading.tick(now) {
            if let Some(w) = &self.win {
                w.request_redraw();
            }
        }
        let mut deadline = None;
        for t in [
            &mut self.tools.until,
            &mut self.tools.osd,
            &mut self.tools.stack_until,
        ] {
            if t.is_some_and(|x| x <= now) {
                *t = None;
                if let Some(w) = &self.win {
                    w.request_redraw();
                }
            }
        }
        if self.tools.slides.is_some_and(|x| x <= now) {
            if self.frame.is_some() || !self.error.is_empty() {
                self.next_file(1);
            }
            self.tools.slides = Some(now + Duration::from_secs(self.pref.seconds as u64));
        }
        if self.playing && self.count > 1 {
            if now >= self.next {
                if self.shown == self.page {
                    if self.page + 1 == self.count && self.sci.timing {
                        let passes = self.frame.as_ref().map_or(0, |f| f.passes);
                        self.sci.pass += 1;
                        if passes > 0 && self.sci.pass >= passes {
                            self.playing = false;
                            self.sci.pass = 0;
                        }
                    }
                    if self.playing {
                        self.goto((self.page + 1) % self.count);
                    }
                }
                self.next = now + self.frame_interval();
            }
            deadline = Some(self.next);
        }
        let next = [
            self.tools.loading.deadline(),
            deadline,
            self.tools.osd,
            self.tools.until,
            self.tools.slides,
            self.tools.stack_until,
        ]
        .into_iter()
        .flatten()
        .min();
        el.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
}

// Only launch a separately installed sibling application on explicit request.
fn analysis_command(viewer: &std::path::Path) -> Option<std::process::Command> {
    let folder = viewer.parent()?;
    let installed = if cfg!(target_os = "macos") {
        folder
            .ancestors()
            .nth(3)?
            .join("IVA Analysis.app/Contents/MacOS/IVA Analysis")
    } else {
        let local = folder.join("IVA Analysis/IVAAnalysis.exe");
        if !local.is_file() && folder.ends_with("IVA/View") {
            folder.parent()?.join("IVA Analysis/IVAAnalysis.exe")
        } else {
            local
        }
    };
    installed
        .is_file()
        .then(|| std::process::Command::new(installed))
}

#[cfg(test)]
#[test]
fn packaged_analysis_launcher() {
    let dir = std::env::temp_dir().join(format!("iva-layout-{}", std::process::id()));
    let (viewer, app) = if cfg!(target_os = "macos") {
        (
            "IVA View.app/Contents/Helpers/iva-view",
            "IVA Analysis.app/Contents/MacOS/IVA Analysis",
        )
    } else {
        ("IVAView.exe", "IVA Analysis/IVAAnalysis.exe")
    };
    let viewer = dir.join(viewer);
    let app = dir.join(app);
    std::fs::create_dir_all(app.parent().unwrap()).unwrap();
    assert!(analysis_command(&viewer).is_none());
    std::fs::write(&app, []).unwrap();
    let cmd = analysis_command(&viewer).unwrap();
    assert_eq!(cmd.get_program(), app.as_os_str());
    assert_eq!(cmd.get_args().count(), 0);
    if cfg!(windows) {
        let suite = dir.join("IVA");
        let sibling = suite.join("IVA Analysis/IVAAnalysis.exe");
        std::fs::create_dir_all(sibling.parent().unwrap()).unwrap();
        std::fs::write(&sibling, []).unwrap();
        assert_eq!(
            analysis_command(&suite.join("View/IVAView.exe"))
                .unwrap()
                .get_program(),
            sibling.as_os_str()
        );
        std::fs::remove_file(sibling).unwrap();
    }
    std::fs::remove_file(app).unwrap();
}
