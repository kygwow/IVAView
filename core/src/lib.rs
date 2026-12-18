use std::{collections::VecDeque, fs::File, io::BufReader, path::Path, sync::Arc};
use tiff::{
    decoder::{Decoder, DecodingResult},
    ColorType,
};
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
mod formats;
pub mod preview;
pub mod reslice;
pub mod science;
mod spacing;
pub use formats::*;
#[cfg(not(windows))]
mod portable;
#[cfg(windows)]
mod windows;
#[cfg(not(windows))]
use portable::extended;
#[cfg(windows)]
use windows::extended;
type Reader = Box<dyn FnMut(usize) -> Result<Frame> + Send>;
pub enum Pixels {
    Linear(Vec<f32>),
    Gray(Vec<u8>),
    Word(Vec<u16>),
    Float(Vec<f32>),
    Color(Vec<u8>),
    Wide(Vec<u16>),
}
pub struct Frame {
    pub w: u32,
    pub h: u32,
    pub data: Pixels,
    // GPU upload pads RGB to RGBA. Retain the source layout for labels and OME indexing.
    packed_rgb: bool,
    pub delay: u32,
    pub passes: u32,
    pub tags: Vec<(&'static str, String)>,
    pub bounds: [f32; 2],
    pub auto: [f32; 2],
}
impl Frame {
    pub fn bytes(&self) -> &[u8] {
        match &self.data {
            Pixels::Gray(v) | Pixels::Color(v) => v,
            Pixels::Word(v) | Pixels::Wide(v) => bytemuck::cast_slice(v),
            Pixels::Linear(v) | Pixels::Float(v) => bytemuck::cast_slice(v),
        }
    }
    pub fn label(&self) -> &'static str {
        match self.data {
            Pixels::Gray(_) => "Gray 8",
            Pixels::Word(_) => "Gray 16",
            Pixels::Float(_) => "Float 32",
            Pixels::Linear(_) => "RGBA float",
            Pixels::Color(_) if self.packed_rgb => "RGB 8",
            Pixels::Wide(_) if self.packed_rgb => "RGB 16",
            Pixels::Color(_) => "RGBA 8",
            Pixels::Wide(_) => "RGBA 16",
        }
    }
    pub fn sample(&self, i: usize) -> [f32; 3] {
        match &self.data {
            Pixels::Gray(v) => [v[i] as f32; 3],
            Pixels::Word(v) => [v[i] as f32; 3],
            Pixels::Float(v) => [v[i]; 3],
            Pixels::Linear(v) => [v[4 * i], v[4 * i + 1], v[4 * i + 2]],
            Pixels::Wide(v) => [v[4 * i] as f32, v[4 * i + 1] as f32, v[4 * i + 2] as f32],
            Pixels::Color(v) => [v[4 * i] as f32, v[4 * i + 1] as f32, v[4 * i + 2] as f32],
        }
    }
    pub fn new(w: u32, h: u32, data: Pixels) -> Result<Self> {
        let n = w as usize * h as usize;
        if n == 0
            || n != match &data {
                Pixels::Gray(v) => v.len(),
                Pixels::Word(v) => v.len(),
                Pixels::Float(v) => v.len(),
                Pixels::Linear(v) => v.len() / 4,
                Pixels::Color(v) => v.len() / 4,
                Pixels::Wide(v) => v.len() / 4,
            }
        {
            return Err("Invalid plane size".into());
        }
        let bounds = match data {
            Pixels::Word(_) | Pixels::Wide(_) => [0., 65535.],
            Pixels::Float(_) | Pixels::Linear(_) => [0., 1.],
            _ => [0., 255.],
        };
        let mut f = Self {
            tags: vec![],
            packed_rgb: false,
            delay: 0,
            passes: 1,
            w,
            h,
            data,
            bounds,
            auto: bounds,
        };
        if matches!(f.data, Pixels::Word(_) | Pixels::Float(_)) {
            let mut lo = f32::INFINITY;
            let mut hi = f32::NEG_INFINITY;
            let step = if matches!(f.data, Pixels::Float(_)) {
                1
            } else {
                (n / 100000).max(1)
            };
            for i in (0..n).step_by(step) {
                let v = f.sample(i)[0];
                if v.is_finite() {
                    lo = lo.min(v);
                    hi = hi.max(v)
                }
            }
            if matches!(f.data, Pixels::Float(_)) && lo.is_finite() {
                f.bounds = if lo < hi {
                    [lo, hi]
                } else {
                    [lo.min(0.), hi.max(1.)]
                };
            }
            f.auto = if lo < hi { [lo, hi] } else { f.bounds };
        }
        if let Pixels::Linear(x) = &f.data {
            let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
            for px in x.chunks_exact(4) {
                for &v in &px[..3] {
                    if v.is_finite() {
                        lo = lo.min(v);
                        hi = hi.max(v)
                    }
                }
            }
            if lo < hi {
                f.bounds = [lo, hi];
                f.auto = f.bounds;
            }
        }
        Ok(f)
    }
}
type Tif = Decoder<BufReader<File>>;
fn tiff_frame(d: &mut Tif) -> Result<Frame> {
    let (w, h) = d.dimensions()?;
    let color = d.colortype()?;
    let pixels = match (color, d.read_image()?) {
        (ColorType::Gray(8), DecodingResult::U8(v)) => Pixels::Gray(v),
        (ColorType::Gray(16), DecodingResult::U16(v)) => Pixels::Word(v),
        (ColorType::Gray(32), DecodingResult::F32(v)) => Pixels::Float(v),
        (ColorType::RGBA(16), DecodingResult::U16(v)) => Pixels::Wide(v),
        (ColorType::RGB(16), DecodingResult::U16(v)) => Pixels::Wide(
            v.chunks_exact(3)
                .flat_map(|x| [x[0], x[1], x[2], 65535])
                .collect(),
        ),
        (ColorType::RGBA(8), DecodingResult::U8(v)) => Pixels::Color(v),
        (ColorType::RGB(8), DecodingResult::U8(v)) => Pixels::Color(
            v.chunks_exact(3)
                .flat_map(|x| [x[0], x[1], x[2], 255])
                .collect(),
        ),
        _ => return Err("Unsupported TIFF pixel type".into()),
    };
    let mut frame = Frame::new(w, h, pixels)?;
    frame.packed_rgb = matches!(color, ColorType::RGB(_));
    use tiff::tags::Tag;
    for (tag, label) in [
        (Tag::Make, "Make"),
        (Tag::Model, "Model"),
        (Tag::Software, "Software"),
        (Tag::DateTime, "Time"),
        (Tag::ImageDescription, "Description"),
    ] {
        if let Ok(value) = d.get_tag_ascii_string(tag) {
            frame.tags.push((label, value.chars().take(768).collect()));
        }
    }
    Ok(frame)
}
pub struct Stack {
    pub spacing: [Option<f32>; 3],
    pub layout: Option<science::Layout>,
    reader: Option<Reader>,
    indexed: bool,
    decoder: Option<Tif>,
    pub count: usize,
    pub budget: usize,
    cache: VecDeque<(usize, Arc<Frame>)>,
}
impl Stack {
    pub fn open(path: &Path) -> Result<Self> {
        Self::with_codecs(path, None)
    }
    pub fn with_codecs(path: &Path, folder: Option<&Path>) -> Result<Self> {
        let mut reader = None;
        let mut count = 1;
        let mut layout = None;
        let mut spacing = [None; 3];
        let ext = path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        let (decoder, frame) = if matches!(ext.as_str(), "tif" | "tiff") {
            let mut d = Decoder::new(BufReader::new(File::open(path)?))?;
            let f = tiff_frame(&mut d)?;
            let description = d
                .get_tag_ascii_string(tiff::tags::Tag::ImageDescription)
                .ok();
            spacing = spacing::read(&mut d, description.as_deref().unwrap_or_default());
            if f.scalar() || f.packed_rgb {
                if let Some(desc) = description {
                    layout = if f.scalar() {
                        science::Layout::parse(&desc, f.w, f.h)
                    } else {
                        science::Layout::parse_samples(&desc, f.w, f.h, 3)
                    };
                    if let Some(l) = &layout {
                        if l.kind == "ImageJ" && l.len() > 1 && !d.more_images() {
                            reader = Some(science::contiguous(path, &mut d, &f, l.len())?);
                            count = l.len();
                        }
                    }
                }
            }
            (Some(d), f)
        } else if RAW.contains(&ext.as_str())
            || EXTRA.contains(&ext.as_str())
            || (ext == "png" && formats::animated(path)?)
        {
            let default = std::env::current_exe()?
                .parent()
                .ok_or("No application path")?
                .join("Codecs");
            let (first, n, read) = extended(path, &ext, folder.unwrap_or(&default))?;
            reader = read;
            count = n;
            (None, first)
        } else {
            use image::DynamicImage::*;
            use image::ImageDecoder;
            let mut decoder = image::ImageReader::open(path)?.into_decoder()?;
            let orientation = decoder.orientation().ok();
            let mut im = image::DynamicImage::from_decoder(decoder)?;
            if let Some(o) = orientation {
                im.apply_orientation(o);
            }
            let (w, h) = (im.width(), im.height());
            let pixels = match im {
                ImageLuma8(x) => Pixels::Gray(x.into_raw()),
                ImageLuma16(x) => Pixels::Word(x.into_raw()),
                x if x.color().bits_per_pixel() / x.color().channel_count() as u16 == 16 => {
                    Pixels::Wide(x.into_rgba16().into_raw())
                }
                x => Pixels::Color(x.into_rgba8().into_raw()),
            };
            (None, Frame::new(w, h, pixels)?)
        };
        let mut stack = Self {
            spacing,
            decoder,
            count,
            layout,
            reader,
            indexed: false,
            budget: 96,
            cache: VecDeque::from([(0, Arc::new(frame))]),
        };
        if stack.layout.is_some() {
            stack.index()?;
        }
        Ok(stack)
    }
    pub fn multiple(&self) -> bool {
        self.count > 1 || self.decoder.as_ref().is_some_and(|d| d.more_images())
    }
    pub fn thumbnail(path: &Path) -> Result<(Arc<Frame>, bool)> {
        #[cfg(windows)]
        if path
            .extension()
            .is_some_and(|e| RAW.iter().any(|r| e.eq_ignore_ascii_case(r)))
        {
            let folder = std::env::current_exe()?
                .parent()
                .ok_or("No application path")?
                .join("Codecs");
            return Ok((Arc::new(windows::camera_preview(path, &folder)?), false));
        }
        let mut st = Self::open(path)?;
        Ok((st.get(0)?, st.multiple()))
    }
    pub fn index(&mut self) -> Result<()> {
        if self.indexed {
            return Ok(());
        }
        if let Some(d) = &mut self.decoder {
            while d.more_images() {
                if self.count >= 100000 {
                    return Err("Too many TIFF pages".into());
                }
                d.next_image()?;
                self.count += 1;
            }
        }
        self.indexed = true;
        if self.layout.as_ref().is_some_and(|l| l.len() != self.count) {
            self.layout = None;
        }
        Ok(())
    }
    pub fn get(&mut self, i: usize) -> Result<Arc<Frame>> {
        if i >= self.count {
            return Err("Invalid page".into());
        }
        let i = self
            .layout
            .as_ref()
            .and_then(|l| l.physical(i))
            .unwrap_or(i);
        if let Some(pos) = self.cache.iter().position(|x| x.0 == i) {
            let pair = self.cache.remove(pos).unwrap();
            let f = pair.1.clone();
            self.cache.push_front(pair);
            return Ok(f);
        }
        let frame = if let Some(read) = &mut self.reader {
            Arc::new(read(i)?)
        } else {
            let d = self.decoder.as_mut().ok_or("Single image")?;
            d.seek_to_image(i)?;
            Arc::new(tiff_frame(d)?)
        };
        let mut used =
            self.cache.iter().map(|x| x.1.bytes().len()).sum::<usize>() + frame.bytes().len();
        while !self.cache.is_empty() && (used > self.budget * 1024 * 1024 || self.cache.len() >= 32)
        {
            used -= self.cache.pop_back().unwrap().1.bytes().len();
        }
        self.cache.push_front((i, frame.clone()));
        Ok(frame)
    }
}
