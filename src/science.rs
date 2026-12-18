use super::*;
use data::reslice::Plane;
use data::science::{Channel, Layout};

pub type Request = (
    usize,
    u64,
    Option<Vec<Channel>>,
    Option<mat::Selection>,
    Plane,
);
#[derive(Default)]
pub struct Science {
    pub voxels: Voxels,
    pub plane: Plane,
    pub dims: [usize; 3],
    pub cursor: [usize; 3],
    pub latest: Arc<std::sync::atomic::AtomicU64>,
    pub recent: std::collections::VecDeque<(usize, std::sync::Weak<Frame>)>,
    pub axes: Option<Layout>,
    pub mix: bool,
    pub channel: usize,
    pub ticket: u64,
    pub limits: [f32; 2],
    pub pass: u32,
    pub timing: bool,
}
impl App {
    pub fn send_plane(&mut self) {
        self.sci.ticket += 1;
        self.sci
            .latest
            .store(self.sci.ticket, std::sync::atomic::Ordering::Relaxed);
        // Reuse live planes without a worker round trip or extending their cache lifetime.
        if !self.sci.mix {
            if let Some(f) = self
                .sci
                .recent
                .iter()
                .find(|(i, _)| *i == self.page)
                .and_then(|(_, p)| p.upgrade())
            {
                let _ = self.proxy.send_event(Msg::Frame(
                    self.generation,
                    self.page,
                    self.sci.ticket,
                    f,
                    0.,
                ));
                return;
            }
        }
        let mix = if self.sci.mix {
            self.sci.axes.as_ref().map(|l| l.channels.clone())
        } else {
            None
        };
        if let Some(tx) = &self.request {
            if tx
                .send((
                    self.page,
                    self.sci.ticket,
                    mix,
                    self.mat.as_ref().and_then(|m| m.selected.clone()),
                    self.sci.plane,
                ))
                .is_ok()
            {
                self.tools.loading.begin(Instant::now());
            } else {
                self.tools.loading.finish();
            }
        }
    }
    pub fn change_mix(&mut self, on: bool) {
        let Some(l) = &self.sci.axes else { return };
        if l.c < 2 || on == self.sci.mix {
            return;
        }
        self.playing = false;
        if on {
            self.sci.channel = self.page % l.c;
            self.page /= l.c;
            self.shown /= l.c;
            self.count /= l.c;
            self.view.palette = 0;
            self.view.gamma = 1.;
        } else {
            self.page = self.page * l.c + self.sci.channel;
            self.shown = self.shown * l.c + self.sci.channel;
            self.count *= l.c;
        }
        self.sci.mix = on;
        self.view.lock = false;
        self.send_plane();
        self.show_stack();
    }
    pub fn permute_stack(&mut self, plane: Plane) {
        let s = &mut self.sci;
        if plane == s.plane || s.dims.contains(&0) {
            return;
        }
        let c = s.axes.as_ref().filter(|_| !s.mix).map_or(1, |l| l.c);
        let old = s.plane.axes()[2];
        let axis = plane.axes()[2];
        let t = self.page / c / s.dims[old];
        s.cursor[old] = self.page / c % s.dims[old];
        self.count = self.count / s.dims[old] * s.dims[axis];
        self.page = (t * s.dims[axis] + s.cursor[axis]) * c + self.page % c;
        self.shown = self.page;
        s.plane = plane;
        self.view.aspect = s.voxels.aspect(plane).unwrap_or(1.);
        s.recent.clear();
        self.view.fit();
        self.playing = false;
        self.error.clear();
        self.send_plane();
        self.show_stack();
    }
    pub fn permute_controls(&mut self, ui: &mut egui::Ui) {
        if self.mat.is_some() || self.sci.timing || self.sci.dims[2] < 2 {
            return;
        }
        let mut plane = self.sci.plane;
        ui.horizontal(|ui| {
            ui.label("Permute");
            egui::ComboBox::from_id_salt("stack-plane")
                .width(148.)
                .selected_text(plane_label(plane))
                .show_ui(ui, |ui| {
                    for p in Plane::ALL {
                        ui.selectable_value(&mut plane, p, plane_label(p));
                    }
                });
        });
        self.permute_stack(plane);
        self.sci.voxels.controls(ui, plane);
        let aspect = self.sci.voxels.aspect(plane).unwrap_or(1.);
        if self.view.aspect != aspect {
            self.view.aspect = aspect;
            self.view.fit();
        }
        if self.sci.axes.is_none() {
            let mut slice = self.page + 1;
            if ui
                .add(egui::Slider::new(&mut slice, 1..=self.count).text(axis_label(plane)))
                .changed()
            {
                self.seek(slice - 1)
            }
        }
    }
    pub fn scientific_controls(&mut self, ui: &mut egui::Ui) {
        let Some(l) = self.sci.axes.as_mut() else {
            return;
        };
        let raw = if self.sci.mix {
            self.page * l.c + self.sci.channel
        } else {
            self.page
        };
        let plane = self.sci.plane;
        let depth = self.sci.dims[plane.axes()[2]];
        let mut xyz = [raw / l.c % depth, raw % l.c, raw / l.c / depth];
        let old = xyz;
        let title = if l.kind == "OME RGB" {
            format!("OME RGB    /    Z {}    T {}", l.z, l.t)
        } else {
            format!("{}    /    Z {}    C {}    T {}", l.kind, l.z, l.c, l.t)
        };
        crate::ui::section(ui, &title);
        ui.spacing_mut().slider_width = 144.;
        for (axis, (label, n)) in [(axis_label(plane), depth), ("C", l.c), ("T", l.t)]
            .into_iter()
            .enumerate()
        {
            if n < 2 || axis == 1 && self.sci.mix {
                continue;
            }
            let mut pos = xyz[axis] + 1;
            ui.add(egui::Slider::new(&mut pos, 1..=n).text(label));
            xyz[axis] = pos - 1;
        }
        let offset = xyz[2] * depth + xyz[0];
        let page = if self.sci.mix {
            offset
        } else {
            offset * l.c + xyz[1]
        };
        let mut mix = self.sci.mix;
        let mut changed = false;
        if l.c > 1 {
            ui.checkbox(&mut mix, "Composite channels");
            if !mix {
                ui.colored_label(crate::ui::accent(ui), &l.channels[xyz[1]].name);
            }
            if mix {
                for (i, ch) in l.channels.iter_mut().enumerate() {
                    ui.push_id(i, |ui| {
                        ui.horizontal(|ui| {
                            changed |= ui.checkbox(&mut ch.enabled, "").changed();
                            ui.add_sized([108., 20.], egui::Label::new(&ch.name).truncate())
                                .on_hover_text(&ch.name);
                            changed |= ui.color_edit_button_srgb(&mut ch.color).changed();
                            let mut auto = ch.range.is_none();
                            if ui.checkbox(&mut auto, "Auto").changed() {
                                ch.range = (!auto).then_some(self.sci.limits);
                                changed = true;
                            }
                        });
                        if let Some(r) = &mut ch.range {
                            let prev = *r;
                            let speed = ((r[1] - r[0]) / 500.).max(1e-7) as f64;
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Low");
                                ui.add(egui::DragValue::new(&mut r[0]).speed(speed));
                                ui.label("High");
                                ui.add(egui::DragValue::new(&mut r[1]).speed(speed));
                            });
                            if r[0] >= r[1] || !r.iter().all(|x| x.is_finite()) {
                                *r = prev
                            }
                            changed |= prev != *r;
                        }
                    });
                }
                ui.small("Additive RGB preview · original channels preserved");
            }
        }
        if mix != self.sci.mix {
            self.change_mix(mix)
        } else if xyz != old {
            self.seek(page)
        } else if changed {
            self.send_plane()
        }
    }
    pub fn frame_interval(&self) -> Duration {
        if self.sci.timing {
            if let Some(f) = &self.frame {
                if f.delay != 0 {
                    return Duration::from_millis(f.delay as u64);
                }
            }
        }
        Duration::from_secs_f32(1. / self.fps)
    }
}

