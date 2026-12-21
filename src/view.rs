use crate::data::{Frame, Pixels};
use egui::Vec2;
pub const FILTERS: [&str; 5] = ["Nearest", "Bilinear", "Bicubic", "Magic M3", "Lanczos 3"];
#[derive(Clone)]
pub struct View {
    /// Vertical / horizontal sample pitch before rotation.
    pub aspect: f32,
    pub rgb: [f32; 3],
    pub turns: u8,
    pub flip: [bool; 2],
    pub clipping: bool,
    /// Zoom in physical pixels per sample instead of multiples of the fitted size.
    pub absolute_zoom: bool,
    pub zoom: f32,
    pub pan: Vec2,
    pub range: [f32; 2],
    pub gamma: f32,
    pub palette: usize,
    pub filter: usize,
    pub lock: bool,
}
impl Default for View {
    fn default() -> Self {
        Self {
            aspect: 1.,
            rgb: [1.; 3],
            turns: 0,
            flip: [false; 2],
            clipping: false,
            absolute_zoom: false,
            zoom: 1.,
            pan: Vec2::ZERO,
            range: [0., 255.],
            gamma: 1.,
            palette: 0,
            filter: 0,
            lock: false,
        }
    }
}
impl View {
    pub fn actual_pixels(&mut self) {
        self.absolute_zoom = true;
        self.zoom = 1.;
        self.pan = Vec2::ZERO;
    }
    pub fn fit(&mut self) {
        self.absolute_zoom = false;
        self.zoom = 1.;
        self.pan = Vec2::ZERO;
    }
    fn stretch(&self) -> Vec2 {
        if self.turns % 2 == 0 {
            Vec2::new(1., self.aspect)
        } else {
            Vec2::new(self.aspect, 1.)
        }
    }
    pub fn image_point(&self, f: &Frame, size: Vec2, screen: Vec2) -> Vec2 {
        let p = self.params(f, size);
        (screen - Vec2::new(p[0], p[1])) / Vec2::new(p[2], p[15])
    }
    pub fn scale(&self, f: &Frame, size: Vec2) -> f32 {
        if self.absolute_zoom {
            return self.zoom;
        }
        let d = self.dim(f) * self.stretch();
        (size.x / d.x).min(size.y / d.y) * self.zoom
    }
    pub fn params(&self, f: &Frame, size: Vec2) -> [f32; 16] {
        let s = self.stretch() * self.scale(f, size);
        let o = (size - self.dim(f) * s) * 0.5 + self.pan;
        let o = if self.absolute_zoom && s == Vec2::splat(1.) {
            o.round()
        } else {
            o
        };
        [
            o.x,
            o.y,
            s.x,
            if s == Vec2::splat(1.) {
                0.
            } else {
                self.filter as f32
            },
            self.range[0],
            self.range[1],
            self.gamma,
            0.,
            self.palette as f32,
            0.,
            (self.turns + 4 * self.flip[0] as u8 + 8 * self.flip[1] as u8) as f32,
            self.clipping as u8 as f32,
            self.rgb[0],
            self.rgb[1],
            self.rgb[2],
            s.y,
        ]
    }
    pub fn dim(&self, f: &Frame) -> Vec2 {
        let d = Vec2::new(f.w as f32, f.h as f32);
        if self.turns % 2 == 0 {
            d
        } else {
            Vec2::new(d.y, d.x)
        }
    }
    pub fn source(&self, f: &Frame, mut q: Vec2) -> Option<usize> {
        let d = self.dim(f);
        if q.x < 0. || q.y < 0. || q.x >= d.x || q.y >= d.y {
            return None;
        }
        q = q.floor();
        if self.flip[0] {
            q.x = d.x - 1. - q.x;
        }
        if self.flip[1] {
            q.y = d.y - 1. - q.y;
        }
        let (x, y) = (q.x as usize, q.y as usize);
        let (w, h) = (f.w as usize, f.h as usize);
        let (x, y) = match self.turns {
            1 => (y, h - 1 - x),
            2 => (w - 1 - x, h - 1 - y),
            3 => (w - 1 - y, x),
            _ => (x, y),
        };
        Some(y * w + x)
    }
    pub fn rotate(&mut self, right: bool) {
        self.turns = (self.turns + if right { 1 } else { 3 }) % 4;
        self.flip.swap(0, 1);
    }
    pub fn colors(&self, c: [f32; 3]) -> [f32; 3] {
        let r = c[0];
        match self.palette {
            1 => c.map(|v| 1. - v),
            2 => [3. * r, 3. * r - 1., 3. * r - 2.],
            3 => [0., r, r * 0.45],
            4 => {
                let stops = [
                    [0.16, 0.10, 0.50],
                    [0.19, 0.36, 0.94],
                    [0.07, 0.66, 0.79],
                    [0.47, 0.79, 0.43],
                    [1., 0.92, 0.18],
                ];
                let t = r.clamp(0., 1.) * 4.;
                let i = (t as usize).min(3);
                std::array::from_fn(|k| {
                    stops[i][k] + (stops[i + 1][k] - stops[i][k]) * (t - i as f32)
                })
            }
            _ => c,
        }
    }
    pub fn display_pixel(&self, f: &Frame, q: Vec2) -> ([f32; 3], f32) {
        let [lo, hi] = self.range;
        let i = self.source(f, q).unwrap();
        let rgb = f.sample(i);
        let c = rgb.map(|v| ((v - lo) / (hi - lo)).clamp(0., 1.).powf(1. / self.gamma));
        let mut out = self.colors(c);
        if !f.scalar() {
            for (v, gain) in out.iter_mut().zip(self.rgb) {
                *v = (*v * gain).clamp(0., 1.);
            }
        }
        if self.clipping && rgb.iter().any(|v| *v >= hi) {
            out = [1., 0., 0.]
        }
        let alpha = match &f.data {
            Pixels::Linear(v) => v[4 * i + 3].clamp(0., 1.),
            Pixels::Wide(v) => v[4 * i + 3] as f32 / 65535.,
            Pixels::Color(v) => v[4 * i + 3] as f32 / 255.,
            _ => 1.,
        };
        (out, alpha)
    }
    pub fn copy_image(&self, f: &Frame, ctx: &egui::Context) -> bool {
        let d = self.dim(f);
        let (w, h) = (d.x as usize, d.y as usize);
        if w * h > 64 * 1024 * 1024 {
            return false;
        }
        let mut pixels = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let (rgb, alpha) = self.display_pixel(f, Vec2::new(x as f32, y as f32));
                let [r, g, b] = rgb.map(|v| (v.clamp(0., 1.) * 255. + 0.5) as u8);
                pixels.push(egui::Color32::from_rgba_unmultiplied(
                    r,
                    g,
                    b,
                    (alpha * 255. + 0.5) as u8,
                ));
            }
        }
        ctx.copy_image(egui::ColorImage {
            size: [w, h],
            pixels,
        });
        true
    }
    pub fn magnify(&mut self, factor: f32, anchor: Vec2) {
        let new = (self.zoom * factor).clamp(0.01, 512.);
        self.pan = anchor + (self.pan - anchor) * (new / self.zoom);
        self.zoom = new;
    }
}
// Fast, nearest-neighbour first paint before GPU pipelines become available.
pub fn preview(
    dst: &mut [u32],
    w: usize,
    h: usize,
    f: &Frame,
    v: &View,
    background: crate::prefs::Background,
) {
    let [ox, oy, s, _, lo, hi, .., sy] = v.params(f, Vec2::new(w as f32, h as f32));
    dst.fill(0x0c0f15);
    let gain = 255. / (hi - lo);
    let xs: Vec<_> = (0..w)
        .filter_map(|x| {
            let u = (x as f32 + 0.5 - ox) / s;
            (u >= 0. && u < f.w as f32).then_some((x, u as usize))
        })
        .collect();
    // The LUT is cheaper than repeating floating point normalization at every output pixel.
    let lut = if matches!(f.data, Pixels::Word(_)) && w * h > 131072 {
        Some(
            (0..65536)
                .map(|x| (((x as f32 - lo) * gain + 0.5) as u8) as u32 * 0x010101)
                .collect::<Vec<_>>(),
        )
    } else {
        None
    };
    for y in 0..h {
        let b = (y as f32 + 0.5 - oy) / sy;
        if b < 0. || b >= f.h as f32 {
            continue;
        }
        let base = b as usize * f.w as usize;
        let row = &mut dst[y * w..(y + 1) * w];
        if let (Pixels::Word(data), Some(table)) = (&f.data, &lut) {
            for &(x, a) in &xs {
                row[x] = table[data[base + a] as usize];
            }
            continue;
        }
        for &(x, a) in &xs {
            let i = base + a;
            if let Pixels::Linear(p) = &f.data {
                let a = p[i * 4 + 3].clamp(0., 1.);
                let ch = |j: usize, b: f32| {
                    ((a * ((p[i * 4 + j] - lo) * gain).clamp(0., 255.) + (1. - a) * b + 0.5) as u8)
                        as u32
                };
                let bg = if a < 1. {
                    background.level(x, y) as f32
                } else {
                    0.
                };
                row[x] = ch(0, bg) << 16 | ch(1, bg) << 8 | ch(2, bg);
            } else if let Pixels::Wide(p) = &f.data {
                let a = p[4 * i + 3] as f32 / 65535.;
                let ch = |j: usize, bg: f32| {
                    ((a * ((p[4 * i + j] as f32 - lo) * gain).clamp(0., 255.) + (1. - a) * bg + 0.5)
                        as u8) as u32
                };
                let bg = if a < 1. {
                    background.level(x, y) as f32
                } else {
                    0.
                };
                row[x] = ch(0, bg) << 16 | ch(1, bg) << 8 | ch(2, bg);
            } else if let Pixels::Color(p) = &f.data {
                let a = p[4 * i + 3] as u32;
                let ch = |j: usize, bg: u32| (a * p[4 * i + j] as u32 + (255 - a) * bg + 127) / 255;
                let bg = if a < 255 { background.level(x, y) } else { 0 };
                row[x] = ch(0, bg) << 16 | ch(1, bg) << 8 | ch(2, bg);
            } else {
                let z = ((f.sample(i)[0] - lo) * gain + 0.5) as u8;
                row[x] = z as u32 * 0x010101;
            }
        }
    }
}
