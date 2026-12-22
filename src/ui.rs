use super::*;
use crate::view::FILTERS;
use egui::{Align2, Color32 as Color, Frame as Panel, Key, RichText as Text, Sense, Slider};
pub const GOLD: Color = Color::from_rgb(255, 204, 83);
pub const MUTED: Color = Color::from_rgb(155, 175, 203);
pub fn tone(ui: &egui::Ui, dark: Color, light: Color) -> Color {
    if ui.visuals().dark_mode {
        dark
    } else {
        light
    }
}
pub fn accent(ui: &egui::Ui) -> Color {
    tone(ui, GOLD, Color::from_rgb(128, 76, 0))
}
pub fn muted(ui: &egui::Ui) -> Color {
    tone(ui, MUTED, Color::from_rgb(67, 91, 121))
}
pub fn shortcut(label: &str) -> std::borrow::Cow<'_, str> {
    if cfg!(target_os = "macos") {
        label
            .replace("Ctrl+Shift+", "⇧⌘")
            .replace("Ctrl+", "⌘")
            .replace("F11", "Ctrl+⌘F")
            .into()
    } else {
        label.into()
    }
}
pub fn card(ctx: &egui::Context) -> Panel {
    let dark = ctx.theme() == egui::Theme::Dark;
    Panel::new()
        .fill(if dark {
            Color::from_rgba_unmultiplied(23, 32, 48, 249)
        } else {
            Color::from_rgba_unmultiplied(249, 251, 255, 252)
        })
        .stroke((
            1.,
            if dark {
                Color::from_rgb(48, 62, 82)
            } else {
                Color::from_rgb(183, 201, 221)
            },
        ))
        .corner_radius(5)
        .inner_margin(18)
}
pub fn section(ui: &mut egui::Ui, name: &str) {
    ui.add_space(8.);
    let title = ui.label(Text::new(name).color(muted(ui)).size(12.).strong());
    let y = title.rect.center().y;
    let x = title.rect.right() + 10.;
    if x < ui.max_rect().right() {
        ui.painter()
            .hline(x..=ui.max_rect().right(), y, ui.visuals().window_stroke);
    }
    ui.add_space(3.);
}
impl App {
    pub fn choose(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter(
                "Images, arrays and ZIP",
                &crate::mat::extensions().chain(["zip"]).collect::<Vec<_>>(),
            )
            .pick_file()
        {
            self.open(p);
        }
    }
    pub fn show_stack(&mut self) {
        if self.count > 1 {
            self.tools.stack_until = Some(Instant::now() + Duration::from_millis(2500));
        }
    }
    pub fn toggle_play(&mut self) {
        if self.count > 1 {
            self.playing ^= true;
            self.next = Instant::now() + self.frame_interval();
            self.show_stack();
        }
    }
    pub fn seek(&mut self, page: usize) {
        if self.count > 1 {
            self.playing = false;
            self.show_stack();
            self.goto(page.min(self.count - 1));
        }
    }
    pub fn step(&mut self, d: isize) {
        self.seek(self.page.saturating_add_signed(d));
    }
    fn display_panel(&mut self, ctx: &egui::Context, f: &Arc<Frame>, bottom: f32, transport: bool) {
        let size = ctx.screen_rect().size();
        let rich = self.mat.is_some()
            || self.sci.axes.is_some()
            || (self.count > 1 && f.delay == 0)
            || matches!(
                f.data,
                data::Pixels::Word(_)
                    | data::Pixels::Wide(_)
                    | data::Pixels::Float(_)
                    | data::Pixels::Linear(_)
            );
        let expanded = self.tools.display_expanded.unwrap_or(rich);
        let limit = (size.y - bottom - if transport { 144. } else { 94. }).max(72.);
        let height = if expanded {
            self.pref.display_height.unwrap_or(limit).clamp(72., limit)
        } else {
            limit
        };
        let mut save = false;
        let mut content_top = 0.;
        let response = egui::Area::new("display".into())
            .order(egui::Order::Foreground)
            .anchor(Align2::RIGHT_TOP, vec2(-8., 8.))
            .show(ctx, |ui| {
                let panel = card(ctx).inner_margin(12).show(ui, |ui| {
                    ui.set_width(268.);
                    // set_max_height resets egui's cursor. Size the area before the fixed header.
                    if expanded {
                        ui.set_max_height(height + 90.);
                    }
                    ui.horizontal(|ui| {
                        ui.strong("Display");
                        if crate::panel_controls::pin(
                            ui,
                            &mut self.inspector,
                            "Keep Display open  ·  Tab",
                        ) {
                            self.tools.display_hover = true;
                        }
                        if ui
                            .button(if expanded { "Compact" } else { "Expand" })
                            .clicked()
                        {
                            self.tools.display_expanded = Some(!expanded);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Close").clicked() {
                                self.inspector = false;
                                self.tools.display_hover = false;
                            }
                        });
                    });
                    ui.separator();
                    ui.label(
                        Text::new(format!("{} × {}    /    {}", f.w, f.h, f.label()))
                            .color(muted(ui)),
                    );
                    ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
                    ui.spacing_mut().scroll.foreground_color = true;
                    ui.spacing_mut().scroll.bar_width = 9.;
                    let ink = ui.visuals().text_color();
                    ui.visuals_mut().widgets.inactive.fg_stroke = egui::Stroke::new(1.7_f32, ink);

                    let header_end = ui.min_rect().bottom();
                    let scroll = egui::ScrollArea::vertical()
                        .id_salt(("display-controls", expanded))
                        .max_height(height)
                        .min_scrolled_height(64.)
                        .show(ui, |ui| {
                            ui.add_space(3.);
                            if expanded {
                                self.settings(ui, f);
                            } else {
                                ui.horizontal(|ui| {
                                    if ui.button("Fit").clicked() {
                                        self.view.fit();
                                    }
                                    if ui.button("100%").clicked() {
                                        self.view.actual_pixels();
                                    }
                                    if ui.button("Reset display").clicked() {
                                        self.reset_display(f);
                                    }
                                });
                                ui.add(Slider::new(&mut self.view.gamma, 0.1..=4.).text("Gamma"));
                            }
                            ui.add_space(12.);
                        });
                    content_top = scroll.inner_rect.top();
                    if content_top < header_end && std::env::var_os("IVA_SMOKE").is_some() {
                        panic!("Display controls overlap the header");
                    }
                });
                if expanded {
                    let r = panel.response.rect;
                    let used = r.bottom() - 12. - content_top;
                    crate::panel_controls::bottom_handle(ui, "display-height", r, |h| {
                        if h.double_clicked() {
                            self.pref.display_height = None
                        } else if h.dragged() {
                            self.pref.display_height =
                                Some((used + h.drag_delta().y).clamp(72., limit))
                        }
                        save = h.drag_stopped() || h.double_clicked();
                    });
                }
            });
        if save && std::env::var_os("IVA_SMOKE").is_none() {
            if let Err(e) = self.pref.save() {
                self.error = e.to_string();
            }
        }
        self.tools.display_bounds = Some(response.response.rect);
    }
    fn reset_display(&mut self, f: &Frame) {
        self.tools.auto = false;
        self.view = View {
            aspect: self.view.aspect,
            range: f.auto,
            ..Default::default()
        };
    }
    fn settings(&mut self, ui: &mut egui::Ui, f: &Arc<Frame>) {
        ui.set_width(250.);
        ui.spacing_mut().item_spacing.y = 5.;
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        if self.mat.is_some() && ui.button("Array workspace   ·   M").clicked() {
            self.toggle_workspace();
        }
        self.permute_controls(ui);
        self.scientific_controls(ui);
        if !f.scalar() {
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(Text::new("RGB BALANCE").size(11.).color(muted(ui)));
                if ui.small_button("Reset RGB").clicked() {
                    self.view.rgb = [1.; 3];
                }
            });
            ui.spacing_mut().slider_width = 133.;
            for (i, (label, swatch)) in [
                ("R", Color::from_rgb(242, 97, 111)),
                ("G", Color::from_rgb(53, 185, 121)),
                ("B", Color::from_rgb(80, 148, 245)),
            ]
            .into_iter()
            .enumerate()
            {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(4., 16.), Sense::hover());
                    ui.painter().rect_filled(rect, 2., swatch);
                    ui.label(label);
                    let mut percent = self.view.rgb[i] * 100.;
                    if ui
                        .add(
                            Slider::new(&mut percent, 0.0..=200.)
                                .integer()
                                .suffix("%")
                                .text(""),
                        )
                        .changed()
                    {
                        self.view.rgb[i] = percent / 100.;
                    }
                });
            }
        }
        self.histogram(ui, f);
        if self.mat.is_some() {
            workspace::scale_strip(ui, &self.view);
        }
        section(ui, "INTENSITY");
        let v = &mut self.view;
        let old = v.range;
        let min = old[0].min(f.bounds[0]);
        let max = old[1].max(f.bounds[1]);
        let speed = (max - min) / 500.;
        ui.spacing_mut().slider_width = 115.;
        for (i, label) in ["Low", "High"].into_iter().enumerate() {
            let slider = Slider::new(&mut v.range[i], min..=max)
                .clamping(if self.mat.is_some() {
                    egui::SliderClamping::Never
                } else {
                    egui::SliderClamping::Always
                })
                .drag_value_speed(speed.into())
                .text(label);
            ui.add(
                if matches!(f.data, data::Pixels::Float(_) | data::Pixels::Linear(_)) {
                    slider
                } else {
                    slider.integer()
                },
            );
        }
        if v.range[0] >= v.range[1] || !v.range.iter().all(|x| x.is_finite()) {
            v.range = old
        }
        ui.horizontal(|ui| {
            if ui.button(" Auto ").clicked() {
                v.range = f.auto
            }
            if ui.button(" Full ").clicked() {
                v.range = f.bounds
            }
            if ui.checkbox(&mut v.lock, "Lock range").changed() {
                self.tools.auto = false;
            }
        });
        if v.range != old {
            self.tools.auto = false;
        }
        if ui
            .checkbox(&mut self.tools.auto, "Auto on change")
            .changed()
        {
            v.lock = false;
            if self.tools.auto {
                v.range = f.auto
            }
        }
        ui.checkbox(&mut v.clipping, "Highlight clipping");
        ui.add_space(6.);
        ui.add(Slider::new(&mut v.gamma, 0.1..=4.).text("Gamma"));
        section(ui, "COLOR");
        ui.horizontal_wrapped(|ui| {
            for (i, name) in ["Gray", "Invert", "Heat", "Mint", "Ocean"]
                .iter()
                .enumerate()
            {
                ui.selectable_value(
                    &mut v.palette,
                    i,
                    if i == 0 && !f.scalar() { "RGB" } else { *name },
                );
            }
        });
        section(ui, "RESAMPLING");
        self.filters(ui);
        if self.count > 1 {
            section(ui, "STACK");
            if f.delay > 0 {
                ui.checkbox(&mut self.sci.timing, "Use animation timing");
            }
            ui.add(Slider::new(&mut self.fps, 1.0..=60.0).integer().text("fps"));
        }
        ui.add_space(10.);
        ui.separator();
        ui.collapsing("Metadata", |ui| {
            ui.add(egui::Label::new(self.file.to_string_lossy()).wrap());
            ui.label(format!(
                "{} × {}  ·  {}  ·  {}/{}",
                f.w,
                f.h,
                f.label(),
                self.shown + 1,
                self.count
            ));
            for (key, value) in &f.tags {
                ui.strong(*key);
                ui.add(egui::Label::new(value).wrap());
            }
        });
        if ui.button("Reset display").clicked() {
            self.reset_display(f);
        }
    }
    pub fn ui(&mut self, ctx: &egui::Context, win: &Window) {
        if self.tools.editor.is_some() {
            if ctx.input(|i| i.key_pressed(Key::Escape))
                && !ctx.memory(|m| m.any_popup_open())
                && !ctx.is_context_menu_open()
            {
                self.tools.editor = None;
            } else {
                self.edit_ui(ctx);
            }
            return;
        }
        let size = win.inner_size();
        let sz = vec2(size.width as f32, size.height as f32);
        let dpi = ctx.pixels_per_point();
        let key = |k| ctx.input(|i| i.key_pressed(k));
        let popup = ctx.is_context_menu_open() || ctx.memory(|m| m.any_popup_open());
        let command = ctx.input(|i| i.modifiers.command);
        if !ctx.input(|i| i.key_down(Key::V)) {
            self.tools.hold = false;
        }
        if !popup {
            if command && key(Key::Comma) {
                self.tools.menu = false;
                self.tools.help = false;
                self.tools.settings ^= true;
                if !self.tools.settings {
                    self.save();
                }
            } else if key(Key::F1) {
                self.tools.menu = false;
                if self.tools.settings {
                    self.tools.settings = false;
                    self.save();
                }
                self.tools.help ^= true;
            } else if key(Key::Escape) {
                // Dismiss only the frontmost surface. Preserve the inspection state beneath it.
                if self.tools.settings {
                    self.tools.settings = false;
                    self.save();
                } else if self.tools.help {
                    self.tools.help = false;
                } else if self.tools.menu {
                    self.tools.menu = false;
                } else if self.nav.grid {
                    self.nav.grid = false;
                    self.nav.tree = false;
                } else if win.fullscreen().is_some() {
                    win.set_fullscreen(None);
                } else {
                    self.tools.point = None;
                    if let Some(m) = &mut self.mat {
                        m.range = None;
                    }
                    self.inspector = false;
                    self.tools.display_hover = false;
                    self.playing = false;
                    self.tools.slides = None;
                    self.tools.show = false;
                }
            } else if !self.tools.settings && !self.tools.help && !self.tools.menu && command {
                if key(Key::G) {
                    self.toggle_grid();
                }
                if key(Key::O) {
                    self.choose();
                }
                if cfg!(target_os = "macos") && ctx.input(|i| i.modifiers.ctrl) && key(Key::F) {
                    self.fullscreen();
                }
            }
        }
        if let Some(p) = ctx.pointer_hover_pos() {
            let right = ctx.screen_rect().right();
            if !ctx.is_using_pointer() && !popup {
                if p.x >= right - 8.
                    && p.y < ctx.screen_rect().bottom() - 10.
                    && !self.inspector
                    && !self.nav.grid
                    && !self.tools.help
                    && !self.tools.settings
                    && !self.tools.menu
                {
                    self.tools.display_hover = true;
                } else if self
                    .tools
                    .display_bounds
                    .is_none_or(|r| p.x < r.left() - 10.)
                {
                    self.tools.display_hover = false;
                }
            }
        }
        self.panels(ctx);
        if self.tools.settings || self.tools.help {
            if let Some(f) = &self.frame {
                self.view.filter = self.pref.filters[(self.view.scale(f, sz) >= 1.) as usize];
            }
            return;
        }
        if self.nav.grid && !self.tools.menu {
            // Keep grid input separate from image shortcuts, including Delete.
            return;
        }
        self.archive_bar(ctx);
        if self.mat.is_some() {
            self.workspace(ctx);
            if self.frame.is_none() {
                if !self.nav.files.is_empty() && !ctx.wants_keyboard_input() {
                    self.mapped_keys(ctx);
                }
                return;
            }
        }
        if self.frame.is_none() && !self.nav.files.is_empty() {
            self.mapped_keys(ctx);
        }
        let Some(f) = self.frame.clone() else {
            if !self.file.as_os_str().is_empty() && self.error.is_empty() {
                return;
            }
            egui::Area::new("welcome".into())
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    card(ctx).inner_margin(32).show(ui, |ui| {
                        ui.set_width((ctx.screen_rect().width() - 76.).clamp(180., 342.));
                        ui.horizontal(|ui| {
                            ui.label(Text::new("IVA").size(30.).strong().color(accent(ui)));
                            ui.label(Text::new("View").size(30.).strong());
                        });
                        ui.add_space(14.);
                        ui.label(Text::new("Drop an image, stack or array here").size(18.));
                        ui.label(
                            Text::new("JPEG   ·   PNG   ·   TIFF   ·   MAT   ·   NPY   ·   ZIP")
                                .color(muted(ui)),
                        );
                        ui.add_space(18.);
                        if ui
                            .add(
                                egui::Button::new(
                                    Text::new("Open image")
                                        .strong()
                                        .color(Color::from_rgb(14, 30, 56)),
                                )
                                .fill(GOLD)
                                .min_size(vec2(132., 34.)),
                            )
                            .clicked()
                        {
                            self.choose();
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Open folder…").clicked() {
                                self.pick_folder()
                            }
                            if ui.button("Settings…").clicked() {
                                self.tools.settings = true
                            }
                        });
                        if !self.error.is_empty() {
                            ui.colored_label(accent(ui), &self.error);
                        }
                    });
                });
            return;
        };
        if !ctx.wants_keyboard_input() && !self.tools.menu && !popup {
            self.keys(ctx, &f);
        }
        if self.tools.menu {
            let mut open = true;
            let menu = egui::Window::new("Commands")
                .open(&mut open)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .order(egui::Order::Foreground)
                .frame(card(ctx).inner_margin(10))
                .resizable(false)
                .default_width(234.)
                .collapsible(false)
                .show(ctx, |ui| self.menu(ui, ctx, &f, sz));
            if !open || (menu.is_some_and(|m| m.response.clicked_elsewhere()) && !popup) {
                self.tools.menu = false;
            }
            // Keep the stack transport and Display from covering the keyboard menu.
            return;
        }
        let pointer = ctx.pointer_hover_pos();
        let bottom = if !self.nav.grid
            && (self.nav.strip || self.nav.pinned)
            && !self.nav.files.is_empty()
        {
            self.pref.thumb * 0.72 + 63.
        } else {
            0.
        };
        let transport = !self.nav.grid
            && self.count > 1
            && (self.mat.as_ref().is_some_and(|m| m.panel_view())
                || self.inspector
                || self.pref.pin_stack
                || self.tools.stack_until.is_some()
                || self.tools.seeking
                || self.playing
                || bottom > 0.
                || pointer.is_some_and(|p| p.y > sz.y / dpi - 88.));
        egui::CentralPanel::default()
            .frame(Panel::NONE)
            .show(ctx, |ui| {
                if self.mat.as_ref().is_some_and(|m| m.panel_view()) {
                    self.matrix_view(ui, &f, bottom + if transport { 66. } else { 0. });
                    return;
                }
                let response = ui.allocate_rect(ui.max_rect(), Sense::click_and_drag());
                if response.clicked() && !response.double_clicked() {
                    if let Some(p) = response.interact_pointer_pos() {
                        if let Some(m) = &mut self.mat {
                            m.range = None;
                        }
                        self.tools.point = self
                            .view
                            .source(&f, self.view.image_point(&f, sz, p.to_vec2() * dpi));
                    }
                }
                if response.double_clicked() {
                    self.tools.point = None;
                }
                self.point_overlay(ui, &f, sz, dpi, bottom + if transport { 66. } else { 0. });
                if response.dragged_by(egui::PointerButton::Primary) {
                    self.view.pan += response.drag_delta() * dpi;
                }
                if response.double_clicked() {
                    self.mapped_click(1, &f, sz);
                }
                if response.middle_clicked() {
                    self.mapped_click(0, &f, sz);
                }
                if response.hovered() && !popup {
                    let (wheel, ctrl, pinch) = ctx.input(|i| {
                        (
                            i.raw_scroll_delta.y,
                            i.modifiers.command || i.modifiers.ctrl,
                            i.events
                                .iter()
                                .filter_map(|e| {
                                    if let egui::Event::Zoom(z) = e {
                                        Some(*z)
                                    } else {
                                        None
                                    }
                                })
                                .product::<f32>(),
                        )
                    });
                    let anchor = pointer
                        .map(|p| p.to_vec2() * dpi - sz * 0.5)
                        .unwrap_or_default();
                    if wheel != 0. {
                        let index = if ctrl {
                            input::CTRL_WHEEL
                        } else {
                            input::WHEEL
                        };
                        let continuous = ctx.input(|i| {
                            i.events.iter().any(|e| {
                                matches!(
                                    e,
                                    egui::Event::MouseWheel {
                                        unit: egui::MouseWheelUnit::Point,
                                        ..
                                    }
                                )
                            })
                        });
                        if self.wheel_ready(index, wheel, continuous) {
                            self.handle_pair(
                                index,
                                if wheel > 0. { -1 } else { 1 },
                                anchor,
                                (wheel.abs() * 0.005).min(1.),
                            );
                        }
                    } else if pinch != 1. {
                        self.view.magnify(pinch, anchor);
                    }
                }
                response.context_menu(|ui| self.menu(ui, ctx, &f, sz));
            });
        if (self.inspector || self.tools.display_hover) && !self.nav.grid {
            self.display_panel(ctx, &f, bottom, transport);
        }
        if transport {
            // Keep the bottom resize handle accessible beside the stack controls.
            let tree_space = if self.nav.tree || self.nav.tree_pin {
                self.pref.beside_tree(sz.x / dpi)
            } else {
                0.
            };
            let offset = if sz.x / dpi - tree_space >= 410. {
                tree_space
            } else {
                0.
            };
            egui::Area::new("transport".into())
                .order(egui::Order::Foreground)
                .anchor(Align2::CENTER_BOTTOM, vec2(offset * 0.5, -bottom - 10.))
                .show(ctx, |ui| {
                    card(ctx).inner_margin(10).show(ui, |ui| {
                        let width = sz.x / dpi - offset;
                        ui.set_max_width((width - 44.).max(160.));
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.;
                            if width > 520. {
                                ui.label(Text::new("STACK").strong().size(11.).color(muted(ui)));
                            }
                            if ui
                                .add_enabled(self.page > 0, egui::Button::new("Prev"))
                                .on_hover_text("Previous frame")
                                .clicked()
                            {
                                self.step(-1);
                            }
                            if ui
                                .add_sized(
                                    [52., 24.],
                                    egui::Button::new(if self.playing { "Pause" } else { "Play" }),
                                )
                                .on_hover_text("Space")
                                .clicked()
                            {
                                self.toggle_play();
                            }
                            if ui
                                .add_enabled(self.page + 1 < self.count, egui::Button::new("Next"))
                                .on_hover_text("Next frame")
                                .clicked()
                            {
                                self.step(1);
                            }
                            let mut page = self.page + 1;
                            ui.spacing_mut().slider_width = (width - 410.).clamp(72., 320.);
                            let slider =
                                ui.add(Slider::new(&mut page, 1..=self.count).show_value(false));
                            let number = ui
                                .add(
                                    egui::DragValue::new(&mut page)
                                        .range(1..=self.count)
                                        .update_while_editing(false),
                                )
                                .on_hover_text("Click to enter a frame number");
                            let seeking =
                                slider.dragged() || number.dragged() || number.has_focus();
                            if seeking {
                                self.playing = false;
                            }
                            if slider.changed() || number.changed() {
                                self.seek(page - 1);
                            }
                            if seeking || self.tools.seeking {
                                self.show_stack();
                            }
                            self.tools.seeking = seeking;
                            ui.label(Text::new(format!("/ {}", self.count)).color(accent(ui)));
                            if ui
                                .selectable_label(self.pref.pin_stack, "Pin")
                                .on_hover_text("Keep the stack bar visible")
                                .clicked()
                            {
                                self.pref.pin_stack ^= true;
                                self.show_stack();
                                self.save();
                            }
                        });
                    });
                });
        }
        let scale = self.view.scale(&f, sz);
        self.view.filter = self.pref.filters[(scale >= 1.) as usize];
        if (self.inspector && !self.mat.as_ref().is_some_and(|m| m.panel_view()))
            || !self.error.is_empty()
        {
            let info = format!(
                "{:.0}%    {}",
                scale * 100.,
                if scale == 1. && self.view.aspect == 1. {
                    "Original pixels"
                } else {
                    FILTERS[self.view.filter]
                }
            );
            let mut pixel = None;
            if let Some(p) = pointer {
                let q = self.view.image_point(&f, sz, p.to_vec2() * dpi);
                if let Some(i) = self.view.source(&f, q) {
                    let (x, y) = (i % f.w as usize, i / f.w as usize);
                    let rgb = f.sample(i);
                    pixel = Some(format!(
                        "({x}, {y})   {}",
                        if matches!(
                            f.data,
                            data::Pixels::Color(_)
                                | data::Pixels::Wide(_)
                                | data::Pixels::Linear(_)
                        ) {
                            format!("{rgb:?}")
                        } else {
                            self.mat
                                .as_ref()
                                .and_then(|m| m.exact(self.shown, i))
                                .unwrap_or_else(|| rgb[0].to_string())
                        }
                    ));
                }
            }
            let screen = ctx.screen_rect().width();
            let left = if self.nav.tree || self.nav.tree_pin {
                self.pref.beside_tree(screen)
            } else {
                12.
            };
            let available = screen - left - if self.inspector { 338. } else { 36. };
            if available < 70. && self.error.is_empty() {
                return;
            }
            egui::Area::new("status".into())
                .anchor(Align2::LEFT_TOP, vec2(left, 12.))
                .interactable(false)
                .show(ctx, |ui| {
                    card(ctx).inner_margin(8).show(ui, |ui| {
                        ui.set_max_width(available.max(70.));
                        if self.error.is_empty() {
                            ui.add(egui::Label::new(Text::new(info).color(accent(ui))).truncate());
                            if let Some(pixel) = pixel {
                                ui.add(egui::Label::new(pixel).truncate());
                            }
                        } else {
                            ui.colored_label(accent(ui), &self.error);
                        }
                    });
                });
        }
    }
}
