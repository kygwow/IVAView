//! Numeric array planes and source-pixel inspection.
use super::*;
use crate::ui::{accent, muted, tone, GOLD};
use egui::{Align2, Color32, FontId, Rect, RichText, Sense, Ui};

const ROW: f32 = 26.;
const COL: f32 = 116.;
const LEFT: f32 = 58.;

fn compact_number(value: String) -> String {
    if value == "-0" {
        return "0".into();
    }
    if value.len() <= 14 {
        return value;
    }
    let Ok(x) = value.parse::<f64>() else {
        return value;
    };
    if (1e-5..1e6).contains(&x.abs()) {
        return format!("{x:.9}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .into();
    }
    format!("{x:.7e}")
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Cells,
    Rows,
    Columns,
    All,
}
#[derive(Clone, Copy, Debug)]
pub struct Range {
    mode: Mode,
    anchor: [usize; 2],
    end: [usize; 2],
    rows: usize,
    cols: usize,
}
impl Range {
    fn begin(local: Vec2, offset: Vec2, rows: usize, cols: usize) -> Self {
        let mode = match (local.x < LEFT, local.y < ROW) {
            (true, true) => Mode::All,
            (true, false) => Mode::Rows,
            (false, true) => Mode::Columns,
            _ => Mode::Cells,
        };
        let mut s = Self {
            mode,
            anchor: [0, 0],
            end: [0, 0],
            rows,
            cols,
        };
        s.extend(local, offset);
        s.anchor = s.end;
        s
    }
    fn extend(&mut self, local: Vec2, offset: Vec2) {
        self.end = [
            (((local.y - ROW).max(0.) + offset.y) / ROW) as usize,
            (((local.x - LEFT).max(0.) + offset.x) / COL) as usize,
        ];
        self.end[0] = self.end[0].min(self.rows - 1);
        self.end[1] = self.end[1].min(self.cols - 1);
    }
    fn limits(self) -> [usize; 4] {
        let [r, c] = self.anchor;
        let [y, x] = self.end;
        let all_rows = matches!(self.mode, Mode::Columns | Mode::All);
        let all_cols = matches!(self.mode, Mode::Rows | Mode::All);
        [
            if all_rows { 0 } else { r.min(y) },
            if all_cols { 0 } else { c.min(x) },
            if all_rows { self.rows - 1 } else { r.max(y) },
            if all_cols { self.cols - 1 } else { c.max(x) },
        ]
    }
    pub fn width(self) -> usize {
        let [_, a, _, b] = self.limits();
        b - a + 1
    }
    pub fn height(self) -> usize {
        let [a, _, b, _] = self.limits();
        b - a + 1
    }
    pub fn tsv(
        self,
        stride: usize,
        mut value: impl FnMut(usize) -> Option<String>,
    ) -> Result<String, &'static str> {
        let [y, x, b, a] = self.limits();
        const LIMIT: usize = 32 * 1024 * 1024;
        let mut out = String::new();
        for r in y..=b {
            if r > y {
                out.push('\n');
            }
            for c in x..=a {
                if c > x {
                    out.push('\t');
                }
                out.push_str(
                    &value(r * stride + c).ok_or("Plane unavailable. Try again after loading.")?,
                );
                if out.len() > LIMIT {
                    return Err("Clipboard limit 32 MiB · select fewer cells");
                }
            }
        }
        Ok(out)
    }
}
impl workspace::Workspace {
    pub fn selection(&self, point: Option<usize>, cols: usize, rows: usize) -> Option<Range> {
        if self.reset {
            return None;
        }
        let i = point.filter(|&i| i < rows * cols)?;
        let cell = [i / cols, i % cols];
        Some(
            self.range
                .filter(|s| s.rows == rows && s.cols == cols)
                .unwrap_or(Range {
                    mode: Mode::Cells,
                    anchor: cell,
                    end: cell,
                    rows,
                    cols,
                }),
        )
    }
}

impl View {
    pub fn pixel_center(&self, f: &Frame, i: usize, sz: Vec2) -> Vec2 {
        let x = (i % f.w as usize) as f32 + 0.5;
        let y = (i / f.w as usize) as f32 + 0.5;
        let mut q = match self.turns {
            1 => vec2(f.h as f32 - y, x),
            2 => vec2(f.w as f32 - x, f.h as f32 - y),
            3 => vec2(y, f.w as f32 - x),
            _ => vec2(x, y),
        };
        let d = self.dim(f);
        if self.flip[0] {
            q.x = d.x - q.x;
        }
        if self.flip[1] {
            q.y = d.y - q.y;
        }
        let [ox, oy, scale, .., sy] = self.params(f, sz);
        q * vec2(scale, sy) + vec2(ox, oy)
    }
}

