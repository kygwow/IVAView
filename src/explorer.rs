//! One floating explorer. The tree and optional thumbnail pane share a height.
use super::*;
use crate::{
    browser::name,
    ui::{accent, card, muted},
};
use egui::{Align2, CursorIcon, Rect, Sense, Ui, UiBuilder};

const GAP: f32 = 18.;
const HANDLES: [&str; 4] = [
    "folders-width",
    "folders-height",
    "folders-corner",
    "folders-divider",
];
pub fn resizing(ctx: &egui::Context) -> bool {
    HANDLES.iter().any(|key| {
        let id = egui::Id::new(*key);
        ctx.is_being_dragged(id) || ctx.drag_stopped_id() == Some(id)
    })
}

struct Layout {
    tree: f32,
    width: f32,
    height: f32,
    max: Vec2,
    min_tree: f32,
    min_grid: f32,
}
impl Layout {
    fn new(p: &prefs::Prefs, size: Vec2, grid: bool, strip: bool) -> Self {
        let bottom = if strip { p.thumb * 0.72 + 58. } else { 0. };
        let max = vec2((size.x - 44.).max(100.), (size.y - 44. - bottom).max(125.));
        let min_tree = if grid {
            220_f32.min((max.x - GAP) * 0.56)
        } else {
            220_f32.min(max.x)
        };
        let min_grid = if grid {
            (GAP + 142.).min(max.x - min_tree)
        } else {
            0.
        };
        let tree = p
            .tree_width
            .clamp(min_tree, (max.x - min_grid).max(min_tree));
        let width = if grid {
            (tree + p.grid_width).max(tree + min_grid).min(max.x)
        } else {
            tree
        };
        Self {
            tree,
            width,
            height: p.tree_height.clamp(230_f32.min(max.y), max.y),
            max,
            min_tree,
            min_grid,
        }
    }
}
fn move_cursor(key: egui::Key, current: Option<usize>, n: usize, cols: usize) -> Option<usize> {
    use egui::Key::*;
    if n == 0 {
        return None;
    }
    let i = current.unwrap_or(0).min(n - 1);
    let step = match key {
        Home => return Some(0),
        End => return Some(n - 1),
        ArrowLeft => -1,
        ArrowRight => 1,
        ArrowUp => -(cols as isize),
        ArrowDown => cols as isize,
        _ => return None,
    };
    Some(if current.is_none() {
        0
    } else {
        i.saturating_add_signed(step).min(n - 1)
    })
}
impl App {
    pub(crate) fn toggle_grid(&mut self) {
        self.nav.grid = !self.nav.grid;
        self.nav.tree = self.nav.grid;
        self.nav.grid_focus = None;
        self.nav.grid_cursor = None;
        self.nav.browse_strip = false;
        self.nav.strip = false;
        if self.nav.grid {
            self.playing = false;
            self.tools.slides = None;
        }
    }

