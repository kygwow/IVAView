use super::*;
use crate::view::FILTERS;
use egui::{Key, Ui};

// A combo box inside a context submenu competes with the parent popup.
// Keep the choices in the same popup and give each column its own widget IDs.
pub(crate) fn resize_menu(ui: &mut Ui, filters: &mut [usize; 2], scale: f32) -> bool {
    let mut changed = false;
    ui.menu_button("Resize / Resampling", |ui| {
        ui.horizontal_top(|ui| {
            for (i, label) in ["Reduce", "Enlarge"].iter().enumerate() {
                if i == 1 {
                    // A vertical separator expands to the previous popup height on every repaint.
                    ui.add_space(6.);
                }
                ui.push_id(i, |ui| {
                    ui.vertical(|ui| {
                        ui.set_min_width(112.);
                        let active = if i == 0 { scale < 1. } else { scale > 1. };
                        let title = egui::RichText::new(*label).strong();
                        ui.label(if active {
                            title.color(crate::ui::accent(ui))
                        } else {
                            title
                        });
                        for (index, name) in FILTERS.iter().enumerate() {
                            if ui.radio_value(&mut filters[i], index, *name).clicked() {
                                changed = true;
                                ui.close_menu();
                            }
                        }
                    });
                });
            }
        });
        ui.separator();
        ui.small(if scale == 1. {
            "100%   ·   Original pixels"
        } else {
            "Gold marks the current zoom direction"
        });
    });
    changed
}
impl App {
    fn capture(&mut self) {
        if let Some(f) = &self.frame {
            self.tools.reference = Some((f.clone(), self.view.clone()));
            self.flash("Reference A stored   ·   Hold V to compare")
        }
    }
    fn lock_range(&mut self) {
        self.view.lock = !self.view.lock;
        self.tools.auto = false;
    }
    fn auto_lock(&mut self, f: &Frame) {
        self.tools.auto = !self.tools.auto;
        self.view.lock = false;
        if self.tools.auto {
            self.view.range = f.auto;
        }
    }
    pub(crate) fn copy(&mut self, ctx: &egui::Context, path: bool) {
        if path {
            ctx.copy_text(self.file.to_string_lossy().into());
            self.flash("Path copied")
        } else if let Some(m) = self.mat.as_ref().filter(|m| m.matrix) {
            let Some(f) = self.frame.as_ref() else { return };
            let Some(range) = m.selection(self.tools.point, f.w as usize, f.h as usize) else {
                self.flash("Select cells to copy");
                return;
            };
            match range.tsv(f.w as usize, |i| m.exact(self.shown, i)) {
                Ok(value) => {
                    ctx.copy_text(value);
                    self.flash(format!("Copied {} × {}", range.height(), range.width()));
                }
                Err(e) => self.flash(e),
            }
        } else if let Some(f) = &self.frame {
            if self.view.copy_image(f, ctx) {
                self.flash("Image copied")
            } else {
                self.flash("Clipboard limit: 64 MP")
            }
        }
    }
    pub fn keys(&mut self, ctx: &egui::Context, f: &Frame, sz: Vec2) {
        let k = |key| ctx.input(|i| i.key_pressed(key));
        let m = ctx.input(|i| i.modifiers);
        self.tools.hold =
            ctx.input(|i| i.key_down(Key::V)) && !m.command && self.tools.reference.is_some();
        if m.command {
            if k(Key::A) && self.mat.as_ref().is_some_and(|m| m.matrix) {
                self.select_matrix(f);
            }
            if k(Key::Home) {
                self.next_file(isize::MIN)
            }
            if k(Key::End) {
                self.next_file(isize::MAX)
            }
            if k(Key::Enter) {
                self.analyze()
            }
            if k(Key::E) {
                self.reveal()
            }
            if k(Key::T) {
                self.topmost()
            }
            if k(Key::C) || ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))) {
                self.copy(ctx, m.shift)
            }
            return;
        }
        self.mapped_keys(ctx);
        if k(Key::Home) {
            self.seek(0)
        }
        if k(Key::End) {
            self.seek(self.count - 1)
        }
        if k(Key::F) {
            self.view.fit()
        }
        if k(Key::Num1) {
            self.view.zoom /= self.view.scale(f, sz);
            self.view.pan = Vec2::ZERO
        }
        if k(Key::A) {
            if m.shift {
                self.auto_lock(f)
            } else {
                self.view.range = f.auto;
            }
        }
        if k(Key::R) {
            self.view.range = f.bounds;
            self.tools.auto = false
        }
        if k(Key::C) {
            self.view.palette = (self.view.palette + 1) % 5
        }
        if k(Key::Space) && self.count > 1 {
            self.toggle_play()
        }
        if k(Key::T) {
            self.nav.pinned = !self.nav.pinned;
            self.nav.strip = self.nav.pinned
        }
        if k(Key::Z) {
            self.tools.lock_view = !self.tools.lock_view
        }
        if k(Key::D) {
            self.lock_range()
        }
        if k(Key::B) {
            self.capture()
        }
        if k(Key::S) {
            self.view.clipping = !self.view.clipping
        }
        if k(Key::OpenBracket) {
            self.view.rotate(false)
        }
        if k(Key::CloseBracket) {
            self.view.rotate(true)
        }
        if k(Key::H) {
            self.view.flip[m.shift as usize] ^= true
        }
        if k(Key::F5) {
            self.slides()
        }
        if k(Key::F11) {
            self.fullscreen()
        }
        if k(Key::F10) && m.shift {
            self.tools.menu = true
        }
        if k(Key::Delete) {
            self.recycle()
        }
    }
    pub fn filters(&mut self, ui: &mut Ui) {
        for (n, label) in ["Reduce", "Enlarge"].into_iter().enumerate() {
            egui::ComboBox::from_label(label)
                .selected_text(FILTERS[self.pref.filters[n]])
                .show_ui(ui, |ui| {
                    for (i, k) in FILTERS.iter().enumerate() {
                        if ui
                            .selectable_value(&mut self.pref.filters[n], i, *k)
                            .changed()
                        {
                            self.save();
                        }
                    }
                });
        }
    }
    pub fn menu(&mut self, ui: &mut Ui, ctx: &egui::Context, f: &Frame, sz: Vec2) {
        egui::ScrollArea::vertical()
            .max_height((ctx.screen_rect().height() - 80.).max(90.))
            .auto_shrink([true, true])
            .show(ui, |ui| self.menu_items(ui, ctx, f, sz));
    }
    fn menu_items(&mut self, ui: &mut Ui, ctx: &egui::Context, f: &Frame, sz: Vec2) {
        ui.set_min_width(202.);
        ui.spacing_mut().item_spacing.y = 3.;
        ui.spacing_mut().button_padding.y = 2.;
        macro_rules! item {
            ($ui:ident,$text:expr,$act:expr) => {
                item!($ui, $text, "", $act)
            };
            ($ui:ident,$text:expr,$key:literal,$act:expr) => {
                if $ui
                    .add(
                        egui::Button::new($text)
                            .shortcut_text(if cfg!(target_os = "macos") {
                                std::borrow::Cow::Owned($key.replace("Ctrl+", "⌘"))
                            } else {
                                std::borrow::Cow::Borrowed($key)
                            })
                            .min_size(vec2(202., 22.)),
                    )
                    .clicked()
                {
                    $ui.close_menu();
                    self.tools.menu = false;
                    $act;
                }
            };
        }
        if self.mat.is_some() {
            item!(ui, "Array workspace", "M", self.toggle_workspace());
        }
        item!(ui, "Edit & save PNG…", self.start_edit());
        item!(ui, "IVA Analysis", "Ctrl+Enter", self.analyze());
        ui.separator();
        item!(ui, "Pin Display", "Tab", self.inspector = !self.inspector);
        item!(ui, "Full screen", "F11", self.fullscreen());
        item!(ui, "Fit to window", "F", self.view.fit());
        item!(ui, "Actual pixels", "1", {
            self.view.zoom /= self.view.scale(f, sz);
            self.view.pan = Vec2::ZERO
        });
        ui.menu_button("Transparency background", |ui| {
            for (value, label) in prefs::Background::OPTIONS {
                if ui
                    .selectable_value(&mut self.pref.background, value, label)
                    .clicked()
                {
                    self.save();
                    ui.close_menu();
                    self.tools.menu = false;
                }
            }
        });
        ui.menu_button("Brightness & color", |ui| {
            item!(ui, "Auto contrast", "A", self.view.range = f.auto);
            item!(ui, "Full range", "R", {
                self.view.range = f.bounds;
                self.tools.auto = false
            });
            for bits in [8, 10, 12, 14, 16] {
                item!(ui, format!("{bits} bit"), {
                    self.view.range = [0., ((1u32 << bits) - 1) as f32];
                    self.tools.auto = false;
                });
            }
            ui.checkbox(&mut self.view.clipping, "Highlight clipping    S");
            item!(
                ui,
                "Cycle palette",
                "C",
                self.view.palette = (self.view.palette + 1) % 5
            );
        });
        if resize_menu(ui, &mut self.pref.filters, self.view.scale(f, sz)) {
            self.tools.menu = false;
            self.save();
        }
        ui.menu_button("Compare & lock", |ui| {
            ui.checkbox(&mut self.tools.lock_view, "Lock view    Z");
            if ui
                .checkbox(&mut self.view.lock, "Lock range    D")
                .changed()
            {
                self.tools.auto = false;
            }
            if ui
                .checkbox(&mut self.tools.auto, "Auto on change    Shift+A")
                .changed()
            {
                self.view.lock = false;
                if self.tools.auto {
                    self.view.range = f.auto
                }
            }
            item!(ui, "Set reference A", "B", self.capture());
            if self.tools.reference.is_some() {
                ui.checkbox(&mut self.tools.show, "Show reference A    V");
                item!(ui, "Clear reference", {
                    self.tools.reference = None;
                    self.tools.show = false
                });
            }
        });
        ui.menu_button("Orientation", |ui| {
            item!(ui, "Rotate left", "[", self.view.rotate(false));
            item!(ui, "Rotate right", "]", self.view.rotate(true));
            ui.checkbox(&mut self.view.flip[0], "Flip horizontal    H");
            ui.checkbox(&mut self.view.flip[1], "Flip vertical    Shift+H");
        });
        ui.menu_button("File", |ui| {
            item!(ui, "Copy image", "Ctrl+C", self.copy(ctx, false));
            item!(ui, "Copy path", "Ctrl+Shift+C", self.copy(ctx, true));
            item!(ui, "Reveal file", "Ctrl+E", self.reveal());
            item!(ui, "Move to trash…", "Del", self.recycle());
            item!(ui, "Open file…", "Ctrl+O", self.choose());
            item!(ui, "Open folder…", self.pick_folder());
        });
        ui.separator();
        ui.menu_button("Workspace", |ui| {
            item!(ui, "Folder grid", "Ctrl+G", self.toggle_grid());
            ui.checkbox(&mut self.nav.tree_pin, "Folders");
            ui.checkbox(&mut self.nav.pinned, "Thumbnails    T");
            item!(
                ui,
                if self.tools.top {
                    "Disable always on top"
                } else {
                    "Always on top"
                },
                "Ctrl+T",
                self.topmost()
            );
            item!(
                ui,
                if self.tools.slides.is_some() {
                    "Stop slideshow"
                } else {
                    "Slideshow"
                },
                "F5",
                self.slides()
            );
        });
        ui.separator();
        #[cfg(windows)]
        item!(ui, "File associations…", {
            self.tools.settings_tab = 3;
            self.tools.settings = true;
        });
        item!(ui, "Settings…", "Ctrl+,", self.tools.settings = true);
        item!(ui, "Shortcuts", "F1", self.tools.help = true);
    }
    pub fn pick_folder(&mut self) {
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            self.folder(dir)
        }
    }
}
