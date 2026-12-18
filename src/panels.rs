use super::*;
use crate::{
    browser::name,
    ui::{accent, card, muted, section, tone, GOLD, MUTED},
};
use egui::{Align2, Area, Color32, Order, RichText as Text, Ui};
// Keep the file extension and acquisition suffix visible even with long UTF-8 names.
fn file_title(ui: &Ui, text: &str, width: f32) -> String {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let fits = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_owned(), font.clone(), accent(ui))
            .size()
            .x
            <= width
    };
    if fits(text) {
        return text.to_owned();
    }
    let chars: Vec<_> = text.chars().collect();
    let shortened = |n: usize| {
        let right = n.div_ceil(2);
        chars[..n - right]
            .iter()
            .chain([&'…'])
            .chain(&chars[chars.len() - right..])
            .collect::<String>()
    };
    let mut lo = 0;
    let mut hi = chars.len();
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        if fits(&shortened(mid)) {
            lo = mid
        } else {
            hi = mid
        }
    }
    shortened(lo)
}
impl App {
    fn fonts(&mut self, ctx: &egui::Context) {
        if self.tools.supported_font {
            return;
        }
        self.tools.supported_font = true;
        let mut fonts = egui::FontDefinitions::default();
        for path in [
            "C:/Windows/Fonts/malgun.ttf",
            "/System/Library/Fonts/AppleSDGothicNeo.ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        ] {
            if let Ok(bytes) = std::fs::read(path) {
                fonts
                    .font_data
                    .insert("cjk".into(), egui::FontData::from_owned(bytes).into());
                fonts
                    .families
                    .get_mut(&egui::FontFamily::Proportional)
                    .unwrap()
                    .push("cjk".into());
                ctx.set_fonts(fonts);
                break;
            }
        }
    }
    fn array_settings(&mut self, ui: &mut Ui) {
        section(ui, "IMAGE / MATRIX");
        let rule = &mut self.pref.array_view;
        let before = *rule;
        ui.checkbox(
            &mut rule.automatic,
            "Automatically choose a view by array size",
        );
        ui.add_space(6.);
        if rule.automatic {
            ui.horizontal_wrapped(|ui| {
                ui.label("Use Matrix when rows or columns ≤");
                ui.add(
                    egui::DragValue::new(&mut rule.threshold)
                        .range(1..=u32::MAX as usize)
                        .speed(0.2),
                );
                if ui.small_button("Reset").clicked() {
                    rule.threshold = prefs::ArrayView::default().threshold;
                }
            });
            ui.colored_label(
                muted(ui),
                "Larger planes open in Image. Only the two displayed axes count.",
            );
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.label("Default view");
                ui.selectable_value(&mut rule.default_matrix, false, "Image");
                ui.selectable_value(&mut rule.default_matrix, true, "Matrix");
            });
        }
        ui.add_space(8.);
        ui.separator();
        ui.label("Choosing a view manually overrides this setting for the current file.");
        if let Some(m) = self.mat.as_mut().filter(|m| m.selected.is_some()) {
            if *rule != before {
                m.refresh_view(*rule, false);
            }
            section(ui, "CURRENT ARRAY");
            let sel = m.selected.as_ref().unwrap();
            let node = &m.doc.nodes[sel.id];
            let (rows, cols) = sel.size(node);
            let mode = if let Some(p) = &m.plot {
                if p.scatter {
                    "Scatter"
                } else {
                    "Line"
                }
            } else if m.matrix {
                "Matrix"
            } else {
                "Image"
            };
            let source = if m.manual_view() {
                "manual"
            } else if rule.automatic {
                "automatic"
            } else {
                "default"
            };
            ui.horizontal_wrapped(|ui| {
                ui.label(Text::new(&node.name).color(accent(ui)).strong());
                ui.label(format!("{rows} × {cols}    ·    {mode} ({source})"));
            });
            if m.manual_view() && ui.button("Apply settings to this file").clicked() {
                m.refresh_view(*rule, true);
            }
        }
    }
    fn favorites(&mut self, ui: &mut Ui, dir: &std::path::Path, height: f32) {
        // Resolve Windows known folders only when the tree is actually used.
        let favorites = self.pref.favorites.get_or_insert_with(|| {
            directories::UserDirs::new()
                .map(|u| {
                    [
                        ("Home", Some(u.home_dir())),
                        ("Pictures", u.picture_dir()),
                        ("Desktop", u.desktop_dir()),
                    ]
                    .into_iter()
                    .filter_map(|(label, p)| p.map(|dir| (label.to_owned(), dir.to_owned())))
                    .collect()
                })
                .unwrap_or_default()
        });
        let mut changed = false;
        let mut open = None;
        let mut action = None;
        egui::CollapsingHeader::new("Favorites")
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let can_add =
                        !dir.as_os_str().is_empty() && !favorites.iter().any(|(_, p)| p == dir);
                    if ui
                        .add_enabled(can_add, egui::Button::new("+ Current"))
                        .clicked()
                    {
                        favorites.push((browser::name(dir).into_owned(), dir.to_owned()));
                        changed = true;
                    }
                    if ui
                        .button(if self.tools.edit_favorites {
                            "Done"
                        } else {
                            "Edit"
                        })
                        .clicked()
                    {
                        self.tools.edit_favorites ^= true;
                        changed = true;
                    }
                });
                let n = favorites.len();
                egui::ScrollArea::vertical()
                    .id_salt("favorites-list")
                    .max_height((height * 0.28).min(155.))
                    .show(ui, |ui| {
                        for (i, (label, path)) in favorites.iter_mut().enumerate() {
                            ui.horizontal(|ui| {
                                if self.tools.edit_favorites {
                                    let r = ui
                                        .add(
                                            egui::TextEdit::singleline(label).desired_width(
                                                (ui.available_width() - 100.).max(40.),
                                            ),
                                        )
                                        .on_hover_text(path.display().to_string());
                                    if r.lost_focus() {
                                        changed = true;
                                    }
                                    for (text, index) in [
                                        ("↑", i.checked_sub(1)),
                                        ("↓", (i + 1 < n).then_some(i + 1)),
                                        ("×", Some(i)),
                                    ] {
                                        if ui
                                            .add_enabled(index.is_some(), egui::Button::new(text))
                                            .clicked()
                                        {
                                            action = Some((i, index.unwrap()));
                                        }
                                    }
                                } else {
                                    let title = if label.trim().is_empty() {
                                        browser::name(path).into_owned()
                                    } else {
                                        label.clone()
                                    };
                                    if ui
                                        .add(
                                            egui::Label::new(title)
                                                .truncate()
                                                .sense(egui::Sense::click()),
                                        )
                                        .on_hover_text(path.display().to_string())
                                        .clicked()
                                    {
                                        open = Some(path.clone());
                                    }
                                }
                            });
                        }
                    });
            });
        if let Some((i, j)) = action {
            if i == j {
                favorites.remove(i);
            } else {
                favorites.swap(i, j);
            }
            changed = true;
        }
        if changed {
            self.save();
        }
        if let Some(path) = open {
            self.folder(path);
        }
    }

    pub fn panels(&mut self, ctx: &egui::Context) {
        let size = ctx.screen_rect().size();
        let pointer = ctx.pointer_hover_pos();
        let grip_id = egui::Id::new("folders-width");
        let resizing = ctx.is_being_dragged(grip_id) || ctx.drag_stopped_id() == Some(grip_id);
        if let Some(p) = pointer {
            if p.x < 8. && !ctx.is_using_pointer() {
                self.nav.tree = true;
            } else if p.x > self.pref.beside_tree(size.x) + 3. && !resizing {
                self.nav.browse_strip = false;
                self.nav.tree = false
            }
            if p.y > size.y - 10. && !ctx.is_using_pointer() {
                self.nav.strip = true;
            } else if p.y < size.y - self.pref.thumb - 70. {
                self.nav.strip = self.nav.browse_strip
            }
        }
        let tree = self.nav.tree || self.nav.tree_pin;
        let strip = (self.nav.strip || self.nav.pinned) && !self.nav.files.is_empty();
        if !strip && !self.nav.last.is_empty() {
            self.nav
                .visible(vec![], self.proxy.clone(), self.pref.background)
        }
        if tree || strip || self.inspector {
            self.fonts(ctx);
        }
        if tree && !self.tools.settings && !self.tools.help {
            Area::new("folders".into())
                .anchor(Align2::LEFT_TOP, vec2(8., 8.))
                .order(Order::Foreground)
                .show(ctx, |ui| {
                    let panel = card(ctx).inner_margin(12).show(ui, |ui| {
                        ui.set_width(self.pref.folder_width(size.x));
                        ui.horizontal(|ui| {
                            ui.label(Text::new("Folders").size(18.).strong());
                            if ui.selectable_label(self.nav.tree_pin, "Pin").clicked() {
                                self.nav.tree_pin ^= true
                            }
                            if ui.button("Browse…").clicked() {
                                self.pick_folder()
                            }
                        });
                        ui.separator();
                        let dir = self.nav.folder.clone();
                        let height = (size.y
                            - if strip {
                                self.pref.thumb * 0.72 + 207.
                            } else {
                                147.
                            })
                        .max(80.);
                        let before = ui.cursor().top();
                        self.favorites(ui, &dir, height);
                        let height = height - (ui.cursor().top() - before) + 22.;
                        if self.nav.loading.contains_key(&dir) {
                            ui.label(Text::new("Loading…").color(muted(ui)));
                        } else if !self.nav.notice.is_empty() {
                            ui.add(
                                egui::Label::new(Text::new(&self.nav.notice).color(accent(ui)))
                                    .truncate(),
                            )
                            .on_hover_text(&self.nav.notice);
                        } else {
                            ui.label(
                                Text::new(format!(
                                    "Folders  {}    ·    Images  {}",
                                    self.nav.children.get(&dir).map_or(0, Vec::len),
                                    self.nav.files.len()
                                ))
                                .color(muted(ui)),
                            );
                        }
                        if let Some((p, select)) =
                            Self::tree_rows(&mut self.nav, ui, (height - 34.).max(60.))
                        {
                            if select {
                                self.folder(p)
                            } else {
                                self.nav.toggle(p, self.proxy.clone())
                            }
                        }
                    });
                    let rect = panel.response.rect;
                    let grip = egui::Rect::from_center_size(
                        rect.right_center() - vec2(6., 0.),
                        vec2(11., rect.height() - 20.),
                    );
                    let handle = ui
                        .interact(grip, grip_id, egui::Sense::click_and_drag())
                        .on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
                    let color = if handle.hovered() || handle.dragged() {
                        accent(ui)
                    } else {
                        muted(ui).gamma_multiply(0.55)
                    };
                    ui.painter().vline(
                        grip.center().x,
                        grip.center().y - 18. ..=grip.center().y + 18.,
                        (2.5, color),
                    );
                    if handle.dragged() {
                        self.pref.tree_width = (self.pref.folder_width(size.x)
                            + handle.drag_delta().x)
                            .clamp(220., (size.x - 70.).max(220.));
                        ctx.request_repaint();
                    }
                    if handle.double_clicked() {
                        self.pref.tree_width = prefs::Prefs::default().tree_width;
                    }
                    if handle.drag_stopped() || handle.double_clicked() {
                        self.save();
                    }
                });
        }
        if strip && !self.tools.settings && !self.tools.help {
            let step = self.pref.thumb;
            let n = self.nav.files.len();
            let slots = (((size.x - 30.) / step) as usize).clamp(1, 36).min(n);
            if pointer.is_some_and(|p| p.y > size.y - step - 35.) {
                let wheel = ctx.input(|i| i.raw_scroll_delta.y + i.raw_scroll_delta.x);
                if wheel != 0. {
                    self.nav.first =
                        self.nav
                            .first
                            .saturating_add_signed(if wheel > 0. { -1 } else { 1 });
                }
            }
            self.nav.first = self.nav.first.min(n - slots);
            let start = self.nav.first;
            let files = self.nav.files[start..start + slots].to_vec();
            self.nav
                .visible(files.clone(), self.proxy.clone(), self.pref.background);
            Area::new("strip".into())
                .order(Order::Foreground)
                .anchor(Align2::CENTER_BOTTOM, vec2(0., -7.))
                .show(ctx, |ui| {
                    card(ctx).inner_margin(9).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.;
                            for (i, p) in files.iter().enumerate() {
                                let active = *p == self.file;
                                let (rect, response) = ui.allocate_exact_size(
                                    vec2(step, step * 0.72 + 25.),
                                    egui::Sense::click(),
                                );
                                let r = rect.shrink(2.);
                                let paint = ui.painter_at(r);
                                paint.rect_filled(
                                    r,
                                    6.,
                                    if active {
                                        GOLD
                                    } else if response.hovered() {
                                        MUTED
                                    } else {
                                        tone(
                                            ui,
                                            Color32::from_rgb(36, 48, 66),
                                            Color32::from_rgb(224, 234, 246),
                                        )
                                    },
                                );
                                let mut image = r.shrink(3.);
                                image.max.y -= 21.;
                                paint.rect_filled(image, 4., Color32::from_rgb(13, 18, 26));
                                if let Some(Some((tex, stacked))) = self.nav.thumbs.get(p) {
                                    let d = tex.size_vec2();
                                    let shift = if *stacked { vec2(8., 8.) } else { Vec2::ZERO };
                                    let fit = ((image.width() - shift.x) / d.x)
                                        .min((image.height() - shift.y) / d.y);
                                    let front = egui::Rect::from_center_size(
                                        image.center() + vec2(-shift.x, shift.y) * 0.5,
                                        d * fit,
                                    );
                                    if *stacked {
                                        for offset in [8., 4., 0.] {
                                            let r = front.translate(vec2(offset, -offset));
                                            paint.rect_filled(
                                                r.expand(1.),
                                                1.,
                                                Color32::from_gray(195),
                                            );
                                            if offset > 0. {
                                                paint.image(
                                                    tex.id(),
                                                    r,
                                                    egui::Rect::from_min_max(
                                                        egui::Pos2::ZERO,
                                                        egui::pos2(1., 1.),
                                                    ),
                                                    Color32::from_gray(165),
                                                );
                                            }
                                        }
                                    }
                                    paint.image(
                                        tex.id(),
                                        front,
                                        egui::Rect::from_min_max(
                                            egui::Pos2::ZERO,
                                            egui::pos2(1., 1.),
                                        ),
                                        Color32::WHITE,
                                    );
                                } else {
                                    paint.text(
                                        image.center(),
                                        Align2::CENTER_CENTER,
                                        if self.nav.thumbs.contains_key(p) {
                                            "!"
                                        } else {
                                            "…"
                                        },
                                        egui::FontId::proportional(16.),
                                        MUTED,
                                    );
                                }
                                paint.text(
                                    r.left_bottom() + vec2(6., -12.),
                                    Align2::LEFT_CENTER,
                                    file_title(
                                        ui,
                                        &format!("{}   {}", start + i + 1, name(p)),
                                        r.width() - 12.,
                                    ),
                                    egui::FontId::proportional(11.),
                                    if active || (response.hovered() == ui.visuals().dark_mode) {
                                        Color32::BLACK
                                    } else {
                                        Color32::WHITE
                                    },
                                );
                                if response.on_hover_text(name(p)).clicked() {
                                    self.open(p.clone())
                                }
                            }
                        });
                    });
                });
        }
        if self.tools.settings {
            let mut open = true;
            egui::Window::new("IVA View   /   Settings")
                .open(&mut open)
                .frame(card(ctx).inner_margin(12))
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .vscroll(true)
                .max_height((ctx.screen_rect().height() - 100.).max(140.))
                .collapsible(false)
                .resizable(false)
                .default_width(400.)
                .show(ctx, |ui| {
                    ui.set_width((ctx.screen_rect().width() - 70.).clamp(280., 400.));
                    ui.horizontal_wrapped(|ui| {
                        for (i, label) in [
                            (0, "General"),
                            (4, "Arrays"),
                            (1, "Key mapping"),
                            #[cfg(windows)]
                            (3, "File types"),
                            (2, "About"),
                        ] {
                            ui.selectable_value(&mut self.tools.settings_tab, i, label);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Done").clicked() {
                                self.tools.settings = false;
                            }
                        });
                    });
                    ui.separator();
                    ui.add_space(5.);
                    match self.tools.settings_tab {
                        4 => self.array_settings(ui),
                        1 => self.pref.input.editor(ui),
                        #[cfg(windows)]
                        3 => self
                            .tools
                            .associations
                            .get_or_insert_with(crate::associations::Panel::load)
                            .show(ui),
                        2 => {
                            ui.add_space(10.);
                            ui.label(Text::new("IVA View").size(24.).color(accent(ui)).strong());
                            ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
                            self.tools.update.show(ui, &self.proxy);
                            section(ui, "CREATED BY");
                            ui.label(Text::new("GPT 6.3 Astra & YG Kang").size(17.));
                            section(ui, "LAB WEBSITE");
                            ui.hyperlink_to("iilab.io", "https://iilab.io/")
                                .on_hover_text(
                                    "Imaging Intelligence Laboratory · Seoul National University",
                                );
                            section(ui, "DIAGNOSTICS");
                            let mut enabled = diagnostics::enabled();
                            if ui
                                .checkbox(&mut enabled, "Record local logs on next launch")
                                .changed()
                            {
                                if let Err(e) = diagnostics::set_enabled(enabled) {
                                    self.flash(e.to_string());
                                }
                            }
                            if ui.button("Open local logs").clicked() {
                                diagnostics::reveal();
                            }
                            ui.small("Last 10 sessions · up to 14 days · stored locally");
                            ui.add_space(12.);
                        }
                        _ => {
                            use prefs::Theme;
                            let previous = self.pref.theme;
                            ui.horizontal_wrapped(|ui| {
                                ui.label(Text::new("THEME").color(muted(ui)).size(11.).strong());
                                ui.add_space(8.);
                                for (value, name) in [
                                    (Theme::Dark, "Dark"),
                                    (Theme::Light, "Light"),
                                    (Theme::System, "Follow system"),
                                ] {
                                    ui.selectable_value(&mut self.pref.theme, value, name);
                                }
                            });
                            if previous != self.pref.theme {
                                self.pref.theme.apply(ctx);
                                ctx.request_repaint();
                            }
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Transparency background");
                                egui::ComboBox::from_id_salt("alpha-bg")
                                    .width(132.)
                                    .selected_text(
                                        prefs::Background::OPTIONS[self.pref.background as usize].1,
                                    )
                                    .show_ui(ui, |ui| {
                                        for (value, label) in prefs::Background::OPTIONS {
                                            ui.selectable_value(
                                                &mut self.pref.background,
                                                value,
                                                label,
                                            );
                                        }
                                    });
                            });
                            section(ui, "VIEWER");
                            ui.checkbox(&mut self.pref.osd, "Show file info briefly on open");
                            ui.checkbox(
                                &mut self.pref.remember,
                                "Remember window size and position",
                            );
                            ui.add(
                                egui::Slider::new(&mut self.pref.seconds, 1..=60)
                                    .text("Slideshow (s)"),
                            );
                            ui.add(
                                egui::Slider::new(&mut self.pref.thumb, 72.0..=180.)
                                    .integer()
                                    .text("Thumbnail size"),
                            );
                            ui.add(
                                egui::Slider::new(&mut self.pref.cache, 16..=512)
                                    .text("Stack MiB · next file"),
                            );
                            section(ui, "RESAMPLING");
                            self.filters(ui);
                            #[cfg(windows)]
                            {
                                section(ui, "WINDOWS EXPLORER");
                                let mut enabled = crate::shell::enabled();
                                if ui
                                    .checkbox(&mut enabled, "Auto contrast for TIFF thumbnails")
                                    .changed()
                                {
                                    if let Err(e) = crate::shell::toggle(enabled) {
                                        self.flash(e.to_string())
                                    }
                                }
                                ui.small("Windows Explorer · requires IVAThumb.dll");
                            }
                            if let Some(g) = &self.gpu {
                                ui.add_space(6.);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        Text::new("RENDERER").size(11.).color(muted(ui)).strong(),
                                    );
                                    ui.add(
                                        egui::Label::new(Text::new(&g.adapter).small()).truncate(),
                                    )
                                    .on_hover_text(&g.adapter);
                                });
                            }
                        }
                    }
                });
            if !open || !self.tools.settings {
                self.tools.settings = false;
                self.save()
            }
        }
        #[cfg(windows)]
        if !self.tools.settings {
            self.tools.associations = None;
        }
        if self.tools.help {
            egui::Window::new("IVA View   /   Shortcuts")
                .open(&mut self.tools.help)
                .frame(card(ctx))
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .vscroll(true)
                .show(ctx, |ui| {
                    self.pref.input.help(ui);
                    ui.separator();
                    for (keys, desc) in [
                        ("Ctrl+Home, End", "First / last file"),
                        ("Space   /   F5", "Play stack · slideshow"),
                        ("Drag", "Pan"),
                        ("F   /   1   /   F11", "Fit · 100% · fullscreen"),
                        ("Tab   /   T", "Inspector · thumbnails"),
                        (
                            "A   /   R   /   C   /   S",
                            "Auto · full · palette · clipping",
                        ),
                        ("Z   /   D   /   Shift+A", "Lock view · range · auto"),
                        ("B   /   Hold V", "Store · show reference A"),
                        (
                            "[   ]   /   H   /   Shift+H",
                            "Rotate · mirror X · mirror Y",
                        ),
                        ("Ctrl+C   /   Ctrl+Shift+C", "Copy image · path"),
                        ("Ctrl+Enter   /   Ctrl+E", "Analysis · reveal file"),
                        ("Ctrl+,   /   Ctrl+T", "Settings · always on top"),
                        ("Shift+F10   /   Esc", "Menu · dismiss"),
                    ] {
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [166., 20.],
                                egui::Label::new(Text::new(keys).color(accent(ui))),
                            );
                            ui.label(desc);
                        });
                    }
                });
        }
        if self.tools.until.is_some()
            || (self.tools.osd.is_some()
                && self.mat.is_none()
                && !tree
                && !self.inspector
                && !self.tools.settings)
            || self.tools.show
            || self.tools.hold
        {
            let mut details = None;
            let text = if self.tools.hold || self.tools.show {
                "Reference A".to_owned()
            } else if self.tools.until.is_some() {
                self.tools.message.clone()
            } else if let Some(f) = &self.frame {
                details = Some(format!(
                    "{} × {}    ·    {}    ·    {} / {}",
                    f.w,
                    f.h,
                    f.label(),
                    self.nav.index.unwrap_or(0) + 1,
                    self.nav.files.len().max(1)
                ));
                name(&self.file).into_owned()
            } else {
                return;
            };
            if text.chars().any(|c| c as u32 > 255) {
                self.fonts(ctx)
            }
            Area::new("osd".into())
                .order(Order::Tooltip)
                .anchor(
                    if details.is_some() {
                        Align2::LEFT_TOP
                    } else {
                        Align2::CENTER_TOP
                    },
                    vec2(if details.is_some() { 12. } else { 0. }, 12.),
                )
                .interactable(false)
                .show(ctx, |ui| {
                    card(ctx).inner_margin(8).show(ui, |ui| {
                        let width = (size.x - 50.).clamp(60., 560.);
                        ui.set_max_width(width);
                        if let Some(detail) = details {
                            let title = file_title(ui, &text, width - 2.);
                            ui.add(egui::Label::new(Text::new(title).color(accent(ui))).truncate());
                            ui.add(
                                egui::Label::new(Text::new(detail).color(muted(ui)).size(12.))
                                    .truncate(),
                            );
                        } else {
                            ui.colored_label(accent(ui), text);
                        }
                    });
                });
        }
    }
    pub(crate) fn tree_rows(
        nav: &mut browser::Browser,
        ui: &mut Ui,
        height: f32,
    ) -> Option<(PathBuf, bool)> {
        nav.build_rows();
        ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
        let mut area = egui::ScrollArea::both()
            .id_salt("folder-tree")
            .max_height(height)
            .auto_shrink([false, false]);
        let row = 23.;
        if std::mem::take(&mut nav.reveal_selection) {
            if let Some(index) = nav.rows.iter().position(|(_, p)| *p == nav.folder) {
                let pitch = row + ui.spacing().item_spacing.y;
                let pos = index as f32 * pitch;
                let top = egui::scroll_area::State::load(
                    ui.ctx(),
                    ui.make_persistent_id(egui::Id::new("folder-tree")),
                )
                .map_or(0., |s| s.offset.y);
                let below = nav.children.get(&nav.folder).map_or(0, |v| v.len().min(2));
                if pos < top
                    || pos + pitch * (1 + below) as f32
                        > top + height - ui.spacing().scroll.bar_width - 4.
                {
                    area = area.vertical_scroll_offset((pos - height * 0.3).max(0.));
                }
            }
        }
        let mut select = None;
        let mut toggle = None;
        area.show_rows(ui, row, nav.rows.len(), |ui, range| {
            // Keep the widest visible name until the tree changes. No full-tree layout on scroll.
            let font = egui::TextStyle::Button.resolve(ui.style());
            let spacing = ui.spacing().item_spacing.x;
            let padding = ui.spacing().button_padding.x;
            for i in range.clone() {
                let (depth, p) = &nav.rows[i];
                let text = ui.painter().layout_no_wrap(
                    name(p).into_owned(),
                    font.clone(),
                    ui.visuals().text_color(),
                );
                nav.row_width = nav.row_width.max(
                    *depth as f32 * 9. + 22. + spacing + 2. * padding + text.size().x.ceil() + 3.,
                );
            }
            ui.set_min_width(nav.row_width);
            for i in range {
                let (depth, p) = &nav.rows[i];
                let expanded = nav.expanded.contains(p) && nav.children.contains_key(p);
                let selected = *p == nav.folder;
                ui.push_id(p, |ui| {
                    ui.allocate_ui_with_layout(
                        vec2(ui.available_width(), row),
                        egui::Layout::left_to_right(egui::Align::Center)
                            .with_main_align(egui::Align::Min),
                        |ui| {
                            ui.add_space(*depth as f32 * 9.);
                            let loading = nav.loading.contains_key(p);
                            let mark = if loading {
                                "…"
                            } else if expanded {
                                "−"
                            } else {
                                "+"
                            };
                            let leaf = nav.children.get(p).is_some_and(Vec::is_empty) && !loading;
                            if ui
                                .add_enabled(
                                    !leaf,
                                    egui::Button::new(if leaf { "·" } else { mark })
                                        .min_size(vec2(22., row)),
                                )
                                .clicked()
                            {
                                toggle = Some(p.clone());
                            }
                            let width = ui.available_width();
                            if ui
                                .add(
                                    egui::Button::new(name(p).into_owned())
                                        .selected(selected)
                                        .min_size(vec2(width, row))
                                        .wrap_mode(egui::TextWrapMode::Extend),
                                )
                                .on_hover_text(p.to_string_lossy())
                                .clicked()
                            {
                                select = Some(p.clone());
                            }
                        },
                    )
                });
            }
        });
        select
            .map(|p| (p, true))
            .or_else(|| toggle.map(|p| (p, false)))
    }

    pub fn histogram(&mut self, ui: &mut Ui, f: &Arc<Frame>) {
        if self
            .tools
            .histogram
            .as_ref()
            .is_none_or(|(prev, _)| prev.as_ptr() != Arc::as_ptr(f))
        {
            let bins: [u32; 128] = std::array::from_fn({
                let hist = f.histogram(128, 180000);
                move |i| hist[i] as u32
            });
            self.tools.histogram = Some((Arc::downgrade(f), bins));
            let bytes = std::fs::metadata(&self.file)
                .map(|m| m.len())
                .unwrap_or_default();
            self.tools.metadata = format!(
                "{:.2} MiB   ·   {} planes",
                bytes as f64 / 1048576.,
                self.count
            );
        }
        let bins = &self.tools.histogram.as_ref().unwrap().1;
        let max = (*bins.iter().max().unwrap()).max(1) as f32;
        let (rect, r) = ui.allocate_exact_size(vec2(254., 60.), egui::Sense::click_and_drag());
        let paint = ui.painter_at(rect);
        paint.rect_filled(rect, 4., Color32::from_rgb(12, 18, 29));
        for (i, n) in bins.iter().enumerate() {
            let a = rect.left_bottom() + vec2((i as f32 + 0.5) * rect.width() / 128., 0.);
            paint.line_segment(
                [a, a - vec2(0., (*n as f32 / max).sqrt() * 56.)],
                (1.8, MUTED),
            );
        }
        let [lo, hi] = f.bounds;
        for v in self.view.range {
            let x = rect.left() + rect.width() * (v - lo) / (hi - lo);
            paint.vline(x, rect.y_range(), (1.5, GOLD));
        }
        if let Some(p) = r.interact_pointer_pos() {
            let value = |x: f32| lo + ((x - rect.left()) / rect.width()).clamp(0., 1.) * (hi - lo);
            let a = value(p.x);
            let b = value(ui.input(|i| i.pointer.press_origin().unwrap_or(p)).x);
            if a != b {
                self.view.range = [a.min(b), a.max(b)];
                self.tools.auto = false;
            }
        }
        ui.add(
            egui::Label::new(
                Text::new(file_title(ui, &name(&self.file), ui.available_width() - 4.)).size(12.),
            )
            .truncate(),
        )
        .on_hover_text(self.file.to_string_lossy());
        ui.small(&self.tools.metadata);
    }
}

#[test]
fn long_file_title_keeps_both_ends() {
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            assert_eq!(file_title(ui, "short.tif", 160.), "short.tif");
            let title = file_title(ui, &format!("ROI_{}_123.ome.tif", "위상".repeat(50)), 175.);
            assert!(
                title.starts_with("ROI_") && title.contains('…') && title.ends_with(".ome.tif")
            );
        });
    });
}