    pub fn explorer(&mut self, ctx: &egui::Context, size: Vec2, strip: bool) {
        let grid = self.nav.grid;
        let layout = Layout::new(&self.pref, size, grid, strip);
        egui::Area::new("folders".into())
            .anchor(Align2::LEFT_TOP, vec2(8., 8.))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let panel = card(ctx).inner_margin(12).show(ui, |ui| {
                    let (body, _) =
                        ui.allocate_exact_size(vec2(layout.width, layout.height), Sense::hover());
                    let left = Rect::from_min_size(body.min, vec2(layout.tree, layout.height));
                    ui.scope_builder(UiBuilder::new().max_rect(left), |ui| {
                        ui.shrink_clip_rect(left);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.;
                            ui.strong("Folders");
                            if ui.selectable_label(self.nav.tree_pin, "Pin").clicked() {
                                self.nav.tree_pin ^= true;
                            }
                            if ui.button("Browse…").clicked() {
                                self.pick_folder();
                            }
                            if ui
                                .selectable_label(grid, if grid { "‹ Grid" } else { "Grid ›" })
                                .on_hover_text(if grid {
                                    "Collapse the thumbnail pane"
                                } else {
                                    "Show folder thumbnails on the right (Ctrl+G)"
                                })
                                .clicked()
                            {
                                self.toggle_grid();
                                self.nav.tree = true;
                                ctx.request_repaint();
                            }
                        });
                        ui.separator();
                        let dir = self.nav.folder.clone();
                        if ui.available_height() > 160. {
                            self.favorites(ui, &dir, layout.height);
                        }
                        let status = if self.nav.loading.contains_key(&dir) {
                            "Loading…".to_owned()
                        } else if !self.nav.notice.is_empty() {
                            self.nav.notice.clone()
                        } else {
                            format!(
                                "Folders  {}    ·    Images  {}",
                                self.nav.children.get(&dir).map_or(0, Vec::len),
                                self.nav.files.len()
                            )
                        };
                        ui.add(
                            egui::Label::new(egui::RichText::new(&status).color(muted(ui)))
                                .truncate(),
                        )
                        .on_hover_text(status);
                        if let Some((path, select)) =
                            Self::tree_rows(&mut self.nav, ui, ui.available_height().max(30.))
                        {
                            if select {
                                self.folder(path)
                            } else {
                                self.nav.toggle(path, self.proxy.clone())
                            }
                        }
                    });
                    if grid && self.nav.grid {
                        let right = Rect::from_min_max(left.right_top() + vec2(GAP, 0.), body.max);
                        ui.scope_builder(UiBuilder::new().max_rect(right), |ui| {
                            ui.shrink_clip_rect(right);
                            self.folder_grid(ui);
                        });
                    }
                });
                self.explorer_handles(ui, panel.response.rect, &layout, grid);
            });
    }

    fn folder_grid(&mut self, ui: &mut Ui) {
        let n = self.nav.files.len();
        let header = ui.available_width();
        ui.horizontal(|ui| {
            ui.set_min_height(ui.spacing().interact_size.y);
            let hint = if header > 335. {
                "Arrows to move   ·   Enter to open"
            } else {
                ""
            };
            let title = if self.nav.folder.as_os_str().is_empty() {
                "Folder grid".into()
            } else {
                name(&self.nav.folder)
            };
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !hint.is_empty() {
                    ui.label(egui::RichText::new(hint).size(12.).color(muted(ui)));
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(
                        egui::Label::new(egui::RichText::new(title).strong().color(accent(ui)))
                            .truncate(),
                    )
                    .on_hover_text(self.nav.folder.display().to_string());
                });
            });
        });
        ui.separator();
        if n == 0 {
            if self.nav.loading.contains_key(&self.nav.folder) {
                ui.label("Loading…");
            } else {
                ui.add_space(16.);
                ui.label(if self.nav.folder.as_os_str().is_empty() {
                    "Choose a folder to browse."
                } else {
                    "No supported images in this folder."
                });
                if ui.button("Browse…").clicked() {
                    self.pick_folder();
                }
            }
            return;
        }
        let width = (ui.available_width() - ui.spacing().scroll.bar_width - 5.).max(34.);
        let columns = ((width / self.pref.thumb).round() as usize).max(1);
        let step = (width / columns as f32).min(185.);
        let row = step * 0.72 + 25.;
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt(("folder-grid", &self.nav.folder))
            .auto_shrink([false, false]);
        let mut selection = None;
        if !ui.ctx().wants_keyboard_input() && !ui.memory(|m| m.any_popup_open()) {
            use egui::Key::*;
            let current = self.nav.grid_cursor.or(self.nav.index).filter(|i| *i < n);
            if let Some(key) = ui.input(|i| {
                [ArrowLeft, ArrowRight, ArrowUp, ArrowDown, Home, End, Enter]
                    .into_iter()
                    .find(|k| i.modifiers.is_none() && i.key_pressed(*k))
            }) {
                if key == Enter {
                    selection = Some((current.unwrap_or(0), true));
                } else {
                    self.nav.grid_cursor = move_cursor(key, current, n, columns);
                }
            }
        }
        if let Some(i) = self.nav.grid_cursor.or(self.nav.index) {
            if self.nav.grid_focus != Some((i, columns)) {
                let y = (i / columns) as f32 * (row + ui.spacing().item_spacing.y);
                let h = ui.available_height();
                scroll = scroll.vertical_scroll_offset((y - (h - row) * 0.5).max(0.));
                self.nav.grid_focus = Some((i, columns));
            }
        }
        let mut paths = vec![];
        scroll.show_rows(ui, row, n.div_ceil(columns), |ui, rows| {
            for r in rows {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.;
                    for i in r * columns..((r + 1) * columns).min(n) {
                        let p = &self.nav.files[i];
                        let response = self.thumbnail_tile(ui, p, i + 1, step);
                        paths.push(p.clone());
                        if response.clicked() {
                            selection = Some((i, response.double_clicked()));
                        }
                    }
                });
            }
        });
        self.nav
            .visible(paths, self.proxy.clone(), self.pref.background);
        if let Some((i, close)) = selection {
            self.nav.grid_cursor = None;
            self.nav.grid_focus = Some((i, columns));
            if self.nav.index != Some(i) || self.frame.is_none() {
                self.open(self.nav.files[i].clone());
            }
            if close {
                self.nav.grid = false;
                self.nav.tree = false;
            }
        }
    }

    fn explorer_handles(&mut self, ui: &mut Ui, r: Rect, l: &Layout, grid: bool) {
        let divider = r.left() + 13. + l.tree + GAP * 0.5;
        let handles = [
            (
                r.right_center() - vec2(6., 0.),
                vec2(11., r.height() - 30.),
                CursorIcon::ResizeHorizontal,
            ),
            (
                r.center_bottom() - vec2(0., 6.),
                vec2(r.width() - 30., 11.),
                CursorIcon::ResizeVertical,
            ),
            (
                r.right_bottom() - vec2(8., 8.),
                Vec2::splat(16.),
                CursorIcon::ResizeNwSe,
            ),
            (
                egui::pos2(divider, r.center().y),
                vec2(12., r.height() - 28.),
                CursorIcon::ResizeHorizontal,
            ),
        ];
        for (i, (center, sz, cursor)) in
            handles
                .into_iter()
                .enumerate()
                .take(if grid { 4 } else { 3 })
        {
            let grip = Rect::from_center_size(center, sz);
            let h = ui
                .interact(grip, egui::Id::new(HANDLES[i]), Sense::click_and_drag())
                .on_hover_cursor(cursor);
            let color = if h.hovered() || h.dragged() {
                accent(ui)
            } else {
                muted(ui).gamma_multiply(0.62)
            };
            let p = ui.painter();
            if i == 3 {
                p.vline(center.x, grip.y_range(), (1., color.gamma_multiply(0.45)));
            }
            match i {
                1 => {
                    p.hline(center.x - 18. ..=center.x + 18., center.y, (2.5, color));
                }
                2 => {
                    for d in [0., 5.] {
                        p.line_segment(
                            [center + vec2(-5. + d, 5.), center + vec2(5., -5. + d)],
                            (1.5, color),
                        );
                    }
                }
                _ => {
                    p.vline(center.x, center.y - 18. ..=center.y + 18., (2.5, color));
                }
            }
            if h.dragged() || h.double_clicked() {
                let delta = h.drag_delta();
                let reset = h.double_clicked();
                if i == 1 || i == 2 {
                    self.pref.tree_height = if reset {
                        400.
                    } else {
                        (l.height + delta.y).clamp(230_f32.min(l.max.y), l.max.y)
                    };
                }
                if i != 1 {
                    if grid && i != 3 {
                        self.pref.grid_width = if reset {
                            510.
                        } else {
                            (l.width - l.tree + delta.x)
                                .clamp(l.min_grid, (l.max.x - l.tree).max(l.min_grid))
                        };
                    } else {
                        let max = (l.width - l.min_grid).max(l.min_tree);
                        self.pref.tree_width = if reset { 220. } else { l.tree + delta.x }
                            .clamp(l.min_tree, if grid { max } else { l.max.x });
                        if grid {
                            self.pref.grid_width = l.width - self.pref.tree_width;
                        }
                    }
                }
                ui.ctx().request_repaint();
            }
            if h.drag_stopped() || h.double_clicked() {
                self.save();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cursor_stays_in_grid() {
        use egui::Key::*;
        assert_eq!(move_cursor(ArrowDown, Some(1), 11, 4), Some(5));
        assert_eq!(move_cursor(ArrowDown, Some(7), 11, 4), Some(10));
        assert_eq!(move_cursor(ArrowUp, Some(2), 11, 4), Some(0));
        assert_eq!(move_cursor(End, None, 0, 4), None);
        assert_eq!(move_cursor(ArrowRight, None, 11, 4), Some(0));
    }
    #[test]
    fn resizing_survives_restart_and_small_windows() {
        let pref = prefs::Prefs {
            tree_width: 312.,
            tree_height: 570.,
            grid_width: 418.,
            ..Default::default()
        };
        let bytes = serde_json::to_vec(&pref).unwrap();
        let saved: prefs::Prefs = serde_json::from_slice(&bytes).unwrap();
        let large = Layout::new(&saved, vec2(1100., 800.), true, false);
        assert_eq!((large.tree, large.width, large.height), (312., 730., 570.));
        for w in 200..1100 {
            let small = Layout::new(&saved, vec2(w as f32 / 1.5, 380.), true, false);
            assert!(small.width <= small.max.x && small.height <= small.max.y);
            assert!(small.width - small.tree > GAP);
        }
        let restored = Layout::new(&saved, vec2(1100., 800.), false, false);
        assert_eq!((restored.width, restored.height), (312., 570.));
    }
}
