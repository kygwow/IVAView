//! A bounded series from the active plane. No plotting runtime on the image path.
use crate::{
    mat::{Document, Selection},
    ui::{accent, muted, tone},
};
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Sense, Ui};
const MAX_POINTS: usize = 16384;

pub struct Plot {
    pub scatter: bool,
    rows: Option<bool>,
    x: usize, // 0 = one-based sample index
    y: usize,
    equal: bool,
}
impl Plot {
    pub fn new(scatter: bool) -> Self {
        Self {
            scatter,
            rows: None,
            x: 0,
            y: 1,
            equal: scatter,
        }
    }
    fn configure(&mut self, h: usize, w: usize) -> (usize, usize) {
        let rows = *self.rows.get_or_insert_with(|| {
            if self.scatter && h.min(w) > 1 {
                self.x = 1;
                self.y = 2;
            }
            h < w
        });
        let (series, len) = if rows { (h, w) } else { (w, h) };
        self.x = self.x.min(series);
        self.y = self.y.min(series);
        (series, len)
    }
    pub fn show(&mut self, ui: &mut Ui, doc: &Document, s: &Selection, page: usize) {
        let (h, w) = s.size(&doc.nodes[s.id]);
        self.configure(h, w);
        ui.horizontal_wrapped(|ui| {
            ui.label("Series");
            ui.selectable_value(&mut self.rows, Some(true), "Rows");
            ui.selectable_value(&mut self.rows, Some(false), "Columns");
            let (series, _) = self.configure(h, w);
            ui.separator();
            let mut index = self.x == 0;
            if ui.checkbox(&mut index, "X = index").changed() {
                self.x = usize::from(!index);
            }
            if !index {
                ui.label("X");
                ui.add(egui::DragValue::new(&mut self.x).range(1..=series));
            }
            ui.label("Y");
            ui.add(egui::DragValue::new(&mut self.y).range(1..=series));
            ui.checkbox(&mut self.equal, "Equal axes");
        });
        let (_, len) = self.configure(h, w);
        let steps = len.min(MAX_POINTS);
        let index = |k: usize| k * (len - 1) / (steps - 1).max(1);
        let series = |col: usize| {
            if col == 0 {
                return (0..steps)
                    .map(|k| (index(k) + 1) as f64)
                    .collect::<Vec<_>>();
            }
            doc.samples(
                s,
                page,
                (0..steps).map(|k| {
                    if self.rows == Some(true) {
                        (col - 1) * w + index(k)
                    } else {
                        index(k) * w + col - 1
                    }
                }),
            )
        };
        let x = series(self.x);
        let y = series(self.y);
        let points = || x.iter().copied().zip(y.iter().copied());
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        let mut valid = 0;
        for (a, b) in points().filter(|(a, b)| a.is_finite() && b.is_finite()) {
            valid += 1;
            for (i, v) in [a, b].into_iter().enumerate() {
                lo[i] = lo[i].min(v);
                hi[i] = hi[i].max(v);
            }
        }
        if valid == 0 {
            ui.label("No finite pairs to plot");
            return;
        }
        let status = if steps < len {
            format!("{steps} of {len} samples · uniformly sampled")
        } else {
            format!("{valid} / {len} finite points")
        };
        ui.colored_label(muted(ui), status);
        let size = ui.available_size();
        if size.x < 165. || size.y < 95. {
            ui.label("Expand the window or hide variables (M)");
            return;
        }
        let (area, response) = ui.allocate_exact_size(size, Sense::hover());
        let r = Rect::from_min_max(area.min + vec2(72., 14.), area.max - vec2(34., 26.));
        for i in 0..2 {
            let pad = if hi[i] == lo[i] {
                (hi[i].abs() * 0.01).max(0.5)
            } else {
                (hi[i] - lo[i]) * 0.055
            };
            lo[i] -= pad;
            hi[i] += pad;
        }
        if self.equal {
            let scale =
                ((hi[0] - lo[0]) / r.width() as f64).max((hi[1] - lo[1]) / r.height() as f64);
            for (i, size) in [r.width(), r.height()].into_iter().enumerate() {
                let pad = (scale * size as f64 - (hi[i] - lo[i])) * 0.5;
                hi[i] += pad;
                lo[i] -= pad;
            }
        }
        if (0..2).any(|i| !(hi[i] - lo[i]).is_finite()) {
            ui.label("Plot range overflow");
            return;
        }
        let p = ui.painter_at(area);
        let grid = tone(
            ui,
            Color32::from_rgb(48, 65, 86),
            Color32::from_rgb(206, 219, 233),
        );
        p.rect_filled(
            r,
            5.,
            tone(ui, Color32::from_rgb(18, 29, 46), Color32::WHITE),
        );
        let label = |v: f64| {
            if v.abs() >= 1e5 || (v != 0. && v.abs() < 0.001) {
                format!("{v:.2e}")
            } else {
                format!("{v:.4}")
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_owned()
            }
        };
        for axis in 0..2 {
            let ticks = if axis == 0 {
                (r.width() / 82.).clamp(1., 7.)
            } else {
                (r.height() / 40.).clamp(1., 8.)
            } as usize;
            for k in 0..=ticks {
                let t = k as f64 / ticks as f64;
                let value = lo[axis] + t * (hi[axis] - lo[axis]);
                let (at, align) = if axis == 0 {
                    let x = r.left() + r.width() * t as f32;
                    p.vline(x, r.y_range(), (1., grid));
                    (pos2(x, r.bottom() + 5.), Align2::CENTER_TOP)
                } else {
                    let y = r.bottom() - r.height() * t as f32;
                    p.hline(r.x_range(), y, (1., grid));
                    (pos2(r.left() - 6., y), Align2::RIGHT_CENTER)
                };
                p.text(at, align, label(value), FontId::monospace(10.), muted(ui));
            }
        }
        let cursor = response.hover_pos();
        let mut nearest = None;
        let mut distance = 16.;
        let mut line = Vec::new();
        let ink = accent(ui);
        let flush = |line: &mut Vec<egui::Pos2>| {
            if line.len() == 1 {
                p.circle_filled(line[0], 2.8, ink);
            }
            if line.len() > 1 {
                p.add(egui::Shape::line(std::mem::take(line), (1.65, ink)));
            }
            line.clear();
        };
        for (k, (a, b)) in points().enumerate() {
            if !a.is_finite() || !b.is_finite() {
                flush(&mut line);
                continue;
            }
            let pt = pos2(
                r.left() + r.width() * ((a - lo[0]) / (hi[0] - lo[0])) as f32,
                r.bottom() - r.height() * ((b - lo[1]) / (hi[1] - lo[1])) as f32,
            );
            if self.scatter || steps < 80 {
                p.circle_filled(pt, if steps > 1500 { 1.5 } else { 3.6 }, ink);
            }
            if !self.scatter {
                line.push(pt);
            }
            if let Some(mouse) = cursor {
                let d = pt.distance(mouse);
                if d < distance {
                    distance = d;
                    nearest = Some((pt, index(k) + 1, a, b));
                }
            }
        }
        flush(&mut line);
        if let Some((pt, i, a, b)) = nearest {
            p.circle_stroke(pt, 6., (1.5, ui.visuals().text_color()));
            response.on_hover_text_at_pointer(format!("Sample {i}\nX   {a}\nY   {b}"));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orientation_and_pairs() {
        for (h, w) in [(2, 79), (79, 2), (1, 79), (79, 1)] {
            let mut p = Plot::new(true);
            assert_eq!(p.configure(h, w), (h.min(w), 79));
            assert_eq!((p.x, p.y), if h.min(w) == 1 { (0, 1) } else { (1, 2) });
            assert_eq!(p.rows, Some(h < w));
        }
    }
}
