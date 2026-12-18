//! Shared hit targets and grip painting for floating panels.
use crate::ui::{accent, muted};
use egui::{vec2, CursorIcon, Rect, Sense, Ui, Vec2};
pub fn resizing(ctx: &egui::Context, name: &str) -> bool {
    (0..4usize).any(|i| {
        let id = egui::Id::new((name, i));
        ctx.is_being_dragged(id) || ctx.drag_stopped_id() == Some(id)
    })
}
pub fn handles(
    ui: &mut Ui,
    name: &str,
    r: Rect,
    divider: Option<f32>,
    update: impl FnMut(usize, egui::Response),
) {
    grips(ui, name, r, divider, false, update)
}
pub fn bottom_handle(ui: &mut Ui, name: &str, r: Rect, mut update: impl FnMut(egui::Response)) {
    grips(ui, name, r, None, true, |_, h| update(h))
}
fn grips(
    ui: &mut Ui,
    name: &str,
    r: Rect,
    divider: Option<f32>,
    bottom_only: bool,
    mut update: impl FnMut(usize, egui::Response),
) {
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
            egui::pos2(divider.unwrap_or_default(), r.center().y),
            vec2(12., r.height() - 28.),
            CursorIcon::ResizeHorizontal,
        ),
    ];
    for (i, (center, sz, cursor)) in
        handles
            .into_iter()
            .enumerate()
            .take(if divider.is_some() { 4 } else { 3 })
    {
        if bottom_only && i != 1 {
            continue;
        }
        let grip = Rect::from_center_size(center, sz);
        let h = ui
            .interact(grip, egui::Id::new((name, i)), Sense::click_and_drag())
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
            ui.ctx().request_repaint();
        }
        if h.dragged() || h.double_clicked() || h.drag_stopped() {
            update(i, h);
        }
    }
}

pub fn pin(ui: &mut Ui, pinned: &mut bool, hint: &str) -> bool {
    let clicked = ui
        .selectable_label(*pinned, "Pin")
        .on_hover_text(hint)
        .clicked();
    if clicked {
        *pinned = !*pinned;
    }
    clicked
}