impl App {
    pub(crate) fn select_matrix(&mut self, f: &Frame) {
        if let Some(m) = &mut self.mat {
            self.tools.point = Some(0);
            m.range = Some(Range::begin(
                Vec2::ZERO,
                Vec2::ZERO,
                f.h as usize,
                f.w as usize,
            ));
        }
    }
    fn point_text(&self, f: &Frame, i: usize) -> String {
        let x = i % f.w as usize;
        let y = i / f.w as usize;
        if let Some(m) = &self.mat {
            let value = m.exact(self.shown, i).unwrap_or_else(|| "…".into());
            if let Some(s) = &m.selected {
                let n = &m.doc.nodes[s.id];
                let mut pos = vec![1; s.order.len()];
                pos[s.order[0]] = y + 1;
                pos[s.order[1]] = x + 1;
                let mut page = self.shown;
                for &d in &s.order[2..] {
                    pos[d] = 1 + page % n.dims[d];
                    page /= n.dims[d];
                }
                let sub = pos
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                let mode = if n.complex {
                    format!(
                        "  {:?}{}",
                        s.component,
                        if s.component == mat::Component::Phase {
                            " (rad)"
                        } else {
                            ""
                        }
                    )
                } else {
                    String::new()
                };
                return format!("{}({sub}){mode}  =  {value}", n.name);
            }
        }
        let rgb = f.sample(i);
        let value = if f.scalar() {
            rgb[0].to_string()
        } else {
            format!("RGB  {rgb:?}")
        };
        format!("X {x}   Y {y}    ·    {value}")
    }
    pub fn point_overlay(&self, ui: &mut Ui, f: &Frame, sz: Vec2, dpi: f32, bottom: f32) {
        if self.tools.show || self.tools.hold {
            return;
        }
        let Some(i) = self
            .tools
            .point
            .filter(|&i| i < (f.w as usize * f.h as usize))
        else {
            return;
        };
        let p = (self.view.pixel_center(f, i, sz) / dpi).to_pos2();
        let painter = ui.painter();
        painter.circle_stroke(p, 6., (3., Color32::BLACK));
        painter.circle_stroke(p, 6., (1.5, GOLD));
        let label = self.point_text(f, i);
        let galley = painter.layout_no_wrap(label, FontId::monospace(13.), GOLD);
        let rect = Align2::CENTER_BOTTOM.anchor_size(
            egui::pos2(sz.x / dpi / 2., sz.y / dpi - bottom - 10.),
            galley.size() + vec2(24., 14.),
        );
        painter.rect_filled(rect, 3., Color32::from_rgb(15, 24, 40));
        painter.galley(rect.min + vec2(12., 7.), galley, GOLD);
    }
    pub fn matrix_view(&mut self, ui: &mut Ui, f: &Frame, bottom: f32) {
        let mut area = ui.max_rect();
        ui.painter().rect_filled(
            area,
            0.,
            tone(
                ui,
                Color32::from_rgb(14, 21, 33),
                Color32::from_rgb(249, 251, 255),
            ),
        );
        area = area.shrink(12.);
        area.max.y -= bottom;
        if self.inspector {
            area.max.x -= 312.;
        }
        if self.nav.tree_pin {
            area.min.x = self.pref.beside_tree(ui.max_rect().width());
        }
        if let Some(panel) = self.mat.as_ref().and_then(|m| m.bounds) {
            if area.right() - panel.right() >= 210. {
                area.min.x = panel.right() + 12.;
            } else {
                area.min.y = panel.bottom() + 10.;
            }
        }
        if area.width() < 100. || area.height() < 50. {
            return;
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
            ui.set_clip_rect(area);
            self.matrix_content(ui, f);
        });
    }
    fn matrix_content(&mut self, ui: &mut Ui, f: &Frame) {
        let rows = f.h as usize;
        let cols = f.w as usize;
        let text = self
            .tools
            .point
            .filter(|&i| i < rows * cols)
            .map(|i| self.point_text(f, i));
        let Some(m) = &mut self.mat else { return };
        let Some(mut next) = m.selected.clone() else {
            return;
        };
        let doc = m.doc.clone();
        let node = &doc.nodes[next.id];
        let selected = m.selection(self.tools.point, cols, rows);
        let mut copy = false;
        if !m.open {
            workspace::view_picker(ui, m, ui.available_width().clamp(176., 300.));
            if !m.panel_view() {
                m.range = None;
                return;
            }
        }
        if let Some(plot) = &mut m.plot {
            ui.horizontal_wrapped(|ui| {
                if ui.selectable_label(m.open, "Variables  ·  M").clicked() {
                    m.open = !m.open;
                }
                ui.label(RichText::new(&node.name).strong().color(accent(ui)));
                ui.label(format!("{rows} × {cols}   ·   {}", node.class));
            });
            if !m.reset {
                plot.show(ui, &doc, &next, self.shown);
            }
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(m.open, "Variables  ·  M").clicked() {
                m.toggle();
            }
            copy = ui
                .add_enabled(selected.is_some(), egui::Button::new("Copy"))
                .on_hover_text(crate::ui::shortcut("Copy numeric selection  ·  Ctrl+C"))
                .clicked();
            ui.label(RichText::new(format!("{rows} × {cols}  ·  {}", node.class)).color(muted(ui)));
        });
        if node.complex && !m.open {
            workspace::component_picker(ui, &mut next.component);
        }
        let label = match selected {
            Some(s) if s.width() * s.height() > 1 => {
                let [r, c, y, x] = s.limits();
                format!(
                    "{}({}:{}, {}:{})    ·    {} × {}",
                    node.name,
                    r + 1,
                    y + 1,
                    c + 1,
                    x + 1,
                    s.height(),
                    s.width()
                )
            }
            Some(_) => text.unwrap_or_default(),
            None => format!("{}   ·   Drag cells or click a header", node.name),
        };
        ui.add(
            egui::Label::new(RichText::new(&label).color(if selected.is_some() {
                accent(ui)
            } else {
                muted(ui)
            }))
            .truncate(),
        )
        .on_hover_text(&label);
        ui.add_space(5.);
        if m.reset {
            ui.label("Reading plane…");
            return;
        }
        let extent = vec2(LEFT + cols as f32 * COL, ROW * (rows + 1) as f32);
        let available = ui.available_rect_before_wrap();
        if available.height() < ROW * 2. {
            return;
        }
        let mut size = extent.min(available.size());
        if extent.y > size.y {
            size.x = (size.x + 12.).min(available.width());
        }
        if extent.x > size.x {
            size.y = (size.y + 12.).min(available.height());
        }
        let viewport = Rect::from_center_size(available.center(), size);
        let point = &mut self.tools.point;
        let page = self.shown;
        ui.scope_builder(egui::UiBuilder::new().max_rect(viewport), |ui| {
            ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
            egui::ScrollArea::both()
                .id_salt(("matrix", next.id, &next.order))
                .auto_shrink([false, false])
                .drag_to_scroll(false)
                .show_viewport(ui, |ui, visible| {
                    let origin = ui.cursor().min;
                    let offset = visible.min.to_vec2();
                    let top = origin + offset;
                    let screen = Rect::from_min_size(top, visible.size().min(extent));
                    m.grid = Some(screen);
                    ui.set_min_size(extent);
                    let response = ui.interact(
                        screen,
                        ui.id().with("matrix-cells"),
                        Sense::click_and_drag(),
                    );
                    if response.clicked() || response.drag_started() {
                        ui.ctx().request_repaint();
                        if let Some(pos) = ui
                            .input(|i| i.pointer.press_origin())
                            .or_else(|| response.interact_pointer_pos())
                        {
                            let s = Range::begin(pos - top, offset, rows, cols);
                            *point = Some(s.anchor[0] * cols + s.anchor[1]);
                            m.range = Some(s);
                        }
                    }
                    if response.dragged() || response.drag_stopped() {
                        if let (Some(s), Some(pos)) = (&mut m.range, ui.ctx().pointer_latest_pos())
                        {
                            s.extend(screen.clamp(pos) - top, offset);
                            let mut scroll = vec2(0., 0.);
                            if matches!(s.mode, Mode::Cells | Mode::Rows) {
                                if pos.y < top.y + ROW {
                                    scroll.y = ROW;
                                } else if pos.y >= screen.bottom() - 5. {
                                    scroll.y = -ROW;
                                }
                            }
                            if matches!(s.mode, Mode::Cells | Mode::Columns) {
                                if pos.x < top.x + LEFT {
                                    scroll.x = 24.;
                                } else if pos.x >= screen.right() - 5. {
                                    scroll.x = -24.;
                                }
                            }
                            if scroll != Vec2::ZERO && response.dragged() {
                                ui.scroll_with_delta(scroll);
                                ui.ctx().request_repaint();
                            }
                        }
                    }
                    let bounds = m.selection(*point, cols, rows).map(Range::limits);
                    let base = tone(
                        ui,
                        Color32::from_rgb(33, 46, 65),
                        Color32::from_rgb(218, 230, 245),
                    );
                    let highlight = tone(
                        ui,
                        Color32::from_rgb(38, 76, 119),
                        Color32::from_rgb(195, 222, 255),
                    );
                    let edge = tone(ui, GOLD, Color32::from_rgb(24, 93, 168));
                    let body = Rect::from_min_max(top + vec2(LEFT, ROW), screen.max);
                    let painter = ui.painter_at(body);
                    let head = ui.painter_at(screen);
                    head.rect_filled(screen, 4., base);
                    let r0 = (offset.y / ROW) as usize;
                    let c0 = (offset.x / COL) as usize;
                    let rr = r0..(r0 + (screen.height() / ROW) as usize + 2).min(rows);
                    let cc = c0..(c0 + (screen.width() / COL) as usize + 2).min(cols);
                    let mut hover = None;
                    for r in rr.clone() {
                        for c in cc.clone() {
                            let i = r * cols + c;
                            let rect = Rect::from_min_size(
                                origin + vec2(LEFT + c as f32 * COL, (r + 1) as f32 * ROW),
                                vec2(COL - 1., ROW - 1.),
                            );
                            let value = m.exact(page, i).unwrap_or_else(|| "…".into());
                            let over = response
                                .hover_pos()
                                .is_some_and(|p| body.contains(p) && rect.contains(p));
                            if over {
                                hover = Some(value.clone());
                            }
                            let active = bounds.is_some_and(|[y, x, b, a]| {
                                (y..=b).contains(&r) && (x..=a).contains(&c)
                            });
                            let bg = if active {
                                highlight
                            } else if over {
                                tone(
                                    ui,
                                    Color32::from_rgb(45, 57, 74),
                                    Color32::from_rgb(214, 231, 250),
                                )
                            } else if r % 2 == 0 {
                                tone(
                                    ui,
                                    Color32::from_rgb(28, 39, 55),
                                    Color32::from_rgb(235, 241, 249),
                                )
                            } else {
                                tone(
                                    ui,
                                    Color32::from_rgb(23, 32, 47),
                                    Color32::from_rgb(249, 251, 255),
                                )
                            };
                            painter.rect_filled(rect, 0., bg);
                            let short = compact_number(value);
                            painter.text(
                                rect.right_center() - vec2(8., 0.),
                                Align2::RIGHT_CENTER,
                                short,
                                FontId::monospace(12.),
                                ui.visuals().text_color(),
                            );
                        }
                    }
                    if let Some([y, x, b, a]) = bounds {
                        let rect = Rect::from_min_max(
                            origin + vec2(LEFT + x as f32 * COL, (y + 1) as f32 * ROW),
                            origin + vec2(LEFT + (a + 1) as f32 * COL, (b + 2) as f32 * ROW),
                        );
                        painter.rect_stroke(rect, 0., (1.5, edge), egui::StrokeKind::Inside);
                    }
                    for (column, indices) in [(true, cc), (false, rr)] {
                        let clip = if column {
                            Rect::from_min_max(
                                top + vec2(LEFT, 0.),
                                screen.right_top() + vec2(0., ROW),
                            )
                        } else {
                            Rect::from_min_max(
                                top + vec2(0., ROW),
                                screen.left_bottom() + vec2(LEFT, 0.),
                            )
                        };
                        let paint = ui.painter_at(clip);
                        for i in indices {
                            let rect = if column {
                                Rect::from_min_size(
                                    egui::pos2(origin.x + LEFT + i as f32 * COL, top.y),
                                    vec2(COL, ROW),
                                )
                            } else {
                                Rect::from_min_size(
                                    egui::pos2(top.x, origin.y + (i + 1) as f32 * ROW),
                                    vec2(LEFT, ROW),
                                )
                            };
                            let active = bounds.is_some_and(|[r, c, b, a]| {
                                if column {
                                    (c..=a).contains(&i)
                                } else {
                                    (r..=b).contains(&i)
                                }
                            });
                            if active || response.hover_pos().is_some_and(|p| rect.contains(p)) {
                                paint.rect_filled(rect, 0., highlight);
                            }
                            paint.text(
                                rect.center(),
                                Align2::CENTER_CENTER,
                                i + 1,
                                FontId::monospace(12.),
                                if active {
                                    ui.visuals().text_color()
                                } else {
                                    muted(ui)
                                },
                            );
                        }
                    }
                    head.text(
                        top + vec2(LEFT / 2., ROW / 2.),
                        Align2::CENTER_CENTER,
                        "All",
                        FontId::proportional(12.),
                        muted(ui),
                    );
                    if let Some(v) = hover {
                        response
                            .on_hover_cursor(egui::CursorIcon::Crosshair)
                            .on_hover_text(v);
                    } else {
                        response.on_hover_cursor(egui::CursorIcon::PointingHand);
                    }
                });
        });
        if m.selected.as_ref() != Some(&next) {
            self.switch_array(next);
        }
        if copy {
            self.copy(ui.ctx(), false);
        }
    }
}

