//! One timer per pending image, with no animation loop or GPU dependency.
use super::*;
const GRACE: Duration = Duration::from_millis(160);

#[derive(Default)]
pub struct Loading {
    deadline: Option<Instant>,
    visible: bool,
    icon: Option<egui::TextureHandle>,
}
impl Loading {
    pub fn begin(&mut self, now: Instant) {
        // Rapid scrubbing and replacement requests share the outstanding wait.
        if !self.visible && self.deadline.is_none() {
            self.deadline = Some(now + GRACE);
        }
    }
    pub fn finish(&mut self) {
        self.deadline = None;
        self.visible = false;
    }
    pub fn tick(&mut self, now: Instant) -> bool {
        if self.deadline.is_some_and(|t| now >= t) {
            self.deadline = None;
            self.visible = true;
            return true;
        }
        false
    }
    pub fn deadline(&self) -> Option<Instant> {
        self.deadline
    }

    // Cold start: the first image may still be decoding before the GPU exists.
    #[cfg(any(test, not(target_os = "macos")))]
    pub fn cpu(&self, b: &mut [u32], w: usize, h: usize) {
        if !self.visible || w < 32 || h < 48 {
            return;
        }
        let Ok(img) = image::load_from_memory(include_bytes!("caption.png")) else {
            return;
        };
        let icon = img.to_rgba8();
        let top = (h - 48) / 2;
        let left = (w - 32) / 2;
        for (x, y, p) in icon.enumerate_pixels() {
            let [r, g, bv, a] = p.0;
            if a > 127 {
                b[(top + y as usize) * w + left + x as usize] = u32::from_be_bytes([0, r, g, bv]);
            }
        }
        for dx in [5, 14, 23] {
            for y in top + 40..top + 44 {
                let i = y * w + left + dx;
                b[i..i + 4].fill(0xffcc53);
            }
        }
    }
    pub fn overlay(&mut self, ctx: &egui::Context) {
        if !self.visible {
            return;
        }
        let tex = self.icon.get_or_insert_with(|| {
            let img = image::load_from_memory(include_bytes!("icon.png"))
                .expect("embedded icon")
                .into_rgba8();
            ctx.load_texture(
                "loading-icon",
                egui::ColorImage::from_rgba_unmultiplied(
                    [img.width() as usize, img.height() as usize],
                    img.as_raw(),
                ),
                egui::TextureOptions::LINEAR,
            )
        });
        let p = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            "image-loading".into(),
        ));
        let center = ctx.screen_rect().center();
        let r = egui::Rect::from_center_size(center, vec2(126., 46.));
        p.rect_filled(r, 5., egui::Color32::from_rgb(23, 32, 48));
        p.rect_stroke(
            r,
            5.,
            (1., egui::Color32::from_rgb(104, 124, 151)),
            egui::StrokeKind::Inside,
        );
        p.image(
            tex.id(),
            egui::Rect::from_center_size(center - vec2(38., 0.), Vec2::splat(26.)),
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
            egui::Color32::WHITE,
        );
        p.text(
            center + vec2(16., 0.),
            egui::Align2::CENTER_CENTER,
            "Loading…",
            egui::FontId::proportional(14.),
            egui::Color32::WHITE,
        );
    }
}

#[test]
fn delayed_and_cancelable() {
    let mut l = Loading::default();
    let t = Instant::now();
    l.begin(t);
    assert!(!l.tick(t + Duration::from_millis(70)));
    l.finish();
    assert!(!l.tick(t + GRACE));
    l.begin(t);
    l.begin(t + Duration::from_millis(100));
    assert!(l.tick(t + GRACE));
    assert!(!l.tick(t + GRACE));
    let mut pixels = [0; 96 * 96];
    l.cpu(&mut pixels, 96, 96);
    assert!(pixels.contains(&0xffcc53));
    l.finish();
    assert!(!l.visible && l.deadline().is_none());
}
