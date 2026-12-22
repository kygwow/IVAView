#![cfg_attr(windows, windows_subsystem = "windows")]
mod actions;
mod archive;
mod bench;
mod browser;
mod diagnostics;
mod edit;
mod explorer;
mod science;
use iva_core as data;
#[cfg(windows)]
mod associations;
mod gpu;
mod input;
mod loading;
mod mat;
mod matrix;
mod panel_controls;
mod panels;
mod plot;
mod prefs;
#[cfg(windows)]
mod shell;
#[cfg(test)]
mod tests;
mod ui;
mod updates;
mod view;
mod window_size;
mod workspace;
use data::{Frame, Stack};
use egui::{vec2, Vec2};
use gpu::Gpu;
use std::{
    path::PathBuf,
    sync::{mpsc, Arc},
    time::{Duration, Instant},
};
use view::View;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    window::{Window, WindowId},
};

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.
}
enum Msg {
    Export(Result<PathBuf, String>),
    Archive(u64, archive::Selection),
    Release(updates::State),
    #[cfg(windows)]
    MaintenanceExit,
    #[cfg(target_os = "macos")]
    ResetPreferences,
    Browser(browser::Update),
    Mat(u64, Arc<mat::Document>, f64),
    Instance(wgpu::Instance),
    Gpu(Box<Result<Gpu, String>>),
    Frame(u64, usize, u64, Arc<Frame>, f64),
    Count(u64, usize, Option<data::science::Layout>, [Option<f32>; 3]),
    Error(u64, Option<u64>, String),
    Wake,
}
struct App {
    // Limit concurrent full image decodes during fast folder navigation.
    serial: Arc<std::sync::Mutex<()>>,
    latest: Arc<std::sync::atomic::AtomicU64>,
    nav: browser::Browser,
    pref: prefs::Prefs,
    tools: prefs::Tools,
    retrying: bool,
    proxy: EventLoopProxy<Msg>,
    win: Option<Arc<Window>>,
    gui: Option<egui_winit::State>,
    gpu: Option<Gpu>,
    file: PathBuf,
    generation: u64,
    wheel_rest: f32,
    mat: Option<workspace::Workspace>,
    sci: science::Science,
    request: Option<mpsc::Sender<science::Request>>,
    page: usize,
    shown: usize,
    count: usize,
    frame: Option<Arc<Frame>>,
    view: View,
    inspector: bool,
    playing: bool,
    next: Instant,
    fps: f32,
    error: String,
    initial: Option<std::thread::JoinHandle<data::Result<Stack>>>,
    args: Vec<std::ffi::OsString>,
    start: Instant,

