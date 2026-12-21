use super::*;
use crate::{
    mat::{Document, Selection},
    ui::{accent, card, muted, tone},
};
use egui::{Align2, Color32, RichText, Ui};
use std::collections::HashSet;

pub struct Workspace {
    pub doc: Arc<Document>,
    pub selected: Option<Selection>,
    pub old_palette: usize,
    pub reset: bool,
    pub matrix: bool,
    pub plot: Option<plot::Plot>,
    manual_view: bool,
    pub open: bool,
    pub bounds: Option<egui::Rect>,
    pub range: Option<matrix::Range>,
    pub grid: Option<egui::Rect>,
    inspector_was_open: bool,
    visible: Vec<usize>,
    expanded: HashSet<usize>,
    bar: bool,
}
impl Workspace {
    // An explicit click, including on the active tab, takes precedence for this document.
    pub(crate) fn select_view(&mut self, matrix: bool) {
        self.plot = None;
        self.matrix = matrix;
        self.manual_view = true;
    }
    pub(crate) fn adapt_view(&mut self, size: (usize, usize), rule: prefs::ArrayView) {
        if !self.manual_view {
            self.matrix = rule.matrix(size);
        }
    }
    pub(crate) fn refresh_view(&mut self, rule: prefs::ArrayView, reset_manual: bool) {
        if reset_manual {
            self.manual_view = false;
            self.plot = None;
        }
        if let Some(s) = &self.selected {
            self.adapt_view(s.size(&self.doc.nodes[s.id]), rule);
        }
    }
    pub(crate) fn manual_view(&self) -> bool {
        self.manual_view
    }
    pub fn panel_view(&self) -> bool {
        self.matrix || self.plot.is_some()
    }
    pub fn select_plot(&mut self, scatter: bool) {
        self.select_view(false);
        self.plot = Some(plot::Plot::new(scatter));
    }
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }
    pub fn new(doc: Arc<Document>, old_palette: usize) -> Self {
        Self {
            doc,
            old_palette,
            selected: None,
            reset: false,
            matrix: false,
            plot: None,
            manual_view: false,
            open: true,
            bounds: None,
            range: None,
            grid: None,
            inspector_was_open: false,
            visible: vec![],
            expanded: Default::default(),
            bar: true,
        }
    }
    pub fn expand_for_capture(&mut self) {
        self.expanded.extend(0..self.doc.nodes.len());
        self.visible.clear();
    }
    pub fn exact(&self, page: usize, i: usize) -> Option<String> {
        if self.reset {
            return None;
        }
        let s = self.selected.as_ref()?;
        self.doc.exact(s, page, i)
    }
    fn variables(&mut self, ui: &mut Ui, height: f32) -> Option<Selection> {
        let mut choose = None;
        let doc = &self.doc;
        if self.visible.is_empty() {
            let mut max_depth = 0;
            for (id, n) in doc.nodes.iter().enumerate() {
                if n.depth > max_depth {
                    continue;
                }
                self.visible.push(id);
                max_depth = n.depth + usize::from(self.expanded.contains(&id));
            }
        }
        let visible = &self.visible;
        let mut changed = false;
        let width = ui.available_width() - 12.;
        let cols = [width * 0.31, width * 0.23, width * 0.29, width * 0.17];
        let offsets = [0., cols[0], cols[0] + cols[1], width - cols[3]];
        ui.horizontal(|ui| {
            let origin = ui.cursor().min;
            for (i, label) in ["NAME", "VALUE", "SIZE", "CLASS"].iter().enumerate() {
                ui.painter().text(
                    origin + vec2(offsets[i] + 3., 0.),
                    Align2::LEFT_TOP,
                    *label,
                    egui::FontId::proportional(10.),
                    muted(ui),
                );
            }
            ui.allocate_space(vec2(width, 14.));
        });
        egui::ScrollArea::vertical()
            .id_salt("variables")
            .max_height(height)
            .auto_shrink([false, true])
            .show_rows(ui, 21., visible.len(), |ui, range| {
                for r in range {
                    let id = visible[r];
                    let n = &doc.nodes[id];
                    let parent = doc.nodes.get(id + 1).is_some_and(|v| v.depth > n.depth);
                    let selected = self.selected.as_ref().is_some_and(|s| s.id == id);
                    let (rect, response) =
                        ui.allocate_exact_size(vec2(width, 21.), egui::Sense::click());
                    if response.double_clicked() && n.image() {
                        self.open = false;
                    }
                    if response.clicked() {
                        if parent
                            && (!n.image()
                                || response.interact_pointer_pos().is_some_and(|p| {
                                    p.x - rect.left() < 22. + n.depth.min(5) as f32 * 8.
                                }))
                        {
                            changed = true;
                            if !self.expanded.remove(&id) {
                                self.expanded.insert(id);
                            }
                        } else if n.image() {
                            choose = Some(doc.select(id));
                        }
                    }
                    let color = if selected {
                        tone(
                            ui,
                            Color32::from_rgb(43, 79, 120),
                            Color32::from_rgb(192, 220, 252),
                        )
                    } else if response.hovered() {
                        tone(
                            ui,
                            Color32::from_rgb(52, 63, 79),
                            Color32::from_rgb(213, 229, 246),
                        )
                    } else if r % 2 == 0 {
                        tone(
                            ui,
                            Color32::from_rgb(30, 42, 60),
                            Color32::from_rgb(233, 240, 249),
                        )
                    } else {
                        Color32::TRANSPARENT
                    };
                    ui.painter().rect_filled(rect, 3., color);
                    let mark = if parent {
                        if self.expanded.contains(&id) {
                            "− "
                        } else {
                            "+ "
                        }
                    } else if n.image() {
                        "› "
                    } else {
                        ""
                    };
                    let name = format!("{mark}{}", n.name);
                    let shape = n.shape();
                    let compact_shape = shape.replace(' ', "");
                    let summary = if n.complex && n.image() {
                        "complex"
                    } else {
                        n.summary.strip_suffix(" elements").unwrap_or(&n.summary)
                    };
                    for (i, value) in [name.as_str(), summary, &compact_shape, &n.class]
                        .iter()
                        .enumerate()
                    {
                        let col = egui::Rect::from_min_size(
                            rect.min + vec2(offsets[i], 0.),
                            vec2(cols[i] - 2., 21.),
                        );
                        let indent = if i == 0 {
                            n.depth.min(5) as f32 * 8.
                        } else {
                            0.
                        };
                        let tint = if selected && i == 0 {
                            accent(ui)
                        } else if i == 0 || selected || i == 1 {
                            tone(ui, Color32::WHITE, Color32::from_rgb(22, 42, 69))
                        } else {
                            muted(ui)
                        };
                        let mut job = egui::text::LayoutJob::simple_singleline(
                            value.to_string(),
                            egui::FontId::proportional(12.),
                            tint,
                        );
                        job.wrap.max_width = (col.width() - indent - 5.).max(1.);
                        job.wrap.max_rows = 1;
                        job.wrap.break_anywhere = true;
                        let galley = ui.painter().layout_job(job);
                        let pos = col.left_center() + vec2(3. + indent, -galley.size().y * 0.5);
                        ui.painter_at(col).galley(pos, galley, tint);
                    }
                    response.on_hover_text(format!(
                        "{}   ·   {}   {}\n{}",
                        n.name, shape, n.class, n.summary
                    ));
                }
            });
        if changed {
            self.visible.clear();
        }
        choose
    }
}
impl App {
    pub fn toggle_workspace(&mut self) {
        if let Some(m) = &mut self.mat {
            m.open = !m.open;
        }
    }
    pub fn switch_array(&mut self, s: Selection) {
        let Some(m) = &mut self.mat else { return };
        let node = &m.doc.nodes[s.id];
        // Reveal the initial dataset even if it is nested inside a group.
        if m.selected.is_none() && node.depth > 0 {
            let mut depth = node.depth;
            for i in (0..s.id).rev() {
                if m.doc.nodes[i].depth < depth {
                    m.expanded.insert(i);
                    depth = m.doc.nodes[i].depth;
                    if depth == 0 {
                        break;
                    }
                }
            }
            m.visible.clear();
        }
        let same_axes = m
            .selected
            .as_ref()
            .is_some_and(|old| old.id == s.id && old.order == s.order);
        self.count = s.count(node);
        if !same_axes {
            m.adapt_view(s.size(node), self.pref.array_view);
            if let Some(p) = &mut m.plot {
                *p = plot::Plot::new(p.scatter);
            }
            m.range = None;
            self.tools.point = None;
        }
        m.reset = true;
        m.selected = Some(s);
        self.sci.recent.clear();
        if !same_axes {
            self.page = 0;
            self.shown = 0;
        }
        self.playing = false;
        if !same_axes {
            self.view.fit();
            self.view.turns = 0;
            self.view.flip = [false; 2];
        }
        self.view.lock = false;
        self.tools.histogram = None;
        self.error.clear();
        self.send_plane();
        self.show_stack();
    }
    pub fn workspace(&mut self, ctx: &egui::Context) {
        let Some(m) = self.mat.as_mut() else { return };
        if ctx.input(|i| i.key_pressed(egui::Key::M) && !i.modifiers.command)
            && !ctx.wants_keyboard_input()
        {
            m.open = !m.open;
        }
        m.bounds = None;
        if self.nav.grid || (self.nav.tree && !self.nav.tree_pin) {
            return;
        }
        let size = ctx.screen_rect().size();
        if self.inspector && !m.inspector_was_open && size.x < 620. && self.frame.is_some() {
            m.open = false;
        }
        m.inspector_was_open = self.inspector;
        let mut change = None;
        let mut seek = None;
        let mut open = m.open;
        if open {
            let left = if self.nav.tree_pin {
                self.pref.beside_tree(size.x)
            } else {
                12.
            };
            // Reserve the color scale before sizing the workspace on narrow/high-DPI windows.
            let reserve = if self.inspector {
                322.
            } else if m.bar && !m.panel_view() {
                112.
            } else {
                0.
            };
            let free = size.x - left - reserve;
            let stacked = m.panel_view() && free < 560.;
            let suggested = if m.panel_view() && !stacked {
                (free * 0.39).clamp(245., 414.)
            } else {
                (free - 46.).clamp(222., 414.)
            };
            let max_w = (free
                - if m.panel_view() && !stacked {
                    250.
                } else {
                    46.
                })
            .max(222.);
            let bottom = if self.nav.strip || self.nav.pinned {
                self.pref.thumb * 0.72 + 64.
            } else {
                0.
            };
            let top = if m.panel_view() { 12. } else { 46. };
            let max_h = (size.y
                - top
                - 80.
                - bottom
                - if stacked {
                    130.
                } else if self.count > 1 {
                    52.
                } else {
                    0.
                })
            .max(108.);
            let min = vec2(245_f32.min(max_w), 176_f32.min(max_h));
            let max = vec2(max_w, max_h);
            let dims = vec2(
                self.pref.array_size[0].unwrap_or(suggested),
                self.pref.array_size[1].unwrap_or(if stacked {
                    size.y * 0.27 + 10.
                } else {
                    size.y - 168.
                }),
            )
            .clamp(min, max);
            let width = dims.x;
            let mut save_size = false;
            let window = egui::Window::new("Array workspace")
                .id(egui::Id::new(("mat-workspace", m.panel_view())))
                .open(&mut open)
                .default_pos(egui::pos2(left, 46.));
            let window = if m.panel_view() {
                window.fixed_pos(egui::pos2(left, 12.))
            } else {
                window
            };
            let result = window
                .collapsible(false)
                .resizable(false)
                .frame(card(ctx).inner_margin(11))
                .show(ctx, |ui| {
                    ui.set_width(width);
                    ui.set_height(dims.y);
                    let body = egui::Rect::from_min_size(ui.cursor().min, dims);
                    if m.selected.is_some() {
                        view_picker(ui, m, width);
                        ui.add_space(5.);
                    }
                    let body_height = (body.bottom() - ui.cursor().top()).max(40.);
                    egui::ScrollArea::vertical()
                        .id_salt("mat-body")
                        .max_height(body_height)
                        .min_scrolled_height(35.)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(width);
                            if !self.error.is_empty() {
                                ui.colored_label(accent(ui), &self.error);
                            }
                            // Reserve space for component and axis controls before scrolling the list.
                            let rank = m.selected.as_ref().map_or(2, |s| s.order.len());
                            let complex = m
                                .selected
                                .as_ref()
                                .is_some_and(|s| m.doc.nodes[s.id].complex);
                            let reserve = 112.
                                + if m.panel_view() { 0. } else { 30. }
                                + if complex { 28. } else { 0. }
                                + rank.saturating_sub(2) as f32 * 27.
                                + if rank > 3 { 26. } else { 0. };
                            let pitch = 21. + ui.spacing().item_spacing.y;
                            let list_height = ((body_height - reserve) / pitch).floor().max(3.)
                                * pitch
                                - ui.spacing().item_spacing.y;
                            change = m.variables(ui, list_height);
                            if let Some(sel) = &m.selected {
                                let node = &m.doc.nodes[sel.id];
                                ui.separator();
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new(&node.name).color(accent(ui)).strong());
                                    ui.label(format!("{}   ·   {}", node.shape(), node.class));
                                });
                                let mut next = sel.clone();
                                if node.complex {
                                    component_picker(ui, &mut next.component);
                                    ui.add_space(3.);
                                }
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new("PERMUTE").color(muted(ui)).size(10.));
                                    for j in 0..sel.order.len() {
                                        let label = match j {
                                            0 => "Y".into(),
                                            1 => "X".into(),
                                            2 => "Z".into(),
                                            _ => format!("D{}", j + 1),
                                        };
                                        let mut axis = sel.order[j];
                                        ui.label(RichText::new(label).strong().color(accent(ui)));
                                        ui.add_space(1.);
                                        egui::ComboBox::from_id_salt(("perm", j))
                                            .width(60.)
                                            .selected_text(format!("Dim {}", axis + 1))
                                            .show_ui(ui, |ui| {
                                                for (i, d) in node.dims.iter().enumerate() {
                                                    ui.selectable_value(
                                                        &mut axis,
                                                        i,
                                                        format!("Dim {}   ·   {d}", i + 1),
                                                    );
                                                }
                                            });
                                        if axis != sel.order[j] {
                                            next.order.swap(
                                                j,
                                                sel.order.iter().position(|&a| a == axis).unwrap(),
                                            );
                                        }
                                    }
                                    if ui.small_button("Reset").clicked() {
                                        next.order = m.doc.select(sel.id).order;
                                    }
                                });
                                if &next != sel {
                                    change = Some(next);
                                }
                                let mut stride = 1;
                                for (j, &axis) in sel.order.iter().enumerate().skip(2) {
                                    let len = node.dims[axis];
                                    if len > 1 {
                                        let old = self.page / stride % len;
                                        let mut val = old + 1;
                                        ui.spacing_mut().slider_width = (width - 160.).max(70.);
                                        let label = if j == 2 {
                                            "Z".into()
                                        } else {
                                            format!("D{}", j + 1)
                                        };
                                        if ui
                                            .add(
                                                egui::Slider::new(&mut val, 1..=len)
                                                    .text(format!("{label}  / {len}")),
                                            )
                                            .changed()
                                        {
                                            seek =
                                                Some(self.page - old * stride + (val - 1) * stride);
                                        }
                                    }
                                    stride *= len;
                                }
                                ui.horizontal_wrapped(|ui| {
                                    if !m.panel_view() {
                                        ui.checkbox(&mut m.bar, "Colorbar");
                                    }
                                    if !m.panel_view()
                                        && ui.button("Color scale   ·   Tab").clicked()
                                    {
                                        self.tools.display_expanded = Some(true);
                                        self.inspector = !self.inspector;
                                        if self.inspector && size.x < 620. {
                                            m.open = false;
                                        }
                                    }
                                    if !m.panel_view() {
                                        ui.small("M   Hide");
                                    }
                                });
                            } else {
                                ui.label("No viewable arrays. Expand fields to inspect values.");
                            }
                        });
                    ui.set_clip_rect(body.expand(12.).intersect(ctx.screen_rect()));
                    crate::panel_controls::handles(ui, "arrays", body.expand(12.), None, |i, h| {
                        let delta = h.drag_delta();
                        let next = (dims + delta).clamp(min, max);
                        for axis in 0..2 {
                            if i == axis || i == 2 {
                                if h.double_clicked() {
                                    self.pref.array_size[axis] = None;
                                } else if h.dragged() {
                                    self.pref.array_size[axis] = Some(next[axis]);
                                }
                            }
                        }
                        save_size |= h.drag_stopped() || h.double_clicked();
                    });
                });
            if save_size {
                if let Err(e) = self.pref.save() {
                    self.error = e.to_string();
                }
            }
            m.open &= open;
            if m.open {
                m.bounds = result.map(|r| r.response.rect);
            }
        } else if !m.panel_view() {
            egui::Area::new("mat-button".into())
                .anchor(Align2::LEFT_TOP, vec2(12., 46.))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    if ui.button("Array workspace   ·   M").clicked() {
                        m.open = true;
                    }
                });
        }
        if !m.panel_view()
            && m.bar
            && m.bounds.is_none_or(|r| r.right() + 114. <= size.x)
            && !self.inspector
            && !self.tools.display_hover
            && self.frame.is_some()
        {
            egui::Area::new("mat-bar".into())
                .order(egui::Order::Foreground)
                .anchor(Align2::RIGHT_CENTER, vec2(-10., -16.))
                .show(ctx, |ui| {
                    card(ctx).inner_margin(7).show(ui, |ui| {
                        if colorbar(ui, &self.view, (size.y * 0.48).clamp(82., 360.)).clicked() {
                            self.tools.display_expanded = Some(true);
                            self.inspector = true;
                        }
                    });
                });
        }
        if let Some(s) = change {
            self.switch_array(s)
        } else if let Some(i) = seek {
            self.seek(i)
        }
    }
}
// Keep the representation switch outside the scrolling variable list.
pub fn view_picker(ui: &mut Ui, workspace: &mut Workspace, width: f32) {
    let span = (width - 12.) / 4.;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        for (table, label) in [(false, "Image"), (true, "Matrix")] {
            let (r, response) = ui.allocate_exact_size(vec2(span, 32.), egui::Sense::click());
            if response.clicked() {
                workspace.select_view(table);
            }
            let selected = workspace.plot.is_none() && workspace.matrix == table;
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::RadioButton,
                    ui.is_enabled(),
                    selected,
                    label,
                )
            });
            let navy = Color32::from_rgb(20, 43, 73);
            let fg = if selected {
                navy
            } else {
                ui.visuals().text_color()
            };
            let bg = if selected {
                crate::ui::GOLD
            } else if response.hovered() {
                tone(
                    ui,
                    Color32::from_rgb(55, 77, 105),
                    Color32::from_rgb(202, 222, 244),
                )
            } else {
                ui.visuals().widgets.inactive.weak_bg_fill
            };
            let paint = ui.painter();
            paint.rect_filled(r, 3., bg);
            if response.has_focus() || response.hovered() {
                paint.rect_stroke(r, 3., (1.5, fg), egui::StrokeKind::Inside);
            }
            if span < 85. {
                paint.text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    label,
                    egui::FontId::proportional(12.),
                    fg,
                );
                continue;
            }
            let font = egui::FontId::proportional(14.);
            let galley = paint.layout_no_wrap(label.into(), font, fg);
            let center = r.center() - vec2((galley.size().x + 8.) * 0.5, 0.);
            let icon = egui::Rect::from_center_size(center, vec2(16., 14.));
            let pen = egui::Stroke::new(1.35_f32, fg);
            paint.rect_stroke(icon, 2., pen, egui::StrokeKind::Inside);
            if table {
                paint.vline(center.x, icon.y_range(), pen);
                for y in [-2., 2.] {
                    paint.hline(icon.x_range(), center.y + y, pen);
                }
            } else {
                paint.circle_filled(center + vec2(3.5, -2.5), 1.45, fg);
                paint.add(egui::Shape::line(
                    vec![
                        center + vec2(-7., 4.),
                        center + vec2(-2., -1.),
                        center + vec2(1., 2.),
                        center + vec2(3., 0.),
                        center + vec2(7., 4.),
                    ],
                    pen,
                ));
            }
            paint.galley(center + vec2(16., -galley.size().y * 0.5), galley, fg);
            response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(if table {
                    "View numeric cells and copy ranges"
                } else {
                    "View the image and inspect pixels"
                });
        }
        for (scatter, label) in [(false, "Line"), (true, "Scatter")] {
            let active = workspace
                .plot
                .as_ref()
                .is_some_and(|p| p.scatter == scatter);
            let mut button = egui::Button::new(
                egui::RichText::new(label)
                    .size(if span < 85. { 12. } else { 14. })
                    .color(if active {
                        Color32::from_rgb(20, 43, 73)
                    } else {
                        ui.visuals().text_color()
                    }),
            )
            .corner_radius(3.);
            if active {
                button = button.fill(crate::ui::GOLD);
            }
            if ui.add_sized(vec2(span, 32.), button).clicked() && !active {
                workspace.select_plot(scatter);
            }
        }
    });
}
pub fn component_picker(ui: &mut Ui, c: &mut mat::Component) {
    use mat::Component::*;
    let options = [
        (Amplitude, "Amplitude"),
        (Phase, "Phase (rad)"),
        (Real, "Real"),
        (Imaginary, "Imaginary"),
    ];
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Complex component")
                .color(muted(ui))
                .size(12.),
        );
        egui::ComboBox::from_id_salt("complex-component")
            .width(112.)
            .selected_text(options.iter().find(|x| x.0 == *c).unwrap().1)
            .show_ui(ui, |ui| {
                for (value, label) in options {
                    ui.selectable_value(c, value, label);
                }
            });
    });
}
pub fn scale_strip(ui: &mut Ui, v: &View) {
    let (r, _) = ui.allocate_exact_size(vec2(254., 10.), egui::Sense::hover());
    for i in 0..127 {
        let t = i as f32 / 126.;
        let [a, b, c] = v
            .colors([t.powf(1. / v.gamma); 3])
            .map(|x| (x.clamp(0., 1.) * 255.).round() as u8);
        ui.painter().rect_filled(
            egui::Rect::from_min_size(r.min + vec2(i as f32 * 2., 0.), vec2(2.1, 10.)),
            0.,
            Color32::from_rgb(a, b, c),
        );
    }
}
pub fn colorbar(ui: &mut Ui, v: &View, h: f32) -> egui::Response {
    let (r, response) = ui.allocate_exact_size(vec2(84., h + 16.), egui::Sense::click());
    let paint = ui.painter_at(r);
    for i in 0..128 {
        let t = i as f32 / 127.;
        let [a, b, c] = v
            .colors([t.powf(1. / v.gamma); 3])
            .map(|x| (x.clamp(0., 1.) * 255.).round() as u8);
        paint.rect_filled(
            egui::Rect::from_min_size(
                r.min + vec2(0., 8. + h * (127 - i) as f32 / 128.),
                vec2(14., h / 128. + 1.),
            ),
            0.,
            Color32::from_rgb(a, b, c),
        );
    }
    for i in 0..=4 {
        let t = i as f32 / 4.;
        let value = v.range[0] * (1. - t) + v.range[1] * t;
        let label = if value != 0. && !(0.001..1000000.).contains(&value.abs()) {
            format!("{value:.2e}")
        } else {
            format!("{value:.5}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string()
        };
        paint.text(
            r.min + vec2(19., 8. + h * (1. - t)),
            Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(11.),
            tone(ui, Color32::WHITE, Color32::from_rgb(22, 42, 69)),
        );
    }
    response.on_hover_text("Color scale · Tab")
}
