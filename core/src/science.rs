//! Single-file scalar and packed RGB OME stacks, plus scalar ImageJ stacks. Logical index is always T,Z,C (C fastest).
use super::*;
use std::io::{Read, Seek, SeekFrom};
use tiff::tags::Tag;

#[derive(Clone, Debug)]
pub struct Channel {
    pub name: String,
    pub color: [u8; 3],
    pub range: Option<[f32; 2]>,
    pub enabled: bool,
}
impl Channel {
    fn new(i: usize) -> Self {
        Self {
            name: format!("C{}", i + 1),
            color: [
                [255, 74, 94],
                [77, 255, 110],
                [67, 154, 255],
                [255, 220, 66],
                [213, 100, 255],
                [63, 241, 255],
            ][i % 6],
            range: None,
            enabled: true,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Layout {
    pub z: usize,
    pub c: usize,
    pub t: usize,
    pub channels: Vec<Channel>,
    pub kind: &'static str,
    map: Vec<usize>,
}
impl Layout {
    pub fn coords(&self, i: usize) -> [usize; 3] {
        [i / self.c % self.z, i % self.c, i / self.c / self.z]
    }
    pub fn index(&self, [z, c, t]: [usize; 3]) -> usize {
        (t * self.z + z) * self.c + c
    }
    pub fn physical(&self, i: usize) -> Option<usize> {
        self.map.get(i).copied()
    }
    fn new(z: usize, c: usize, t: usize, kind: &'static str) -> Option<Self> {
        let n = z.checked_mul(c)?.checked_mul(t)?;
        if !(1..=100000).contains(&n) || c > 1024 {
            return None;
        }
        Some(Self {
            z,
            c,
            t,
            kind,
            channels: (0..c).map(Channel::new).collect(),
            map: (0..n).collect(),
        })
    }
    pub fn parse(desc: &str, w: u32, h: u32) -> Option<Self> {
        Self::parse_samples(desc, w, h, 1)
    }
    pub(crate) fn parse_samples(desc: &str, w: u32, h: u32, samples: usize) -> Option<Self> {
        if samples == 1 && desc.starts_with("ImageJ=") {
            let field = |k: &str| {
                desc.lines()
                    .filter_map(|s| s.split_once('='))
                    .find(|(key, _)| *key == k)
                    .and_then(|(_, v)| v.parse::<usize>().ok())
            };
            let n = field("images")?;
            let c = field("channels").unwrap_or(1);
            let t = field("frames").unwrap_or(1);
            let z = field("slices").unwrap_or(n / c.max(1) / t.max(1));
            let layout = Self::new(z, c, t, "ImageJ")?;
            return (n == layout.map.len()).then_some(layout);
        }
        if !desc.contains("OME") {
            return None;
        }
        let xml = roxmltree::Document::parse(desc).ok()?;
        let mut images = xml
            .root_element()
            .children()
            .filter(|n| n.has_tag_name("Image"));
        let image = images.next()?;
        if images.next().is_some() {
            return None;
        }
        let pixels = image.children().find(|n| n.has_tag_name("Pixels"))?;
        let size = |k: &str| pixels.attribute(k)?.parse::<usize>().ok();
        if size("SizeX")? != w as usize || size("SizeY")? != h as usize {
            return None;
        }
        // OME SizeC includes the three interleaved samples of one RGB plane.
        // The page map must count that plane once, not as three TIFF pages.
        let size_c = size("SizeC")?;
        let (channels, kind) = match samples {
            1 => (size_c, "OME"),
            3 if size_c == 3
                && pixels
                    .children()
                    .filter(|n| n.has_tag_name("Channel"))
                    .count()
                    == 1 =>
            {
                (1, "OME RGB")
            }
            _ => return None,
        };
        let mut l = Self::new(size("SizeZ")?, channels, size("SizeT")?, kind)?;
        for (i, node) in pixels
            .children()
            .filter(|n| n.has_tag_name("Channel"))
            .enumerate()
        {
            if node
                .attribute("SamplesPerPixel")
                .unwrap_or("1")
                .parse::<usize>()
                .ok()?
                != samples
            {
                return None;
            }
            let ch = l.channels.get_mut(i)?;
            if let Some(name) = node.attribute("Name") {
                ch.name = name.chars().take(128).collect();
            }
            if let Some(color) = node.attribute("Color").and_then(|s| s.parse::<i32>().ok()) {
                let [r, g, b, _] = color.to_be_bytes();
                ch.color = [r, g, b];
            }
        }
        let order = pixels.attribute("DimensionOrder")?.strip_prefix("XY")?;
        if order.len() != 3 || !['Z', 'C', 'T'].iter().all(|&k| order.contains(k)) {
            return None;
        }
        let mut strides = [0usize; 3];
        let mut stride = 1;
        for a in order.chars() {
            let axis = "ZCT".find(a)?;
            strides[axis] = stride;
            stride *= [l.z, l.c, l.t][axis];
        }
        let n = l.map.len();
        let mut physical = vec![usize::MAX; n];
        let mut any = false;
        for node in pixels.children().filter(|v| v.has_tag_name("TiffData")) {
            if node
                .children()
                .any(|n| n.has_tag_name("UUID") && n.attribute("FileName").is_some())
            {
                return None;
            }
            any = true;
            let field = |k: &str| node.attribute(k).unwrap_or("0").parse::<usize>().ok();
            let mut start = 0;
            for (axis, k) in ["FirstZ", "FirstC", "FirstT"].iter().enumerate() {
                let v = field(k)?;
                if v >= [l.z, l.c, l.t][axis] {
                    return None;
                }
                start += v * strides[axis];
            }
            let offset = field("IFD")?;
            let count = if node.has_attribute("PlaneCount") {
                field("PlaneCount")?
            } else if node.has_attribute("IFD") {
                1
            } else {
                n
            };
            if offset.checked_add(count)? > n {
                return None;
            }
            for (j, v) in physical
                .get_mut(start..start.checked_add(count)?)?
                .iter_mut()
                .enumerate()
            {
                if *v != usize::MAX {
                    return None;
                }
                *v = offset + j;
            }
        }
        if !any {
            physical = (0..n).collect();
        }
        let mut sorted = physical.clone();
        sorted.sort_unstable();
        if sorted.iter().copied().ne(0..n) {
            return None;
        }
        for i in 0..n {
            let [z, c, t] = l.coords(i);
            l.map[i] = physical[z * strides[0] + c * strides[1] + t * strides[2]];
        }
        Some(l)
    }
    pub(crate) fn len(&self) -> usize {
        self.map.len()
    }
}
pub(crate) fn contiguous(path: &Path, d: &mut Tif, frame: &Frame, n: usize) -> Result<Reader> {
    if d.get_tag_unsigned::<u32>(Tag::Compression).unwrap_or(1) != 1
        || d.get_tag_unsigned::<u32>(Tag::PhotometricInterpretation)? != 1
        || d.get_tag_unsigned::<u32>(Tag::Predictor).unwrap_or(1) != 1
    {
        return Err("ImageJ contiguous data requires raw grayscale planes".into());
    }
    let offsets = d.get_tag_u64_vec(Tag::StripOffsets)?;
    let counts = d.get_tag_u64_vec(Tag::StripByteCounts)?;
    let base = *offsets.first().ok_or("Missing ImageJ offset")?;
    let mut end = base;
    if counts.len() != offsets.len() {
        return Err("Bad ImageJ strips".into());
    }
    for (start, len) in offsets.iter().zip(counts) {
        if *start != end {
            return Err("Noncontiguous ImageJ strips".into());
        }
        end = end.checked_add(len).ok_or("Overflow")?;
    }
    let bytes = frame.bytes().len();
    let (w, h) = (frame.w, frame.h);
    let mut file = File::open(path)?;
    if end - base != bytes as u64
        || base
            .checked_add((bytes as u64).checked_mul(n as u64).ok_or("Overflow")?)
            .ok_or("Overflow")?
            > file.metadata()?.len()
    {
        return Err("Incomplete ImageJ stack".into());
    }
    let mut header = [0; 2];
    file.read_exact(&mut header)?;
    let swap = (header == *b"II") != cfg!(target_endian = "little");
    let bpp = bytes / (w as usize * h as usize);
    Ok(Box::new(move |i| {
        file.seek(SeekFrom::Start(base + (bytes * i) as u64))?;
        let mut data = match bpp {
            1 => Pixels::Gray(vec![0; bytes]),
            2 => Pixels::Word(vec![0; bytes / 2]),
            4 => Pixels::Float(vec![0.; bytes / 4]),
            _ => return Err("Bad ImageJ sample".into()),
        };
        let buf: &mut [u8] = match &mut data {
            Pixels::Gray(v) => v,
            Pixels::Word(v) => bytemuck::cast_slice_mut(v),
            Pixels::Float(v) => bytemuck::cast_slice_mut(v),
            _ => unreachable!(),
        };
        file.read_exact(buf)?;
        if swap && bpp > 1 {
            for x in buf.chunks_exact_mut(bpp) {
                x.reverse()
            }
        }
        Frame::new(w, h, data)
    }))
}
impl Stack {
    pub fn composite(&mut self, i: usize, channels: &[Channel]) -> Result<Arc<Frame>> {
        let layout = self.layout.as_ref().ok_or("No channel axis")?;
        if i >= self.count || channels.len() != layout.c {
            return Err("Invalid channel index".into());
        }
        let base = i - i % layout.c;
        let first = self.get(i)?;
        let n = first.w as usize * first.h as usize;
        let mut buf = vec![0u8; n * 4];
        for a in buf.iter_mut().skip(3).step_by(4) {
            *a = 255
        }
        for (c, channel) in channels.iter().enumerate().filter(|(_, x)| x.enabled) {
            let f = self.get(base + c)?;
            if f.w != first.w || f.h != first.h || !f.scalar() {
                return Err("Incompatible channel".into());
            }
            let [lo, hi] = channel.range.unwrap_or(f.auto);
            if hi <= lo {
                return Err("Invalid channel range".into());
            }
            for (k, p) in buf.chunks_exact_mut(4).enumerate() {
                let v = f.sample(k)[0];
                if !v.is_finite() {
                    continue;
                }
                let u = ((v - lo) / (hi - lo)).clamp(0., 1.);
                for j in 0..3 {
                    p[j] = p[j].saturating_add((channel.color[j] as f32 * u + 0.5) as u8);
                }
            }
        }
        let mut f = Frame::new(first.w, first.h, Pixels::Color(buf))?;
        f.tags = first.tags.clone();
        Ok(Arc::new(f))
    }
}
