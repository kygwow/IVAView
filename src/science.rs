use super::*;
use data::science::{Channel, Layout};

pub type Request = (usize, u64, Option<Vec<Channel>>, Option<mat::Selection>);
#[derive(Default)]
pub struct Science {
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
    pub fn scientific_controls(&mut self, ui: &mut egui::Ui) {
        let Some(l) = self.sci.axes.as_mut() else {
            return;
        };
        let raw = if self.sci.mix {
            self.page * l.c + self.sci.channel
        } else {
            self.page
        };
        let mut xyz = l.coords(raw);
        let old = xyz;
        let title = if l.kind == "OME RGB" {
            format!("OME RGB    /    Z {}    T {}", l.z, l.t)
        } else {
            format!("{}    /    Z {}    C {}    T {}", l.kind, l.z, l.c, l.t)
        };
        crate::ui::section(ui, &title);
        ui.spacing_mut().slider_width = 144.;
        for (axis, (label, n)) in [("Z", l.z), ("C", l.c), ("T", l.t)].into_iter().enumerate() {
            if n < 2 || axis == 1 && self.sci.mix {
                continue;
            }
            let mut pos = xyz[axis] + 1;
            ui.add(egui::Slider::new(&mut pos, 1..=n).text(label));
            xyz[axis] = pos - 1;
        }
        let page = if self.sci.mix {
            l.index(xyz) / l.c
        } else {
            l.index(xyz)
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
                            changed |= ui.checkbox(&mut ch.enabled, &ch.name).changed();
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
                            ui.horizontal(|ui| {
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