impl App {
    // Exercise real egui hit targets and clipboard output without touching the OS clipboard.
    pub(crate) fn test_grid(&mut self) {
        let ctx = egui::Context::default();
        let win = self.win.clone().unwrap();
        let run = |app: &mut App, size: Vec2, events: Vec<egui::Event>, command: bool| {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
                events,
                modifiers: egui::Modifiers {
                    command,
                    ctrl: command,
                    ..Default::default()
                },
                ..Default::default()
            };
            ctx.run(input, |c| app.ui(c, &win))
        };
        let size = vec2(790., 507.);
        for dims in [vec2(490., 610.), size, vec2(1184., 761.), size] {
            for _ in 0..4 {
                let _ = run(self, dims, vec![], false);
            }
            let m = self.mat.as_ref().unwrap();
            let panel = m.bounds.unwrap();
            let grid = m.grid.unwrap();
            assert!(
                !grid.intersects(panel),
                "workspace {panel:?} hides cells {grid:?}"
            );
            if grid.left() > panel.right() {
                assert!((grid.center().x - (panel.right() + dims.x) * 0.5).abs() < 14.);
            }
        }
        let origin = self.mat.as_ref().unwrap().grid.unwrap().min;
        for (a, b, expected) in [
            (vec2(22., 39.), vec2(22., 39.), [0, 0, 0, 1]),
            (vec2(100., 12.), vec2(100., 12.), [0, 0, 78, 0]),
            (vec2(14., 12.), vec2(14., 12.), [0, 0, 78, 1]),
            (vec2(230., 139.), vec2(96., 65.), [1, 0, 4, 1]),
        ] {
            for (p, button) in [(a, None), (a, Some(true)), (b, None), (b, Some(false))] {
                let pos = origin + p;
                let mut events = vec![egui::Event::PointerMoved(pos)];
                if let Some(pressed) = button {
                    events.push(egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    });
                }
                let _ = run(self, size, events, false);
            }
            let m = self.mat.as_ref().unwrap();
            assert_eq!(m.range.unwrap().limits(), expected);
            let [y, x, end_y, end_x] = expected;
            let reference = (y..=end_y)
                .map(|r| {
                    (x..=end_x)
                        .map(|c| m.exact(self.shown, r * 2 + c).unwrap())
                        .collect::<Vec<_>>()
                        .join("\t")
                })
                .collect::<Vec<_>>()
                .join("\n");
            let output = run(self, size, vec![egui::Event::Copy], true);
            assert!(output
                .platform_output
                .commands
                .iter()
                .any(|cmd| matches!(cmd,egui::OutputCommand::CopyText(t) if t==&reference)));
            self.tools.until = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scrolled_selection_preserves_display_order() {
        let offset = vec2(COL * 4., ROW * 20.);
        let mut selected = Range::begin(vec2(LEFT + COL + 5., ROW * 2. + 5.), offset, 50, 10);
        selected.extend(vec2(LEFT + 5., ROW + 2.), offset);
        assert_eq!(
            selected.tsv(10, |i| Some(i.to_string())).unwrap(),
            "204\t205\n214\t215"
        );
        assert!(selected.tsv(10, |_| None).is_err());
    }
    #[test]
    fn header_selection_includes_offscreen_values() {
        let mut s = Range::begin(vec2(4., ROW + 2.), vec2(0., ROW * 5.), 300, 80);
        s.extend(vec2(4., ROW * 3. + 1.), vec2(0., ROW * 5.));
        assert_eq!(s.limits(), [5, 0, 7, 79]);
        let c = Range::begin(vec2(LEFT + 1., 10.), vec2(3. * COL, 0.), 300, 80);
        assert_eq!(c.limits(), [0, 3, 299, 3]);
    }
}