fn axis_label(p: Plane) -> &'static str {
    ["X", "Y", "Z"][p.axes()[2]]
}
fn plane_label(p: Plane) -> String {
    format!("{p:?}    /    {} slices", axis_label(p))
}

#[derive(Default)]
pub struct Voxels {
    original: [Option<f32>; 3],
    values: [String; 3],
    pub physical: bool,
    pub editing: bool,
}
impl Voxels {
    pub fn load(&mut self, spacing: [Option<f32>; 3]) {
        self.original = spacing;
        self.values = spacing.map(|v| v.map(|x| x.to_string()).unwrap_or_default());
    }
    fn pitch(&self, i: usize) -> Option<f32> {
        self.values[i]
            .trim()
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite() && *v > 0.)
    }
    fn aspect(&self, p: Plane) -> Option<f32> {
        if !self.physical {
            return Some(1.);
        }
        let [x, y, _] = p.axes();
        let r = self.pitch(y)? / self.pitch(x)?;
        (r.is_finite() && r > 0.).then_some(r)
    }
    fn controls(&mut self, ui: &mut egui::Ui, p: Plane) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.physical, false, "Pixels");
            if ui
                .selectable_value(&mut self.physical, true, "Physical")
                .clicked()
                && self.aspect(p).is_none()
            {
                self.editing = true;
            }
            ui.toggle_value(&mut self.editing, "Spacing");
        });
        if self.editing {
            ui.horizontal(|ui| {
                ui.label("Voxel spacing (µm)");
                if ui
                    .small_button("Reset")
                    .on_hover_text("Restore file metadata")
                    .clicked()
                {
                    self.load(self.original);
                }
            });
            ui.columns(3, |cols| {
                for (i, col) in cols.iter_mut().enumerate() {
                    col.label(["X", "Y", "Z"][i]);
                    col.add(
                        egui::TextEdit::singleline(&mut self.values[i])
                            .desired_width(60.)
                            .hint_text("—")
                            .char_limit(18),
                    );
                }
            });
        }
        if self.physical {
            let [x, y, _] = p.axes();
            if let Some(ratio) = self.aspect(p) {
                ui.small(format!(
                    "{} × {} µm   ·   1 : {:.4}",
                    self.values[x], self.values[y], ratio
                ));
            } else {
                let missing = [x, y]
                    .into_iter()
                    .filter(|&i| self.pitch(i).is_none())
                    .map(|i| ["X", "Y", "Z"][i])
                    .collect::<Vec<_>>()
                    .join(", ");
                ui.colored_label(
                    crate::ui::accent(ui),
                    format!("Using pixels. Enter positive spacing for {missing}."),
                );
            }
        }
    }
}
#[test]
fn manual_spacing_and_missing_axes() {
    let mut v = Voxels::default();
    v.load([Some(0.25), Some(0.5), None]);
    assert_eq!(v.aspect(Plane::XY), Some(1.));
    v.physical = true;
    assert_eq!(v.aspect(Plane::XY), Some(2.));
    assert_eq!(v.aspect(Plane::XZ), None);
    v.values[2] = "5".into();
    assert_eq!(v.aspect(Plane::XZ), Some(20.));
    assert_eq!(v.aspect(Plane::ZY), Some(0.1));
    for bad in ["0", "-1", "NaN", "inf", ""] {
        v.values[2] = bad.into();
        assert_eq!(v.aspect(Plane::YZ), None);
    }
}