    gpu_pending: bool,
    perf: bench::Perf,
}
impl App {
    fn title(&self) -> String {
        let name = self.file.file_name().unwrap_or_default().to_string_lossy();
        if let Some(f) = &self.frame {
            format!(
                "{}    ·    {} × {}    {}    ·    {} / {}    —    IVA View",
                name,
                f.w,
                f.h,
                self.mat
                    .as_ref()
                    .and_then(|m| m
                        .selected
                        .as_ref()
                        .map(|s| m.doc.nodes[s.id].class.as_str()))
                    .unwrap_or_else(|| f.label()),
                self.shown + 1,
                self.count
            )
        } else {
            "IVA View".into()
        }
    }
    fn open(&mut self, path: PathBuf) {
        self.open_member(path, None)
    }
    fn open_member(&mut self, path: PathBuf, member: Option<archive::Selection>) {
        self.tools.editor = None;
        self.tools.menu = false;
        self.tools.archive = member.clone();
        let path = std::path::absolute(&path).unwrap_or(path);
        if path.is_dir() {
            self.folder(path);
            return;
        }
        if self.initial.is_none() {
            self.nav.sync(&path, self.proxy.clone());
        }
        self.view.rgb = [1.; 3];
        self.tools.display_expanded = None;
        self.tools.metadata.clear();
        self.tools.point = None;
        self.tools.show = false;
        self.tools.hold = false;
        if self.tools.lock_view {
            if let (Some(f), Some(w)) = (&self.frame, &self.win) {
                let size = w.inner_size();
                self.tools.restore_zoom = Some(
                    self.view
                        .scale(f, vec2(size.width as f32, size.height as f32)),
                );
            }
        } else {
            self.view.fit();
            self.view.turns = 0;
            self.view.flip = [false; 2];
        }
        self.error.clear();
        self.frame = None;
        if let Some(old) = self.mat.take() {
            self.view.palette = old.old_palette;
        }
        self.sci = Default::default();
        self.view.aspect = 1.;
        self.tools.loading.begin(Instant::now());
        diagnostics::path("open image", &path);
        self.file = path.clone();
        self.page = 0;
        self.shown = 0;
        self.count = 1;
        self.tools.stack_until = None;
        self.tools.seeking = false;
        self.generation += 1;
        self.playing = false;
        let id = self.generation;
        let proxy = self.proxy.clone();
        let (tx, rx) = mpsc::channel();
        self.request = Some(tx);
        let init = self.initial.take();
        let budget = self.pref.cache;
        let serial = self.serial.clone();
        let newest = self.sci.latest.clone();
        let latest = self.latest.clone();
        latest.store(id, std::sync::atomic::Ordering::Relaxed);
        std::thread::spawn(move || {
            let work = || -> data::Result<()> {
                let guard = serial.lock().map_err(|_| "Decoder stopped")?;
                if latest.load(std::sync::atomic::Ordering::Relaxed) != id {
                    return Ok(());
                }
                if mat::accepts(&path) {
                    let t = Instant::now();
                    let doc = Arc::new(mat::Document::open(&path)?);
                    let decode = ms(t);
                    drop(guard);
                    let _ = proxy.send_event(Msg::Mat(id, doc.clone(), decode));
                    while let Ok(job) = rx.recv() {
                        let (page, ticket, _, sel, _) = rx.try_iter().last().unwrap_or(job);
                        if let Some(s) = sel {
                            let t = Instant::now();
                            let msg = match doc.frame(&s, page) {
                                Ok(f) => Msg::Frame(id, page, ticket, f, ms(t)),
                                Err(e) => Msg::Error(id, Some(ticket), e.to_string()),
                            };
                            if proxy.send_event(msg).is_err() {
                                break;
                            }
                        }
                    }
                    return Ok(());
                }
                let temp = if archive::accepts(&path) {
                    Some(archive::extract(&path, member, |s| {
                        let _ = proxy.send_event(Msg::Archive(id, s));
                    })?)
                } else {
                    None
                };
                let mut st = if let Some(h) = init {
                    h.join().map_err(|_| "Decoder stopped")??
                } else {
                    Stack::open(temp.as_ref().map_or(path.as_path(), |t| t.path()))?
                };
                drop(guard);
                if latest.load(std::sync::atomic::Ordering::Relaxed) != id {
                    return Ok(());
                }
                st.budget = budget;
                let _ = proxy.send_event(Msg::Frame(id, 0, 0, st.get(0)?, 0.));
                st.index()?;
                let _ = proxy.send_event(Msg::Count(id, st.count, st.layout.clone(), st.spacing));
                while let Ok(i) = rx.recv() {
                    let (page, ticket, mix, _, plane) = rx.try_iter().last().unwrap_or(i);
                    let result = st.section(plane, page, mix.as_deref(), || {
                        latest.load(std::sync::atomic::Ordering::Relaxed) != id
                            || newest.load(std::sync::atomic::Ordering::Relaxed) != ticket
                    });
                    match result {
                        Ok(f) => {
                            let _ = proxy.send_event(Msg::Frame(id, page, ticket, f, 0.));
                        }
                        Err(e) => {
                            let _ = proxy.send_event(Msg::Error(id, Some(ticket), e.to_string()));
                        }
                    }
                }
                Ok(())
            };
            if let Err(e) = work() {
                let _ = proxy.send_event(Msg::Error(id, None, e.to_string()));
            }
        });
    }
    fn goto(&mut self, i: usize) {
        if i < self.count && i != self.page {
            self.page = i;
            self.error.clear();
            self.send_plane();
        }
    }
    // On macOS softbuffer adds a top-left CALayer that survives Surface::drop.
    // Keep Metal the only presenter, including during startup and resize.
    #[cfg(not(target_os = "macos"))]
    fn cpu(&self) -> data::Result<()> {
        let w = self.win.as_ref().unwrap();
        let size = w.inner_size();
        let ctx = softbuffer::Context::new(w.clone()).map_err(|e| e.to_string())?;
        let mut surface = softbuffer::Surface::new(&ctx, w.clone()).map_err(|e| e.to_string())?;
        surface
            .resize(
                size.width.max(1).try_into()?,
                size.height.max(1).try_into()?,
            )
            .map_err(|e| e.to_string())?;
        let mut b = surface.buffer_mut().map_err(|e| e.to_string())?;
        if let Some(f) = &self.frame {
            view::preview(
                &mut b,
                size.width as usize,
                size.height as usize,
                f,
                &self.view,
                self.pref.background,
            );
        } else {
            b.fill(0x0c0f15)
        }
        self.tools
            .loading
            .cpu(&mut b, size.width as usize, size.height as usize);
        b.present().map_err(|e| e.to_string())?;
        Ok(())
    }
    fn init_ui(&mut self) {
        let w = self.win.as_ref().unwrap();
        let ctx = egui::Context::default();
        self.pref.theme.apply(&ctx);
        ctx.style_mut_of(egui::Theme::Light, |s| {
            s.visuals.override_text_color = Some(egui::Color32::from_rgb(22, 42, 69));
            s.visuals.selection.bg_fill = egui::Color32::from_rgb(192, 220, 252);
            s.visuals.selection.stroke.color = egui::Color32::from_rgb(26, 75, 133);
            s.visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(226, 235, 246);
        });
        ctx.style_mut_of(egui::Theme::Dark, |s| {
            s.visuals.override_text_color = Some(egui::Color32::from_rgb(228, 235, 246));
            s.visuals.selection.bg_fill = egui::Color32::from_rgb(35, 79, 136);
            s.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(42, 56, 77);
            s.visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(42, 56, 77);
        });
        ctx.all_styles_mut(|s| {
            s.animation_time = 0.;
            let v = &mut s.visuals;
            v.window_corner_radius = 5.into();
            v.menu_corner_radius = 6.into();
            let rgb = egui::Color32::from_rgb;
            let (surface, edge, hover, focus) = if v.dark_mode {
                (
                    rgb(22, 32, 49),
                    rgb(57, 74, 99),
                    rgb(44, 69, 103),
                    rgb(131, 193, 255),
                )
            } else {
                (
                    rgb(250, 252, 255),
                    rgb(192, 207, 226),
                    rgb(219, 234, 254),
                    rgb(25, 91, 160),
                )
            };
            v.window_fill = surface;
            v.window_stroke = (1., edge).into();
            v.widgets.noninteractive.bg_stroke = (1., edge).into();
            v.widgets.hovered.weak_bg_fill = hover;
            v.widgets.hovered.bg_stroke = (1., focus).into();
            v.widgets.active.weak_bg_fill = v.selection.bg_fill;
            v.widgets.open.weak_bg_fill = hover;
            v.selection.stroke = (1.5, focus).into();
            s.spacing.menu_margin = 6.into();
            s.spacing.menu_width = 234.;
            s.spacing.scroll.dormant_handle_opacity = 0.7;
            s.spacing.scroll.floating_width = 4.;
            let w = &mut v.widgets;
            for b in [
                &mut w.noninteractive,
                &mut w.inactive,
                &mut w.hovered,
                &mut w.active,
                &mut w.open,
            ] {
                b.corner_radius = 2.into();
            }
            s.spacing.button_padding = vec2(6., 4.);
        });
        let proxy = self.proxy.clone();
        ctx.set_request_repaint_callback(move |x| {
            if x.delay == Duration::ZERO {
                let _ = proxy.send_event(Msg::Wake);
            }
        });
        self.gui = Some(egui_winit::State::new(
            ctx,
            egui::ViewportId::ROOT,
            w.as_ref(),
            Some(w.scale_factor() as f32),
            w.theme(),
            None,
        ));
    }
    fn launch_gpu(&mut self) {
        if self.gpu_pending {
            return;
        }
        self.gpu_pending = true;
        #[cfg(windows)]
        if let Some(w) = self.win.as_ref() {
            use winit::platform::windows::{IconExtWindows, WindowExtWindows};
            w.set_taskbar_icon(
                winit::window::Icon::from_resource(1, Some(winit::dpi::PhysicalSize::new(64, 64)))
                    .ok(),
            );
        }
        self.init_ui();

        if self.nav.folder.as_os_str().is_empty() && self.file.is_file() {
            self.nav.sync(&self.file, self.proxy.clone());
        }
        self.perf.gpu_begin = Some(Instant::now());
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let _ = proxy.send_event(Msg::Instance(Gpu::instance()));
        });
    }
    fn init_device(&self, instance: wgpu::Instance) {
        let win = self.win.clone().unwrap();
        let proxy = self.proxy.clone();
        let init = Gpu::surface(win.clone(), instance);
        std::thread::spawn(move || {
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                init.and_then(|pair| pollster::block_on(Gpu::new(win, pair)))
                    .map_err(|e| e.to_string())
            }))
            .unwrap_or_else(|_| Err("GPU pipeline initialization failed".into()));
            let _ = proxy.send_event(Msg::Gpu(Box::new(res)));
        });
    }
    fn draw(&mut self) {
        let win = self.win.clone().unwrap();
        let size = win.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }
        if self.gpu.is_none() {
            #[cfg(not(target_os = "macos"))]
            let _ = self.cpu();
            return;
        }
        let state = self.gui.as_mut().unwrap();
        let mut input = state.take_egui_input(&win);
        if self.perf.target.is_some() {
            // Exercise fractional UI scales without changing desktop preferences.
            if let Ok(value) = std::env::var("IVA_DPI") {
                let scale: f32 = value.parse().unwrap();
                assert!((0.75..=4.).contains(&scale));
                input
                    .viewports
                    .get_mut(&egui::ViewportId::ROOT)
                    .unwrap()
                    .native_pixels_per_point = Some(scale);
                input.screen_rect = Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(size.width as f32, size.height as f32) / scale,
                ));
            }
        }
        let ctx = state.egui_ctx().clone();
        if self.perf.target.is_some()
            && std::env::var("IVA_PANEL").as_deref() == Ok("context")
            && !ctx.is_context_menu_open()
        {
            let pos = egui::pos2(88., 62.);
            input.events.push(egui::Event::PointerMoved(pos));
            for pressed in [true, false] {
                input.events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Secondary,
                    pressed,
                    modifiers: Default::default(),
                });
            }
        }
        if cfg!(target_os = "macos") {
            input::control_click(&mut input.events, &mut self.tools.control_click);
        }
        self.handle_tab(&mut input, &ctx);
        let output = ctx.run(input, |ctx| {
            self.ui(ctx, &win);
            self.tools.loading.overlay(ctx);
        });
        self.gui
            .as_mut()
            .unwrap()
            .handle_platform_output(&win, output.platform_output);
        let g = self.gpu.as_mut().unwrap();
        for (id, delta) in &output.textures_delta.set {
            g.gui.update_texture(&g.device, &g.queue, *id, delta);
        }
        let out = if self.perf.target.is_some() {
            None
        } else {
            let Ok(out) = g.surface.get_current_texture() else {
                g.configure(size.width, size.height);
                win.request_redraw();
                return;
            };
            Some(out)
        };
        let target = self
            .perf
            .target
            .as_ref()
            .unwrap_or_else(|| &out.as_ref().unwrap().texture)
            .create_view(&Default::default());
        let jobs = ctx.tessellate(output.shapes, output.pixels_per_point);
        let desc = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [size.width, size.height],
            pixels_per_point: output.pixels_per_point,
        };
        let mut enc = g.device.create_command_encoder(&Default::default());
        let (shown, view) = if self.tools.hold || self.tools.show {
            self.tools
                .reference
                .as_ref()
                .map(|(f, v)| (Some(f), v))
                .unwrap_or((self.frame.as_ref(), &self.view))
        } else {
            (self.frame.as_ref(), &self.view)
        };
        let shown = if self.mat.as_ref().is_some_and(|m| m.panel_view()) {
            None
        } else {
            shown
        };
        let mut p = shown.map_or([0.; 16], |f| {
            view.params(f, vec2(size.width as f32, size.height as f32))
        });
        // Lower four bits hold orientation. Bits 4-5 select the alpha backdrop, also for reference A.
        p[10] += (self.pref.background as u8 * 16) as f32;
        if !g.image(&mut enc, &target, shown, p) && self.error.is_empty() {
            self.error = format!(
                "Image exceeds GPU texture limit ({} px)",
                g.device.limits().max_texture_dimension_2d
            );
            win.request_redraw();
        }
        let extra = g
            .gui
            .update_buffers(&g.device, &g.queue, &mut enc, &jobs, &desc);
        {
            let mut pass = enc
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &target,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                })
                .forget_lifetime();
            g.gui.render(&mut pass, &jobs, &desc);
        }
        g.queue.submit(extra.into_iter().chain([enc.finish()]));
        if let Some(out) = out {
            win.pre_present_notify();
            out.present();
        } else {
            let _ = g.device.poll(wgpu::Maintain::Wait);
        }
        #[cfg(target_os = "macos")]
        if self.perf.first == 0. && shown.is_some() {
            self.perf.first = ms(self.start);
        }
        for id in output.textures_delta.free {
            g.gui.free_texture(&id);
        }
    }
}
impl ApplicationHandler<Msg> for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.win.is_some() {
            return;
        }
        let bench = !self.args.is_empty() || std::env::var_os("IVA_SMOKE").is_some();
        // Decode only the small caption icon on the first-frame path.
        let icon = image::load_from_memory(include_bytes!("caption.png"))
            .ok()
            .and_then(|x| {
                let rgba = x.into_rgba8();
                let (w, h) = rgba.dimensions();
                winit::window::Icon::from_rgba(rgba.into_raw(), w, h).ok()
            });
        let mut attr = Window::default_attributes()
            .with_window_icon(icon)
            .with_title(self.title())
            .with_visible(!bench)
            .with_inner_size(winit::dpi::PhysicalSize::new(1184, 761));
        if !bench {
            attr = window_size::initial(el, attr, &self.pref);
        } else if std::env::var_os("IVA_SMOKE").is_some() {
            if let Ok(size) = std::env::var("IVA_SCREEN") {
                let (width, height) = size.split_once('x').expect("IVA_SCREEN=WIDTHxHEIGHT");
                attr = attr.with_inner_size(winit::dpi::PhysicalSize::new(
                    width.parse::<u32>().unwrap(),
                    height.parse::<u32>().unwrap(),
                ));
            }
        }
        let w = Arc::new(el.create_window(attr).unwrap());
        self.win = Some(w.clone());
        if !self.file.as_os_str().is_empty() {
            self.open(self.file.clone());
            // Overlap Metal startup with decoding. Bench/smoke needs the frame
            // before Msg::Gpu triggers the offscreen render.
            #[cfg(target_os = "macos")]
            if !bench {
                self.launch_gpu();
            }
        } else {
            self.launch_gpu()
        }
    }
    fn user_event(&mut self, el: &ActiveEventLoop, msg: Msg) {
        let Some(w) = self.win.clone() else { return };
        let wake = matches!(msg, Msg::Wake);
        match msg {
            Msg::Wake => {}
            Msg::Export(result) => {
                self.tools.exporting = false;
                match result {
                    Ok(p) => {
                        self.flash(format!("Saved {}", p.display()));
                        if p.parent() == Some(self.nav.folder.as_path()) {
                            self.nav.choose_first = false;
                            self.nav
                                .list(self.nav.folder.clone(), true, self.proxy.clone());
                        }
                    }
                    Err(e) => self.flash(e),
                }
            }
            Msg::Archive(id, s) => {
                if id == self.generation {
                    self.tools.archive = Some(s);
                }
            }
            #[cfg(target_os = "macos")]
            Msg::ResetPreferences => {
                if let Some(path) = prefs::Prefs::path() {
                    if let Err(e) = std::fs::remove_file(path) {
                        if e.kind() != std::io::ErrorKind::NotFound {
                            self.flash(e.to_string());
                            return;
                        }
                    }
                    el.exit();
                }
                return;
            }
            Msg::Release(state) => self.tools.update = state,
            #[cfg(windows)]
            Msg::MaintenanceExit => {
                self.save();
                el.exit();
                return;
            }
            Msg::Browser(update) => {
                self.update_browser(update);
            }
            Msg::Instance(instance) => {
                self.init_device(instance);
                return;
            }
            Msg::Gpu(res) => match *res {
                Ok(mut g) => {
                    let sz = w.inner_size();
                    g.configure(sz.width, sz.height);
                    self.perf.gpu = self.perf.gpu_begin.map(ms).unwrap_or_default();
                    self.gpu = Some(g);
                    self.show_stack();
                    if !self.args.is_empty() {
                        self.perf.prepare(self.gpu.as_ref().unwrap());
                        self.draw();
                        self.perf.gpu = ms(self.start);
                        self.view.range = [1000., 2020.];
                        self.view.lock = true;
                        self.open(PathBuf::from(&self.args[2]));
                        return;
                    }
                    if std::env::var_os("IVA_SMOKE").is_some() {
                        let mode = std::env::var("IVA_PANEL").unwrap_or_default();
                        self.tools.osd =
                            (mode == "osd").then(|| Instant::now() + Duration::from_secs(10));
                        self.inspector = matches!(mode.as_str(), "display" | "all" | "composite");
                        if mode == "edit" {
                            self.start_edit();
                        }
                        self.nav.grid = mode == "grid";
                        self.nav.tree_pin = mode == "folders" || mode == "all";
                        self.nav.pinned = self.nav.tree_pin;
                        if mode == "panel-check" || mode == "array-resize" {
                            self.test_panel_inputs(&mode);
                        }
                        if mode == "dialog-check" {
                            self.test_dialog_keys();
                        }
                        if mode == "rgb-red" {
                            self.view.rgb = [1., 0., 0.];
                        }
                        if mode == "folder-resize" {
                            self.test_folder_resize();
                        }
                        self.tools.settings = matches!(
                            mode.as_str(),
                            "settings"
                                | "mapping"
                                | "about"
                                | "associations"
                                | "mat-settings"
                                | "mat-fixed"
                        );
                        self.tools.settings_tab = match mode.as_str() {
                            "mat-settings" | "mat-fixed" => 4,
                            "mapping" => 1,
                            "about" => 2,
                            "associations" => 3,
                            _ => 0,
                        };
                        self.tools.help = mode == "help";
                        self.tools.menu = mode == "menu";
                        if mode == "settings-light" {
                            self.pref.theme = prefs::Theme::Light;
                            self.pref.theme.apply(self.gui.as_ref().unwrap().egui_ctx());
                            self.tools.settings = true;
                        }
                        if mode == "mat-keep-image" {
                            self.mat.as_mut().unwrap().select_view(false);
                        }
                        if matches!(
                            mode.as_str(),
                            "mat-na" | "mat-range" | "mat-keep-image" | "mat-keep-matrix"
                        ) {
                            let m = self.mat.as_ref().unwrap();
                            let i = m
                                .doc
                                .nodes
                                .iter()
                                .position(|n| n.name == "na_design")
                                .unwrap();
                            self.switch_array(m.doc.select(i));
                            if mode == "mat-keep-image" {
                                assert!(!self.mat.as_ref().unwrap().matrix);
                            }
                            if mode == "mat-keep-matrix" {
                                let m = self.mat.as_mut().unwrap();
                                m.select_view(true);
                                let selection = m.doc.initial().unwrap();
                                self.switch_array(selection);
                                assert!(self.mat.as_ref().unwrap().matrix);
                            }
                        }
                        if matches!(mode.as_str(), "array-line" | "array-scatter" | "array-na") {
                            let m = self.mat.as_mut().unwrap();
                            m.select_plot(mode != "array-line");
                            if mode == "array-na" {
                                let s = m.doc.select(
                                    m.doc
                                        .nodes
                                        .iter()
                                        .position(|n| n.name == "na_design")
                                        .unwrap(),
                                );
                                self.switch_array(s);
                            }
                        }
                        if mode == "mat-compact" {
                            self.mat.as_mut().unwrap().open = false;
                        }
                        if mode == "mat-photo" {
                            self.mat.as_mut().unwrap().select_view(false);
                        }
                        if mode == "mat-phase" {
                            let mut s = self.mat.as_ref().unwrap().selected.clone().unwrap();
                            s.component = mat::Component::Phase;
                            self.switch_array(s);
                        }
                        if mode == "mat-click" || mode == "mat-cell" {
                            self.test_point(&mode);
                        }
                        if mode == "mat-tree" {
                            if let Some(m) = &mut self.mat {
                                m.expand_for_capture();
                            }
                        }
                        if mode == "mat-permute" {
                            if let Some(mut s) = self.mat.as_ref().and_then(|m| m.selected.clone())
                            {
                                if s.order.len() >= 3 {
                                    s.order.swap(0, 2);
                                    self.switch_array(s);
                                }
                            }
                        }
                        if mode == "mat-image" {
                            self.toggle_workspace();
                            self.tools.stack_until = None;
                        }
                        if mode == "keys" {
                            self.test_keys();
                        }
                        for _ in 0..3 {
                            self.draw();
                        }
                    }
                }
                Err(e) => {
                    if cfg!(windows) && !self.retrying && std::env::var_os("WGPU_BACKEND").is_none()
                    {
                        self.retrying = true;
                        let proxy = self.proxy.clone();
                        std::thread::spawn(move || {
                            let _ = proxy.send_event(Msg::Instance(wgpu::Instance::new(
                                &wgpu::InstanceDescriptor {
                                    backends: wgpu::Backends::DX12,
                                    ..Default::default()
                                },
                            )));
                        });
                        return;
                    }
                    if !self.args.is_empty() || std::env::var_os("IVA_SMOKE").is_some() {
                        panic!("{e}")
                    }
                    diagnostics::event(format_args!("GPU error {e}"));
                    rfd::MessageDialog::new()
                        .set_title("IVA View · GPU error")
                        .set_description(e)
                        .show();
                    el.exit();
                    return;
                }
            },
            Msg::Mat(id, doc, decode) if id == self.generation => {
                self.perf.decode = decode;
                let sel = doc.initial();
                self.mat = Some(workspace::Workspace::new(doc, self.view.palette));
                self.view.palette = 4;
                if let Some(s) = sel {
                    self.switch_array(s)
                } else {
                    self.tools.loading.finish();
                    if self.gpu.is_none() {
                        self.launch_gpu();
                    }
                }
            }
            Msg::Frame(id, i, ticket, f, plane)
                if id == self.generation && i == self.page && ticket == self.sci.ticket =>
            {
                self.tools.loading.finish();
                let first = self.frame.is_none();
                if let Some(m) = &mut self.mat {
                    if m.reset {
                        self.view.range = f.auto;
                        m.reset = false;
                    }
                }
                let changed = self.tools.previous.is_some_and(|l| l != f.label());
                if changed && self.args.is_empty() {
                    self.view.lock = false
                }
                if !self.view.lock && (first || changed || self.tools.auto) {
                    self.view.range = f.auto
                }
                self.tools.previous = Some(f.label());
                if first {
                    if let Some(s) = self.tools.restore_zoom.take() {
                        let sz = w.inner_size();
                        self.view.zoom = 1.;
                        self.view.zoom =
                            s / self.view.scale(&f, vec2(sz.width as f32, sz.height as f32));
                    }
                    if self.pref.osd {
                        self.tools.osd = Some(Instant::now() + Duration::from_millis(1500));
                    }
                }
                if first {
                    diagnostics::event(format_args!("ready {}x{} {}", f.w, f.h, f.label()));
                    self.sci.limits = f.bounds;
                    self.sci.timing = f.delay > 0;
                }
                if !self.sci.mix && (self.count > 1 || first) {
                    self.sci.recent.retain(|(page, _)| *page != i);
                    self.sci.recent.push_front((i, Arc::downgrade(&f)));
                    self.sci.recent.truncate(32);
                }
                self.frame = Some(f);
                if self.sci.timing {
                    self.next = Instant::now() + self.frame_interval();
                }
                self.shown = i;
                if first && self.gpu.is_none() {
                    #[cfg(not(target_os = "macos"))]
                    {
                        let result = self.cpu();
                        self.perf.first = ms(self.start);
                        if !self.args.is_empty() {
                            result.unwrap();
                        }
                    }
                    self.perf.plane = plane;
                    self.launch_gpu();
                }
                if !self.args.is_empty()
                    && self.generation == 2
                    && i == self.page
                    && self.perf.tick.is_some()
                {
                    self.advance(el);
                    return;
                }
            }
            Msg::Count(id, n, layout, spacing) if id == self.generation => {
                self.sci.voxels.load(spacing);
                if let Some(f) = &self.frame {
                    self.sci.dims = [
                        f.w as usize,
                        f.h as usize,
                        layout.as_ref().map_or(n, |l| l.z),
                    ];
                    self.sci.cursor = self.sci.dims.map(|n| n / 2);
                }
                self.sci.axes = layout;
                if self.sci.timing && n > 1 {
                    self.playing = true;
                    self.next = Instant::now() + self.frame_interval();
                }
                self.count = n;
                self.show_stack();
                self.tools.histogram = None;
                if !self.args.is_empty() && self.generation == 2 {
                    assert_eq!(n, 3);
                    self.advance(el);
                    return;
                }
            }
            Msg::Error(id, ticket, e)
                if id == self.generation && ticket.is_none_or(|t| t == self.sci.ticket) =>
            {
                if !self.args.is_empty() {
                    panic!("{e}")
                }
                self.tools.loading.finish();
                diagnostics::event(format_args!("decode error {e}"));
                self.error = e;
                self.playing = false;
                self.page = self.shown;
                if self.frame.is_none() && self.gpu.is_none() {
                    self.launch_gpu()
                }
            }
            _ => return,
        }
        if let Some(path) = std::env::var_os("IVA_SMOKE") {
            if matches!(
                std::env::var("IVA_PANEL").as_deref(),
                Ok("stack-xz" | "physical-xz")
            ) {
                if std::env::var("IVA_PANEL").as_deref() == Ok("physical-xz") {
                    self.sci.voxels.physical = true;
                    self.sci.voxels.editing = true;
                }
                if self.sci.dims[2] < 2 {
                    return;
                }
                if self.sci.plane != data::reslice::Plane::XZ {
                    self.permute_stack(data::reslice::Plane::XZ);
                    return;
                }
                if self
                    .frame
                    .as_ref()
                    .is_none_or(|f| f.h != self.sci.dims[2] as u32)
                {
                    return;
                }
                self.inspector = true;
            }
            if std::env::var("IVA_PANEL").as_deref() == Ok("composite") {
                self.change_mix(true);
                if !self.sci.mix || self.frame.as_ref().is_none_or(|f| f.scalar()) {
                    return;
                }
            }
            if self.mat.as_ref().is_some_and(|m| m.reset) && self.error.is_empty() {
                return;
            }
            if self.gpu.is_some()
                && (!(self.nav.pinned || self.nav.grid)
                    || (!self.nav.last.is_empty() && self.nav.thumbs.len() == self.nav.last.len())
                    || self.start.elapsed().as_secs() > 8)
            {
                if std::env::var("IVA_PANEL").as_deref() == Ok("mat-range") {
                    self.test_grid();
                }
                if std::env::var("IVA_PANEL").as_deref() == Ok("loading") {
                    let now = Instant::now();
                    self.tools.loading.begin(now);
                    self.tools.loading.tick(now + Duration::from_secs(1));
                }
                self.perf.prepare(self.gpu.as_ref().unwrap());
                if std::env::var_os("IVA_DPI").is_some() {
                    self.draw();
                    self.draw();
                }
                self.draw();
                self.draw();
                if let Ok(dpi) = std::env::var("IVA_DPI") {
                    let dpi = dpi.parse::<f32>().unwrap();
                    let ctx = self.gui.as_ref().unwrap().egui_ctx();
                    assert!((ctx.pixels_per_point() - dpi).abs() < 0.001);
                    let screen = ctx.screen_rect().expand(1.);
                    match std::env::var("IVA_PANEL").as_deref() {
                        Ok("display") => assert!(self.tools.display_bounds.is_some()),
                        Ok("mat-photo" | "mat-keep-matrix") => {
                            assert!(self.mat.as_ref().and_then(|m| m.bounds).is_some())
                        }
                        Ok("settings" | "associations") => assert!(self.tools.settings),
                        Ok("menu") => assert!(self.tools.menu),
                        Ok("context") => {
                            assert!(self.gui.as_ref().unwrap().egui_ctx().is_context_menu_open())
                        }
                        Ok("help") => assert!(self.tools.help),
                        Ok("grid") => assert!(self.nav.grid),
                        _ => {}
                    }
                    for bounds in [
                        self.tools.display_bounds,
                        self.mat.as_ref().and_then(|m| m.bounds),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        assert!(
                            screen.contains_rect(bounds),
                            "Panel {bounds:?} outside {screen:?}"
                        );
                    }
                }
                let g = self.gpu.as_ref().unwrap();
                g.device.poll(wgpu::Maintain::Wait);
                let rendered = ms(self.start);
                self.perf
                    .capture(g, PathBuf::from(&path).with_extension("png"));
                if std::env::var_os("IVA_PROFILE").is_some() {
                    std::fs::write(
                        PathBuf::from(&path).with_extension("timing"),
                        format!(
                            "decode={}\nplane={}\npreview={}\ngpu={}\nrendered={}\ncaptured={}\n",
                            self.perf.decode,
                            self.perf.plane,
                            self.perf.first,
                            self.perf.gpu,
                            rendered,
                            ms(self.start)
                        ),
                    )
                    .unwrap();
                }
                std::fs::write(path, format!("{}   {}", self.title(), self.error)).unwrap();
                el.exit();
                return;
            }
        }
        if !wake {
            w.set_title(&self.title());
        }
        w.request_redraw();
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let w = self.win.clone().unwrap();
        if let WindowEvent::ModifiersChanged(m) = &event {
            self.tools.modifiers = m.state();
        }
        if self.gpu.is_none() {
            use winit::keyboard::{Key as K, NamedKey};
            match &event {
                WindowEvent::KeyboardInput { event: k, .. } if k.state.is_pressed() => {
                    match &k.logical_key {
                        K::Named(NamedKey::Tab) if !k.repeat && self.tools.modifiers.is_empty() => {
                            self.inspector ^= true
                        }
                        K::Named(key) if self.tools.modifiers.is_empty() => {
                            let pair = match key {
                                NamedKey::ArrowLeft => Some((2, -1)),
                                NamedKey::ArrowRight => Some((2, 1)),
                                NamedKey::ArrowUp => Some((3, -1)),
                                NamedKey::ArrowDown => Some((3, 1)),
                                NamedKey::PageUp => Some((4, -1)),
                                NamedKey::PageDown => Some((4, 1)),
                                _ => None,
                            };
                            if let Some((i, d)) = pair {
                                self.handle_pair(i, d, Vec2::ZERO, 0.18);
                                w.request_redraw();
                            }
                        }
                        _ => {}
                    }
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    let dy = match delta {
                        winit::event::MouseScrollDelta::LineDelta(_, v) => *v,
                        winit::event::MouseScrollDelta::PixelDelta(p) => p.y as f32,
                    };
                    if dy != 0. {
                        let i = if self.tools.modifiers.control_key()
                            || (cfg!(target_os = "macos") && self.tools.modifiers.super_key())
                        {
                            input::CTRL_WHEEL
                        } else {
                            input::WHEEL
                        };
                        let continuous =
                            matches!(delta, winit::event::MouseScrollDelta::PixelDelta(_));
                        let delta = if continuous {
                            dy / w.scale_factor() as f32
                        } else {
                            dy
                        };
                        if self.wheel_ready(i, delta, continuous) {
                            self.handle_pair(i, if dy > 0. { -1 } else { 1 }, Vec2::ZERO, 0.18);
                            w.request_redraw();
                        }
                    }
                }
                _ => {}
            }
            if !matches!(
                event,
                WindowEvent::KeyboardInput { .. } | WindowEvent::MouseWheel { .. }
            ) {
                if let Some(gui) = &mut self.gui {
                    let _ = gui.on_window_event(&w, &event);
                }
            }
        } else if self
            .gui
            .as_mut()
            .unwrap()
            .on_window_event(&w, &event)
            .repaint
        {
            w.request_redraw();
        }
        match event {
            WindowEvent::CloseRequested => {
                self.save();
                el.exit()
            }
            WindowEvent::Focused(false) => {
                self.tools.modifiers = Default::default();
                self.tools.control_click = false;
                self.tools.hold = false;
                self.wheel_rest = 0.;
            }
            WindowEvent::MouseInput {
                button,
                state: winit::event::ElementState::Pressed,
                ..
            } if !self.tools.settings
                && !self.tools.help
                && self.tools.editor.is_none()
                && !self.tools.menu
                && !self.nav.grid
                && !self.gui.as_ref().is_some_and(|g| {
                    g.egui_ctx().is_context_menu_open()
                        || g.egui_ctx().memory(|m| m.any_popup_open())
                }) =>
            {
                match button {
                    winit::event::MouseButton::Back => {
                        self.handle_pair(input::SIDE, -1, Vec2::ZERO, 0.18);
                        w.request_redraw()
                    }
                    winit::event::MouseButton::Forward => {
                        self.handle_pair(input::SIDE, 1, Vec2::ZERO, 0.18);
                        w.request_redraw()
                    }
                    _ => {}
                }
            }
            WindowEvent::DroppedFile(path) => self.open(path),
            WindowEvent::RedrawRequested if self.args.is_empty() => self.draw(),
            WindowEvent::ScaleFactorChanged { .. } => w.request_redraw(),
            WindowEvent::Resized(s) => {
                if let Some(g) = &mut self.gpu {
                    g.configure(s.width, s.height);
                }
                w.request_redraw();
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        self.tick(el)
    }
}
fn main() {
    let start = Instant::now();
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    #[cfg(windows)]
    if args.len() == 1 && args[0] == "--iva-restarted" {
        args.clear();
        updates::after_restart();
    }
    let bench = args.first().is_some_and(|x| x == "--bench") && args.len() == 4;
    if !bench && std::env::var_os("IVA_SMOKE").is_none() {
        diagnostics::start();
    }
    let file = args
        .get(bench as usize)
        .map(PathBuf::from)
        .unwrap_or_default();
    if !bench {
        args.clear();
    }
    let initial = if file.as_os_str().is_empty()
        || file.is_dir()
        || mat::accepts(&file)
        || archive::accepts(&file)
    {
        None
    } else {
        let p = file.clone();
        Some(std::thread::spawn(move || Stack::open(&p)))
    };

    let el = EventLoop::with_user_event().build().unwrap();
    let pref = if bench {
        prefs::Prefs::default()
    } else {
        let mut prefs = prefs::Prefs::load();
        if std::env::var_os("IVA_SMOKE").is_some() {
            if std::env::var("IVA_PANEL").as_deref() == Ok("mat-fixed") {
                prefs.array_view.automatic = false;
                prefs.array_view.default_matrix = true;
            }
            prefs.background = match std::env::var("IVA_BACKGROUND").as_deref() {
                Ok("black") => prefs::Background::Black,
                Ok("white") => prefs::Background::White,
                _ => prefs::Background::Checkerboard,
            };
            prefs.theme = match std::env::var("IVA_THEME").as_deref() {
                Ok("light") => prefs::Theme::Light,
                Ok("system") => prefs::Theme::System,
                _ => prefs::Theme::Dark,
            };
        }
        prefs
    };
    let mut app = App {
        serial: Default::default(),
        latest: Default::default(),
        nav: Default::default(),
        tools: Default::default(),
        retrying: false,
        fps: pref.fps,
        pref,
        proxy: el.create_proxy(),
        win: None,
        gui: None,
        gpu: None,
        file,
        generation: 0,
        request: None,
        wheel_rest: 0.,
        mat: None,
        sci: Default::default(),
        page: 0,
        shown: 0,
        count: 1,
        frame: None,
        view: View::default(),
        inspector: false,
        playing: false,
        next: start,

        error: String::new(),
        initial,
        args,
        start,
        gpu_pending: false,
        perf: Default::default(),
    };
    el.run_app(&mut app).unwrap();
    diagnostics::event(format_args!("normal exit"));
}

// Run with IVA_SMOKE and IVA_PANEL=keys against the three-page test stack.
impl App {
    fn handle_tab(&mut self, input: &mut egui::RawInput, ctx: &egui::Context) {
        if self.nav.grid
            || self.tools.editor.is_some()
            || self.tools.settings
            || self.tools.help
            || self.tools.menu
            || ctx.is_context_menu_open()
            || ctx.memory(|m| m.any_popup_open())
        {
            return;
        }
        input.events.retain(|event| {
            if let egui::Event::Key {
                key: egui::Key::Tab,
                pressed,
                repeat,
                modifiers,
                ..
            } = event
            {
                if !modifiers.is_none() {
                    return true;
                }
                if *pressed && !*repeat {
                    self.inspector ^= true;
                    self.tools.display_hover = false;
                    ctx.memory_mut(|m| {
                        if let Some(id) = m.focused() {
                            m.surrender_focus(id)
                        }
                    });
                }
                false
            } else {
                true
            }
        });
    }
    fn test_dialog_keys(&mut self) {
        use egui::{Event, Key, Modifiers, RawInput};
        let ctx = egui::Context::default();
        let win = self.win.clone().unwrap();
        let press = |app: &mut App, key, modifiers: Modifiers| {
            for pressed in [true, false] {
                let mut input = RawInput {
                    modifiers,
                    ..Default::default()
                };
                input.events.push(Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                });
                app.handle_tab(&mut input, &ctx);
                let _ = ctx.run(input, |c| app.ui(c, &win));
            }
        };
        self.inspector = true;
        self.tools.point = Some(0);
        press(self, Key::Comma, Modifiers::COMMAND);
        assert!(self.tools.settings);
        press(self, Key::F1, Modifiers::NONE);
        assert!(
            self.tools.help && !self.tools.settings,
            "overlapping dialogs"
        );
        press(self, Key::Escape, Modifiers::NONE);
        assert!(!self.tools.help && self.inspector && self.tools.point == Some(0));
        press(self, Key::F10, Modifiers::SHIFT);
        assert!(self.tools.menu);
        press(self, Key::Tab, Modifiers::NONE);
        assert!(self.inspector);
        press(self, Key::Escape, Modifiers::NONE);
        assert!(!self.tools.menu && self.inspector && self.tools.point == Some(0));
        press(self, Key::Tab, Modifiers::SHIFT);
        assert!(self.inspector);
    }
    fn test_panel_inputs(&mut self, mode: &str) {
        use egui::{pos2, Event, Key, Pos2, Rect};
        let ctx = egui::Context::default();
        let win = self.win.clone().unwrap();
        let draw = |app: &mut App, pos: Pos2, button: Option<bool>, tab: Option<bool>| {
            let mut input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(960., 720.))),
                ..Default::default()
            };
            input.events.push(Event::PointerMoved(pos));
            if let Some(pressed) = button {
                input.events.push(Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                });
            }
            if let Some(pressed) = tab {
                input.events.push(Event::Key {
                    key: Key::Tab,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Default::default(),
                });
            }
            app.handle_tab(&mut input, &ctx);
            let _ = ctx.run(input, |c| app.ui(c, &win));
        };
        let center = pos2(560., 300.);
        draw(self, center, None, None);
        draw(self, center, None, None);
        if mode == "panel-check" {
            let edge = pos2(958., 360.);
            draw(self, edge, None, None);
            assert!(self.tools.display_hover && !self.inspector);
            draw(self, edge, None, None);
            for _ in 0..3 {
                draw(self, edge, None, None);
            }
            let bounds = self.tools.display_bounds.unwrap();
            let button = bounds.min + vec2(120., 23.);
            for down in [None, Some(true), Some(false), None] {
                draw(self, button, down, None);
            }
            assert_eq!(
                self.tools.display_expanded,
                Some(true),
                "initial {bounds:?}, after {:?}, height {:?}",
                self.tools.display_bounds,
                self.pref.display_height
            );
            assert!(self.tools.display_bounds.unwrap().height() > bounds.height());
            for _ in 0..3 {
                draw(self, button, None, None);
            }
            let full = self.tools.display_bounds.unwrap();
            let grip = full.center_bottom() - vec2(0., 6.);
            let end = grip - vec2(0., 55.);
            for (p, down) in [
                (grip, None),
                (grip, Some(true)),
                (end, None),
                (end, Some(false)),
                (end, None),
            ] {
                draw(self, p, down, None);
            }
            assert!(
                self.tools.display_bounds.unwrap().height() < full.height() - 40.,
                "before {full:?}, after {:?}, height {:?}",
                self.tools.display_bounds,
                self.pref.display_height
            );
            draw(self, edge, None, Some(true));
            draw(self, center, None, Some(false));
            assert!(self.inspector);
            draw(self, center, None, Some(true));
            draw(self, center, None, Some(false));
            assert!(!self.inspector && !self.tools.display_hover);
            self.inspector = true;
            for (dpi, size) in [
                (1., vec2(680., 410.)),
                (1.5, vec2(800., 500.)),
                (2., vec2(480., 350.)),
            ] {
                ctx.set_pixels_per_point(dpi);
                for _ in 0..3 {
                    let input = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                        ..Default::default()
                    };
                    let _ = ctx.run(input, |c| self.ui(c, &win));
                }
                assert!(self.tools.display_bounds.unwrap().bottom() <= size.y);
            }
            self.inspector = false;
            return;
        }
        let bounds = |app: &App| app.mat.as_ref().unwrap().bounds.unwrap();
        for (i, delta) in [vec2(-62., 0.), vec2(0., -74.), vec2(37., 36.)]
            .into_iter()
            .enumerate()
        {
            let r = bounds(self);
            let start = match i {
                0 => r.right_center() - vec2(6., 0.),
                1 => r.center_bottom() - vec2(0., 6.),
                _ => r.right_bottom() - vec2(8., 8.),
            };
            draw(self, start, None, None);
            draw(self, start, Some(true), None);
            draw(self, start + delta, None, None);
            draw(self, start + delta, Some(false), None);
            draw(self, center, None, None);
            let actual = bounds(self).size() - r.size();
            assert!(
                (actual - delta).length() < 4.,
                "array grip {i} expected {delta:?}, got {actual:?} bounds {r:?}, pref {:?}",
                self.pref.array_size
            );
        }
    }
    fn test_folder_resize(&mut self) {
        let ctx = egui::Context::default();
        self.nav.tree = true;
        let draw = |app: &mut Self, x, y, pressed: Option<bool>| {
            let pos = egui::pos2(x, y);
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(800., 600.),
                )),
                ..Default::default()
            };
            input.events.push(egui::Event::PointerMoved(pos));
            if let Some(pressed) = pressed {
                input.events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                });
            }
            let _ = ctx.run(input, |c| app.panels(c));
        };
        let drag = |app: &mut Self, (x, y), (u, v)| {
            draw(app, x, y, None);
            draw(app, x, y, None);
            draw(app, x, y, Some(true));
            draw(app, u, v, None);
            draw(app, u, v, Some(false));
        };
        drag(self, (246., 110.), (400., 110.));
        assert!(self.nav.tree && self.pref.tree_width > 350.);
        drag(self, (124., 428.), (124., 345.));
        assert!(
            self.pref.tree_height < 340.,
            "vertical {}",
            self.pref.tree_height
        );
        let corner = (26. + self.pref.tree_width, 26. + self.pref.tree_height);
        drag(self, corner, (corner.0 - 65., corner.1 + 65.));
        assert!(
            self.pref.tree_width < 340. && self.pref.tree_height > 360.,
            "corner"
        );
        drag(self, (188., 32.), (188., 32.));
        assert!(self.nav.grid, "expand grid");
        let x = 30. + self.pref.tree_width;
        drag(self, (x, 150.), (x - 48., 150.));
        assert!(self.nav.grid && self.pref.tree_width < 280., "divider");
        drag(self, (188., 32.), (188., 32.));
        assert!(!self.nav.grid, "collapse grid");
        // Exercise keyboard-only entry, movement without opening, and dismissal.
        let win = self.win.clone().unwrap();
        let files = std::mem::replace(&mut self.nav.files, vec![self.file.clone(); 8]);
        let original = self.nav.index.replace(0);
        let press = |app: &mut App, key: egui::Key, command: bool| {
            for pressed in [true, false] {
                let modifiers = egui::Modifiers {
                    command,
                    ctrl: command,
                    ..Default::default()
                };
                let mut input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(800., 600.),
                    )),
                    modifiers,
                    ..Default::default()
                };
                input.events.push(egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                });
                let _ = ctx.run(input, |c| app.ui(c, &win));
            }
        };
        press(self, egui::Key::G, true);
        assert!(self.nav.grid);
        press(self, egui::Key::ArrowRight, false);
        assert_eq!(self.nav.grid_cursor, Some(1));
        assert_eq!(self.nav.index, Some(0));
        press(self, egui::Key::Home, false);
        press(self, egui::Key::Enter, false);
        assert!(!self.nav.grid);
        self.nav.files = files;
        self.nav.index = original;
        self.nav.tree_pin = true;
    }
    fn test_point(&mut self, mode: &str) {
        let table = mode == "mat-cell";
        assert_eq!(self.mat.as_ref().unwrap().matrix, table);
        if !table {
            self.toggle_workspace();
        }
        let win = self.win.clone().unwrap();
        let ctx = egui::Context::default();
        let pos = if table {
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(1184., 761.),
                    )),
                    ..Default::default()
                };
                let _ = ctx.run(input, |c| self.ui(c, &win));
            }
            self.mat.as_ref().unwrap().grid.unwrap().min + vec2(98., 39.)
        } else {
            egui::pos2(592., 380.5)
        };
        for down in [None, None, Some(true), Some(false)] {
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(1184., 761.),
                )),
                ..Default::default()
            };
            input.events.push(egui::Event::PointerMoved(pos));
            if let Some(pressed) = down {
                input.events.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                });
            }
            let _ = ctx.run(input, |ctx| self.ui(ctx, &win));
        }
        assert!(self.tools.point.is_some(), "No selected value");
    }
    fn test_keys(&mut self) {
        use egui::Key;
        let win = self.win.clone().unwrap();
        let ctx = egui::Context::default();
        let mut key = |k: Key, pressed: bool| {
            let mut input = egui::RawInput::default();
            input.events.push(egui::Event::Key {
                key: k,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Default::default(),
            });
            self.handle_tab(&mut input, &ctx);
            let _ = ctx.run(input, |c| self.ui(c, &win));
        };
        key(Key::Tab, true);
        key(Key::Tab, false);
        key(Key::D, true);
        key(Key::D, false);
        key(Key::B, true);
        key(Key::B, false);
        key(Key::CloseBracket, true);
        key(Key::CloseBracket, false);
        key(Key::ArrowDown, true);
        key(Key::ArrowDown, false);
        key(Key::V, true);
        assert!(self.inspector, "inspector");
        assert!(self.view.lock, "lock");
        assert!(self.tools.hold, "hold");
        assert_eq!(self.page, 1);
        assert_eq!(self.view.turns, 1);
        assert!(self.tools.reference.is_some());
        // Remap the wheel to files. Leave the listing pending so the test can
        // inspect the requested direction without opening a different file.
        self.inspector = false;
        self.nav.files.clear();
        self.pref.input.pairs[input::WHEEL].action = input::Action::Files;
        let mut wheel = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(800., 600.),
            )),
            ..Default::default()
        };
        wheel
            .events
            .push(egui::Event::PointerMoved(egui::pos2(360., 220.)));
        let _ = ctx.run(wheel.clone(), |c| self.ui(c, &win));
        wheel.events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0., -30.),
            modifiers: Default::default(),
        });
        let _ = ctx.run(wheel.clone(), |c| self.ui(c, &win));
        assert_eq!(self.nav.pending.take(), Some(1));
        self.pref.input.pairs[input::WHEEL].reverse = true;
        let _ = ctx.run(wheel.clone(), |c| self.ui(c, &win));
        assert_eq!(self.nav.pending.take(), Some(-1));
        assert_eq!(self.page, 1);
        self.pref.input.pairs[input::WHEEL].action = input::Action::StackOrFiles;
        self.playing = true;
        let _ = ctx.run(wheel, |c| self.ui(c, &win));
        assert_eq!(self.page, 0);
        assert!(!self.playing);
        assert!(self.tools.stack_until.is_some());
        self.step(-1);
        assert_eq!(self.page, 0);
        self.pref.input.clicks = [input::Click::PrevFrame, input::Click::NextFrame];
        let f = self.frame.clone().unwrap();
        self.mapped_click(1, &f, vec2(800., 600.));
        assert_eq!(self.page, 1);
        self.mapped_click(0, &f, vec2(800., 600.));
        assert_eq!(self.page, 0);
        assert!(self.nav.pending.is_none());
    }
}
