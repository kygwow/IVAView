//! Non-destructive editing of a snapshot of the displayed plane.
use super::*;
use egui::{Color32, Pos2, Rect};
use image::{Rgba, RgbaImage};
use std::path::Path;

const MAX_PIXELS: u64 = 64 * 1024 * 1024;
#[derive(Clone)]
struct Edit {
    frame: Arc<Frame>,
    view: View,
    crop: [u32; 4], // origin and extent in oriented pixels
    output: [u32; 2],
    brightness: f32,
    contrast: f32,
}
impl Edit {
    fn dimensions(&self) -> [u32; 2] {
        let d = self.view.dim(&self.frame);
        [d.x as u32, d.y as u32]
    }
    fn reset_crop(&mut self) {
        let [w, h] = self.dimensions();
        self.crop = [0, 0, w, h];
        self.output = [w, h];
    }
    fn rotate(&mut self, right: bool) {
        let [w, h] = self.dimensions();
        let [x, y, a, b] = self.crop;
        self.crop = if right {
            [h - y - b, x, b, a]
        } else {
            [y, w - x - a, b, a]
        };
        self.view.rotate(right);
        self.output.swap(0, 1);
    }
    fn select(&mut self, start: Pos2, end: Pos2, rect: Rect) {
        let [w, h] = self.dimensions();
        let pos = |p: Pos2| {
            ((p - rect.min) / rect.size()).clamp(Vec2::ZERO, Vec2::splat(1.))
                * vec2(w as f32, h as f32)
        };
        let (a, b) = (pos(start), pos(end));
        let lo = a.min(b).floor();
        let hi = a.max(b).ceil();
        if hi.x > lo.x && hi.y > lo.y {
            self.crop = [
                lo.x as u32,
                lo.y as u32,
                (hi.x - lo.x) as u32,
                (hi.y - lo.y) as u32,
            ];
            self.output = [self.crop[2], self.crop[3]];
        }
    }
    fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let (rgb, a) = self
            .view
            .display_pixel(&self.frame, vec2(x as f32, y as f32));
        let [r, g, b] = rgb.map(|c| {
            ((((c - 0.5) * self.contrast + 0.5 + self.brightness).clamp(0., 1.)) * 255. + 0.5) as u8
        });
        [r, g, b, (a * 255. + 0.5) as u8]
    }
    fn preview(&self) -> egui::ColorImage {
        let [w, h] = self.dimensions();
        let scale = (768. / w as f32).min(576. / h as f32).min(1.);
        let (a, b) = (
            (w as f32 * scale).round().max(1.) as u32,
            (h as f32 * scale).round().max(1.) as u32,
        );
        let img = RgbaImage::from_fn(a, b, |x, y| {
            Rgba(self.pixel(
                (x as u64 * w as u64 / a as u64) as u32,
                (y as u64 * h as u64 / b as u64) as u32,
            ))
        });
        egui::ColorImage::from_rgba_unmultiplied([a as usize, b as usize], img.as_raw())
    }
    fn save(&self, path: &Path) -> data::Result<()> {
        let [x, y, w, h] = self.crop;
        let [a, b] = self.output;
        if a == 0
            || b == 0
            || u64::from(w) * u64::from(h) > MAX_PIXELS
            || u64::from(a) * u64::from(b) > MAX_PIXELS
            || u64::from(w) * u64::from(b) > MAX_PIXELS
        {
            return Err("Image too large. Reduce the crop or output size.".into());
        }
        let im = RgbaImage::from_fn(w, h, |i, j| Rgba(self.pixel(x + i, y + j)));
        let im = if [w, h] == self.output {
            im
        } else {
            image::imageops::resize(&im, a, b, image::imageops::FilterType::Lanczos3)
        };
        let mut temp = tempfile::NamedTempFile::new_in(path.parent().ok_or("Missing folder")?)?;
        im.write_to(temp.as_file_mut(), image::ImageFormat::Png)?;
        temp.persist_noclobber(path)?;
        Ok(())
    }
}
pub struct Editor {
    edit: Edit,
    preview: Option<egui::TextureHandle>,
    linked: bool,
    start: Option<Pos2>,
    filename: String,
    warning: String,
}
impl App {
    pub fn start_edit(&mut self) {
        let Some(frame) = self.frame.clone() else {
            return;
        };
        if self.tools.exporting {
            return self.flash("Saving PNG…");
        }
        self.playing = false;
        self.tools.slides = None;
        self.tools.hold = false;
        self.tools.show = false;
        let mut view = self.view.clone();
        view.clipping = false;
        let mut edit = Edit {
            frame,
            view,
            crop: [0; 4],
            output: [0; 2],
            brightness: 0.,
            contrast: 1.,
        };
        edit.reset_crop();
        let source = self
            .tools
            .archive
            .as_ref()
            .map_or(self.file.as_path(), |s| Path::new(s.name()));
        let stem = source.file_stem().unwrap_or_default().to_string_lossy();
        let page = if self.count > 1 {
            format!("-{:04}", self.shown + 1)
        } else {
            String::new()
        };
        self.tools.editor = Some(Editor {
            edit,
            preview: None,
            linked: true,
            start: None,
            filename: format!("{stem}{page}-edited.png"),
            warning: String::new(),
        });
    }
    pub fn edit_ui(&mut self, ctx: &egui::Context) {
        let editor = self.tools.editor.as_mut().unwrap();
        let e = &mut editor.edit;
        let mut close = false;
        let mut save = false;
        egui::SidePanel::right("edit-controls")
            .exact_width(235.)
            .resizable(false)
            .frame(ui::card(ctx).inner_margin(16))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("Edit image");
                    ui.small("Current frame  /  8-bit PNG");
                    ui::section(ui, "CROP & ROTATE");
                    ui.label("Drag over the preview to crop.");
                    ui.horizontal_wrapped(|ui| {
                        for (label, right) in [("Left 90°", false), ("Right 90°", true)] {
                            if ui.button(label).clicked() {
                                e.rotate(right);
                                editor.preview = None;
                            }
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .button("Full frame")
                            .on_hover_text("Clear crop and restore full size")
                            .clicked()
                        {
                            e.reset_crop();
                        }
                        let [x, y, w, h] = e.crop;
                        ui.small(format!("{w} × {h} px"))
                            .on_hover_text(format!("Crop origin   x {x}   y {y}"));
                    });
                    ui::section(ui, "OUTPUT SIZE");
                    ui.horizontal(|ui| {
                        for i in 0..2 {
                            if i == 1 {
                                ui.label("×");
                            }
                            if ui
                                .add(
                                    egui::DragValue::new(&mut e.output[i])
                                        .range(1..=100000)
                                        .suffix(" px"),
                                )
                                .changed()
                                && editor.linked
                            {
                                e.output[1 - i] = (e.output[i] as f64 * e.crop[3 - i] as f64
                                    / e.crop[2 + i] as f64)
                                    .round()
                                    .max(1.)
                                    as u32;
                            }
                        }
                    });
                    if ui
                        .checkbox(&mut editor.linked, "Lock aspect ratio")
                        .changed()
                        && editor.linked
                    {
                        e.output = [e.crop[2], e.crop[3]];
                    }
                    ui::section(ui, "TONE");
                    ui.label("Brightness");
                    let b =
                        ui.add(egui::Slider::new(&mut e.brightness, -1.0..=1.0).fixed_decimals(2));
                    ui.label("Contrast");
                    let c = ui.add(egui::Slider::new(&mut e.contrast, 0.0..=3.0).fixed_decimals(2));
                    if b.changed() || c.changed() {
                        editor.preview = None;
                    }
                    if ui.button("Reset tone").clicked() {
                        e.brightness = 0.;
                        e.contrast = 1.;
                        editor.preview = None;
                    }
                    ui.add_space(14.);
                    ui.separator();
                    save = ui
                        .add_sized(
                            [ui.available_width(), 34.],
                            egui::Button::new(
                                egui::RichText::new("Save PNG copy…")
                                    .strong()
                                    .color(Color32::from_rgb(15, 28, 55)),
                            )
                            .fill(ui::GOLD),
                        )
                        .clicked();
                    close = ui.button("Cancel    Esc").clicked();
                    if !editor.warning.is_empty() {
                        ui.colored_label(ui::accent(ui), &editor.warning);
                    }
                });
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            let tex = editor.preview.get_or_insert_with(|| {
                ctx.load_texture("edit-preview", e.preview(), egui::TextureOptions::LINEAR)
            });
            let size = ui.available_size() - Vec2::splat(28.);
            if size.min_elem() <= 0. {
                return;
            }
            let d = e.view.dim(&e.frame);
            let r = Rect::from_center_size(ui.max_rect().center(), d * (size / d).min_elem());
            let response = ui
                .allocate_rect(r, egui::Sense::drag())
                .on_hover_cursor(egui::CursorIcon::Crosshair);
            if response.drag_started() {
                editor.start = ctx.input(|i| i.pointer.press_origin());
            }
            if response.dragged() || response.drag_stopped() {
                if let (Some(a), Some(b)) = (editor.start, response.interact_pointer_pos()) {
                    e.select(a, b, r);
                }
            }
            let p = ui.painter();
            p.rect_filled(r, 0., Color32::from_gray(66));
            p.image(
                tex.id(),
                r,
                Rect::from_min_max(Pos2::ZERO, egui::pos2(1., 1.)),
                Color32::WHITE,
            );
            let [x, y, w, h] = e.crop;
            let a = r.min + vec2(x as f32, y as f32) / d * r.size();
            let b = a + vec2(w as f32, h as f32) / d * r.size();
            for (min, max) in [
                (r.min, egui::pos2(r.right(), a.y)),
                (egui::pos2(r.left(), b.y), r.max),
                (egui::pos2(r.left(), a.y), egui::pos2(a.x, b.y)),
                (egui::pos2(b.x, a.y), egui::pos2(r.right(), b.y)),
            ] {
                p.rect_filled(
                    Rect::from_min_max(min, max),
                    0.,
                    Color32::from_black_alpha(150),
                );
            }
            p.rect_stroke(
                Rect::from_min_max(a, b).expand(1.5),
                0.,
                (1., egui::Color32::from_rgb(14, 30, 56)),
                egui::StrokeKind::Outside,
            );
            p.rect_stroke(
                Rect::from_min_max(a, b),
                0.,
                (1.5, ui::GOLD),
                egui::StrokeKind::Outside,
            );
        });
        if save && !self.tools.exporting {
            if let Some(mut path) = rfd::FileDialog::new()
                .add_filter("8-bit PNG", &["png"])
                .set_directory(self.file.parent().unwrap_or(Path::new(".")))
                .set_file_name(&editor.filename)
                .save_file()
            {
                if !path
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("png"))
                {
                    path.set_extension("png");
                }
                if path.exists() {
                    editor.warning = "Choose a new filename. Existing files are protected.".into();
                    return;
                }
                let job = e.clone();
                let proxy = self.proxy.clone();
                self.tools.exporting = true;
                std::thread::spawn(move || {
                    let result = job
                        .save(&path)
                        .map(|_| path)
                        .map_err(|e| format!("PNG save failed: {e}"));
                    let _ = proxy.send_event(Msg::Export(result));
                });
                close = true;
            }
        }
        if close {
            self.tools.editor = None;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crop_rotate_and_save_copy() {
        let dir = tempfile::tempdir().unwrap();
        let frame =
            Arc::new(Frame::new(3, 2, data::Pixels::Gray(vec![0, 25, 50, 75, 100, 125])).unwrap());
        let mut e = Edit {
            frame,
            view: View::default(),
            crop: [0; 4],
            output: [0; 2],
            brightness: 0.,
            contrast: 1.,
        };
        e.select(
            egui::pos2(33., 21.),
            egui::pos2(10., 0.),
            Rect::from_min_size(Pos2::ZERO, vec2(30., 20.)),
        );
        assert_eq!(e.crop, [1, 0, 2, 2]);
        e.rotate(true);
        let path = dir.path().join("test.png");
        e.save(&path).unwrap();
        assert!(e.save(&path).is_err());
        let img = image::open(path).unwrap();
        assert_eq!(img.color(), image::ColorType::Rgba8);
        assert_eq!(img.to_luma8().into_raw(), [100, 25, 125, 50]);
        e.rotate(false);
        assert_eq!(e.crop, [1, 0, 2, 2]);
        e.output = [7, 5];
        e.contrast = 0.;
        e.brightness = 0.5;
        let path = dir.path().join("resize.png");
        e.save(&path).unwrap();
        let img = image::open(path).unwrap().to_rgba8();
        assert_eq!(img.dimensions(), (7, 5));
        assert!(img.pixels().all(|p| p.0 == [255; 4]));
    }
    #[test]
    fn respects_16_bit_display_and_alpha() {
        let frame =
            Arc::new(Frame::new(1, 1, data::Pixels::Wide(vec![1000, 1500, 2000, 32896])).unwrap());
        let e = Edit {
            frame,
            view: View {
                range: [1000., 2000.],
                ..Default::default()
            },
            crop: [0, 0, 1, 1],
            output: [1, 1],
            brightness: 0.,
            contrast: 1.,
        };
        assert_eq!(e.pixel(0, 0), [0, 128, 255, 128]);
    }
}
