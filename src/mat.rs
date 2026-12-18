//! Shared array documents, selections and Level 5 MAT decoding.
use crate::data::{Frame, Pixels, Result};
use flate2::read::ZlibDecoder;
mod hdf;
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Component {
    #[default]
    Amplitude,
    Phase,
    Real,
    Imaginary,
}
impl Component {
    pub fn value(self, re: f64, im: f64) -> f64 {
        match self {
            Self::Amplitude => re.hypot(im),
            Self::Phase => im.atan2(re),
            Self::Real => re,
            Self::Imaginary => im,
        }
    }
}
use std::{io::Read, path::Path, sync::Arc};
const LIMIT: usize = 512 * 1024 * 1024;
const MAX_NODES: usize = 100_000;
pub const EXTENSIONS: &[&str] = &["mat", "npy", "npz", "csv", "tsv", "h5", "hdf5", "hdf"];
pub fn accepts(p: &Path) -> bool {
    p.extension()
        .is_some_and(|e| EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)))
}
pub fn extensions() -> impl Iterator<Item = &'static str> {
    crate::data::extensions().chain(EXTENSIONS.iter().copied())
}
#[derive(Clone, Copy)]
struct Input<'a> {
    s: &'a [u8],
    le: bool,
}
impl<'a> Input<'a> {
    fn u32(self, b: &[u8]) -> Result<u32> {
        let a = b.get(..4).ok_or("Short MAT word")?.try_into()?;
        Ok(if self.le {
            u32::from_le_bytes(a)
        } else {
            u32::from_be_bytes(a)
        })
    }
    fn element(&mut self) -> Result<(u32, Self)> {
        let tag = self.u32(self.s)?;
        let (kind, n, offset) = if tag >> 16 != 0 {
            let (k, n) = if self.le {
                (tag & 65535, tag >> 16)
            } else {
                (tag >> 16, tag & 65535)
            };
            if n > 4 {
                return Err("Invalid MAT small element".into());
            }
            (k, n as usize, 4)
        } else {
            (tag, self.u32(&self.s[4..])? as usize, 8)
        };
        let end = offset + n;
        let raw = self.s.get(offset..end).ok_or("Truncated MAT element")?;
        let pad = if kind == 15 {
            end
        } else {
            end.next_multiple_of(8)
        };
        self.s = self.s.get(pad..).ok_or("Truncated MAT padding")?;
        Ok((
            kind,
            Self {
                s: raw,
                le: self.le,
            },
        ))
    }
    fn text(self) -> String {
        String::from_utf8_lossy(self.s.split(|&c| c == 0).next().unwrap_or_default())
            .chars()
            .take(256)
            .collect()
    }
}
struct Values {
    kind: u32,
    bytes: Vec<u8>,
}
impl Values {
    fn new(k: u32, input: Input, n: usize) -> Result<Self> {
        let size = match k {
            1 | 2 => 1,
            3 | 4 => 2,
            5..=7 => 4,
            9 | 12 | 13 => 8,
            _ => return Err("Invalid numeric MAT storage".into()),
        };
        if n.checked_mul(size) != Some(input.s.len()) {
            return Err("MAT dimensions do not match storage".into());
        }
        let mut bytes = input.s.to_vec();
        if !input.le && size > 1 {
            for chunk in bytes.chunks_exact_mut(size) {
                chunk.reverse()
            }
        }
        Ok(Self { kind: k, bytes })
    }
    fn at(&self, i: usize) -> f64 {
        macro_rules! num {
            ($t:ty) => {{
                let n = std::mem::size_of::<$t>();
                <$t>::from_le_bytes(self.bytes[i * n..][..n].try_into().unwrap()) as f64
            }};
        }
        match self.kind {
            1 => num!(i8),
            2 => num!(u8),
            3 => num!(i16),
            4 => num!(u16),
            5 => num!(i32),
            6 => num!(u32),
            7 => num!(f32),
            9 => num!(f64),
            12 => num!(i64),
            13 => num!(u64),
            _ => unreachable!(),
        }
    }
    fn exact(&self, i: usize) -> String {
        match self.kind {
            12 => i64::from_le_bytes(self.bytes[i * 8..][..8].try_into().unwrap()).to_string(),
            13 => u64::from_le_bytes(self.bytes[i * 8..][..8].try_into().unwrap()).to_string(),
            7 => (self.at(i) as f32).to_string(),
            _ => self.at(i).to_string(),
        }
    }
}
pub struct Node {
    pub name: String,
    pub depth: usize,
    pub class: String,
    pub summary: String,
    pub dims: Vec<usize>,
    values: Option<Values>,
    imag: Option<Values>,
    dataset: Option<Arc<hdf::File>>,
    pub complex: bool,
}
impl Node {
    pub fn shape(&self) -> String {
        self.dims
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(" × ")
    }
    pub fn image(&self) -> bool {
        self.dataset.is_some() || (self.values.is_some() && self.dims.iter().product::<usize>() > 1)
    }
}
#[derive(Default)]
pub struct Document {
    pub nodes: Vec<Node>,
    cache: std::sync::Mutex<Option<Arc<hdf::Slab>>>,
}
impl Document {
    pub fn open(p: &Path) -> Result<Self> {
        Self::read(p, LIMIT, true)
    }
    pub fn read(p: &Path, limit: usize, allow_load: bool) -> Result<Self> {
        if !p.extension().is_some_and(|e| e.eq_ignore_ascii_case("mat")) {
            return hdf::open(p, allow_load);
        }
        let mut file = std::fs::File::open(p)?;
        let mut header = [0; 128];
        file.read_exact(&mut header)?;
        if header.starts_with(b"MATLAB 7.3") || header.starts_with(b"\x89HDF") {
            drop(file);
            return hdf::open(p, allow_load);
        }
        let le = match &header[126..] {
            b"IM" => true,
            b"MI" => false,
            _ => return Err("Expected MATLAB Level 5 file".into()),
        };
        if file.metadata()?.len() > LIMIT as u64 {
            return Err("MAT file exceeds 512 MiB limit".into());
        }
        let mut bytes = vec![];
        file.take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
        let mut doc = Self::default();
        let mut input = Input { s: &bytes, le };
        let mut left = limit;
        while !input.s.is_empty() {
            let (kind, v) = input.element()?;
            match kind {
                14 => {
                    left = left.checked_sub(v.s.len()).ok_or("MAT size limit")?;
                    doc.matrix(v, 0, None)?;
                }
                15 => {
                    let mut raw = Vec::new();
                    ZlibDecoder::new(v.s)
                        .take(left as u64 + 1)
                        .read_to_end(&mut raw)?;
                    left = left
                        .checked_sub(raw.len())
                        .ok_or("Inflated MAT data exceeds 512 MiB")?;
                    let mut data = Input { s: &raw, le };
                    while !data.s.is_empty() {
                        let (k, a) = data.element()?;
                        if k == 14 {
                            doc.matrix(a, 0, None)?;
                        }
                    }
                }
                _ => {}
            }
        }
        if doc.nodes.is_empty() {
            return Err("MAT file contains no variables".into());
        }
        Ok(doc)
    }
    fn matrix(&mut self, mut v: Input, depth: usize, label: Option<String>) -> Result<()> {
        if depth > 48 || self.nodes.len() >= MAX_NODES {
            return Err("MAT nesting or field limit exceeded".into());
        }
        if v.s.is_empty() {
            self.nodes.push(Node {
                name: label.unwrap_or_default(),
                depth,
                class: "empty".into(),
                summary: "[]".into(),
                dims: vec![0, 0],
                values: None,
                imag: None,
                dataset: None,
                complex: false,
            });
            return Ok(());
        }
        let (_, flags) = v.element()?;
        let flags = v.u32(flags.s)?;
        let cls = (flags & 255) as usize;
        let logical = flags & 512 != 0;
        let complex = flags & 2048 != 0;
        let (_, dim) = v.element()?;
        if !(8..=128).contains(&dim.s.len()) || dim.s.len() % 4 != 0 {
            return Err("Invalid MAT rank".into());
        }
        let dims = dim
            .s
            .chunks_exact(4)
            .map(|b| v.u32(b).map(|x| x as usize))
            .collect::<Result<Vec<_>>>()?;
        let n = dims
            .iter()
            .try_fold(1usize, |a, b| a.checked_mul(*b))
            .ok_or("Invalid MAT dimensions")?;
        let name = label.unwrap_or(v.element()?.1.text());
        let class = if logical {
            "logical"
        } else {
            [
                "unknown", "cell", "struct", "object", "char", "sparse", "double", "single",
                "int8", "uint8", "int16", "uint16", "int32", "uint32", "int64", "uint64",
            ]
            .get(cls)
            .copied()
            .unwrap_or("other")
        };
        let mut node = Node {
            name,
            depth,
            class: class.into(),
            dims,
            summary: String::new(),
            values: None,
            imag: None,
            dataset: None,
            complex: false,
        };
        if n == 0 {
            node.summary = "[]".into()
        } else if cls == 1 || cls == 2 {
            let fields = if cls == 2 {
                let (_, len) = v.element()?;
                let width = v.u32(len.s)? as usize;
                let (_, names) = v.element()?;
                if width == 0 || names.s.len() % width != 0 || names.s.len() / width > MAX_NODES {
                    return Err("Invalid struct fields".into());
                }
                names
                    .s
                    .chunks_exact(width)
                    .map(|s| Input { s, le: v.le }.text())
                    .collect::<Vec<_>>()
            } else {
                vec![String::new()]
            };
            if n > MAX_NODES || n * fields.len() > MAX_NODES {
                return Err("Too many MAT fields".into());
            }
            node.summary = if cls == 2 {
                format!("{} fields", fields.len())
            } else {
                format!("{n} cells")
            };
            self.nodes.push(node);
            for i in 1..=n {
                for field in &fields {
                    let key = if cls == 1 {
                        format!("{{{i}}}")
                    } else if n > 1 {
                        format!("({i}).{field}")
                    } else {
                        field.clone()
                    };
                    let (k, sub) = v.element()?;
                    if k != 14 {
                        return Err("Invalid MAT field".into());
                    }
                    self.matrix(sub, depth + 1, Some(key))?;
                }
            }
            return Ok(());
        } else if cls == 4 {
            let (k, text) = v.element()?;
            let s = match k {
                3 | 4 | 17 => String::from_utf16_lossy(
                    &text
                        .s
                        .chunks_exact(2)
                        .take(256)
                        .map(|c| {
                            if v.le {
                                u16::from_le_bytes([c[0], c[1]])
                            } else {
                                u16::from_be_bytes([c[0], c[1]])
                            }
                        })
                        .collect::<Vec<_>>(),
                ),
                18 => text
                    .s
                    .chunks_exact(4)
                    .take(256)
                    .filter_map(|c| char::from_u32(v.u32(c).ok()?))
                    .collect(),
                _ => text.text(),
            };
            node.summary = format!("'{s}'");
        } else if (6..=15).contains(&cls) {
            let (k, a) = v.element()?;
            let values = Values::new(k, a, n)?;
            node.summary = if n <= 4 {
                (0..n)
                    .map(|i| values.exact(i))
                    .collect::<Vec<_>>()
                    .join(", ")
            } else {
                format!("{} elements", n)
            };
            if complex {
                let (ik, ia) = v.element()?;
                let im = Values::new(ik, ia, n)?;
                node.summary = if n == 1 {
                    format!("{} {:+}i", values.exact(0), im.at(0))
                } else {
                    "complex".into()
                };
                node.imag = Some(im);
                node.complex = true;
            }
            node.values = Some(values);
        } else {
            node.summary = "preview unavailable".into()
        }
        self.nodes.push(node);
        Ok(())
    }
    pub fn initial(&self) -> Option<Selection> {
        let mut ids = self.nodes.iter().enumerate().filter(|(_, n)| n.image());
        let (id, _) = ids
            .clone()
            .find(|(_, n)| n.dims.iter().filter(|&&s| s > 1).count() >= 2)
            .or_else(|| ids.next())?;
        Some(self.select(id))
    }
    pub fn select(&self, id: usize) -> Selection {
        Selection {
            id,
            component: Component::default(),
            order: (0..self.nodes[id].dims.len()).collect(),
        }
    }
    pub fn exact(&self, s: &Selection, page: usize, i: usize) -> Option<String> {
        let n = &self.nodes[s.id];
        if n.dataset.is_some() {
            let cache = self.cache.lock().ok()?;
            let slab = cache.as_ref().filter(|b| b.matches(s, page))?;
            return slab.exact(i, s.component);
        }
        s.exact(n, page, i)
    }
    // Plot in source precision. Acquire a slab once per series, not once per point.
    pub fn samples(
        &self,
        s: &Selection,
        page: usize,
        indices: impl Iterator<Item = usize>,
    ) -> Vec<f64> {
        let n = &self.nodes[s.id];
        let (h, w) = s.size(n);
        if page >= s.count(n) {
            return vec![];
        }
        let indices = indices.filter(|&i| i < h * w);
        if n.dataset.is_some() {
            let cache = self.cache.lock().unwrap().clone();
            let Some(slab) = cache.filter(|b| b.matches(s, page)) else {
                return vec![];
            };
            return indices.map(|i| slab.value(i, s.component)).collect();
        }
        let (base, dy, dx) = s.offsets(n, page);
        let Some(real) = &n.values else { return vec![] };
        indices
            .map(|i| {
                let j = base + i / w * dy + i % w * dx;
                let v = real.at(j);
                n.imag
                    .as_ref()
                    .map_or(v, |im| s.component.value(v, im.at(j)))
            })
            .collect()
    }
    pub fn frame(&self, s: &Selection, page: usize) -> Result<Arc<Frame>> {
        let a = &self.nodes[s.id];

        if page >= s.count(a) {
            return Err("Invalid array plane".into());
        }
        let (h, w) = s.size(a);
        if h * w > 64 * 1024 * 1024 {
            return Err("Array plane exceeds 64 MP".into());
        }
        let mut plane = Vec::with_capacity(w * h);
        if let Some(dataset) = &a.dataset {
            let existing = self.cache.lock().unwrap().clone();
            let slab = if let Some(slab) = existing.filter(|b| b.matches(s, page)) {
                slab
            } else {
                let slab = Arc::new(hdf::Slab::read(dataset, s, a, page)?);
                *self.cache.lock().unwrap() = Some(slab.clone());
                slab
            };
            plane.extend((0..w * h).map(|i| slab.value(i, s.component) as f32));
        } else {
            let data = a.values.as_ref().ok_or("Not a numeric array")?;
            let (base, dy, dx) = s.offsets(a, page);
            for y in 0..h {
                for x in 0..w {
                    let i = base + y * dy + x * dx;
                    let re = data.at(i);
                    plane.push(if let Some(im) = &a.imag {
                        s.component.value(re, im.at(i))
                    } else {
                        re
                    } as f32);
                }
            }
        }
        let mut f = Frame::new(w as u32, h as u32, Pixels::Float(plane))?;
        if a.complex && s.component == Component::Phase {
            f.bounds = [-std::f32::consts::PI, std::f32::consts::PI];
            f.auto = f.bounds;
        }
        f.tags
            .push(("Array", format!("{} · {} · {}", a.name, a.shape(), a.class)));
        Ok(Arc::new(f))
    }
}
#[derive(Clone, PartialEq, Eq)]
pub struct Selection {
    pub id: usize,
    pub component: Component,
    pub order: Vec<usize>,
}
impl Selection {
    pub fn count(&self, n: &Node) -> usize {
        self.order[2..].iter().map(|&i| n.dims[i]).product()
    }
    pub fn size(&self, n: &Node) -> (usize, usize) {
        (n.dims[self.order[0]], n.dims[self.order[1]])
    }
    fn offsets(&self, n: &Node, mut page: usize) -> (usize, usize, usize) {
        let stride = |i: usize| n.dims[..i].iter().product::<usize>();
        let mut start = 0;
        for &d in &self.order[2..] {
            start += page % n.dims[d] * stride(d);
            page /= n.dims[d];
        }
        (start, stride(self.order[0]), stride(self.order[1]))
    }
    pub fn exact(&self, n: &Node, page: usize, i: usize) -> Option<String> {
        let (h, w) = self.size(n);
        if i >= w * h || page >= self.count(n) {
            return None;
        }
        let (base, dy, dx) = self.offsets(n, page);
        let j = base + i / w * dy + i % w * dx;
        let v = n.values.as_ref()?;
        if let Some(im) = &n.imag {
            return Some(match self.component {
                Component::Real => v.exact(j),
                Component::Imaginary => im.exact(j),
                mode => mode.value(v.at(j), im.at(j)).to_string(),
            });
        }
        Some(v.exact(j))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn array_codec_fixtures() {
        let Some(dir) = std::env::var_os("IVA_ARRAY_FIXTURES") else {
            return;
        };
        let path = |name: &str| Path::new(&dir).join(name);
        let open = |name: &str| Document::open(&path(name)).unwrap();
        for name in ["c.npy", "f.npy", "plain.npz", "multi.npz", "nested.h5"] {
            let doc = open(name);
            let mut s = doc.initial().unwrap();
            let n = &doc.nodes[s.id];
            assert_eq!(n.dims, [2, 3, 4]);
            s.component = Component::Real;
            for order in [
                [0, 1, 2],
                [0, 2, 1],
                [1, 0, 2],
                [1, 2, 0],
                [2, 0, 1],
                [2, 1, 0],
            ] {
                s.order = order.to_vec();
                let (h, w) = s.size(n);
                for page in 0..s.count(n) {
                    doc.frame(&s, page).unwrap();
                    let values = doc.samples(&s, page, 0..h * w);
                    for i in 0..h * w {
                        let mut q = [0; 3];
                        q[order[0]] = i / w;
                        q[order[1]] = i % w;
                        q[order[2]] = page;
                        let expected = (q[0] * 12 + q[1] * 4 + q[2]) as f64 - 7.;
                        assert_eq!(values[i], expected, "{name} {order:?}");
                        assert_eq!(doc.exact(&s, page, i).unwrap(), expected.to_string());
                    }
                }
            }
            if name == "nested.h5" || name == "multi.npz" {
                let mut z = doc.select(doc.nodes.iter().position(|v| v.complex).unwrap());
                doc.frame(&z, 0).unwrap();
                assert_eq!(doc.samples(&z, 0, 0..1)[0], 7f64.hypot(4.));
                z.component = Component::Imaginary;
                assert_eq!(doc.exact(&z, 0, 0).unwrap(), "4");
            }
        }
        let scalar = open("scalar.npy");
        let s = scalar.initial().unwrap();
        scalar.frame(&s, 0).unwrap();
        assert_eq!(scalar.exact(&s, 0, 0).unwrap(), "42.25");
        let d = open("multi.npz");
        let s = d.select(2);
        d.frame(&s, 0).unwrap();
        assert_eq!(d.exact(&s, 0, 0).unwrap(), "9223372036854775809");
        assert!(!d.nodes[3].image());
        let d = open("nested.h5");
        assert!(d
            .nodes
            .iter()
            .any(|v| v.name == "@units" && v.summary == "counts"));
        assert!(d
            .nodes
            .iter()
            .any(|v| v.name == "@NA" && v.summary == "0.25"));
        let s = d.select(d.nodes.iter().position(|v| v.name == "vector").unwrap());
        d.frame(&s, 0).unwrap();
        assert_eq!(d.exact(&s, 0, 8).unwrap(), "8");
        for name in ["values.csv", "values.tsv"] {
            let d = open(name);
            let s = d.initial().unwrap();
            assert_eq!(s.size(&d.nodes[0]), (2, 3));
            d.frame(&s, 0).unwrap();
            assert_eq!(
                d.exact(&s, 0, 4).unwrap(),
                if name.ends_with(".csv") { "NaN" } else { "5" }
            );
        }
        let d = open("sparse.hdf5");
        let s = d.initial().unwrap();
        d.frame(&s, 4095).unwrap();
        assert_eq!(d.exact(&s, 4095, 3 * 512 + 7).unwrap(), "14.5");
        for name in ["bad.npy", "ragged.csv"] {
            assert!(Document::open(&path(name)).is_err());
        }
        assert!(open("object.npy").initial().is_none());
    }
    #[test]
    fn numeric_and_nested_fixtures() {
        let Some(dir) = std::env::var_os("IVA_MAT_FIXTURES") else {
            return;
        };
        let dir = Path::new(&dir);
        for name in ["array-0.mat", "array-1.mat"] {
            let doc = Document::open(&dir.join(name)).unwrap();
            let find = |name: &str| doc.nodes.iter().position(|n| n.name == name).unwrap();
            for id in 0..10 {
                let mut sel = doc.select(id);
                assert_eq!(sel.count(&doc.nodes[id]), 20);
                for page in 0..20 {
                    let f = doc.frame(&sel, page).unwrap();
                    for i in 0..6 {
                        assert_eq!(f.sample(i)[0], (page * 6 + (i % 3) * 2 + i / 3) as f32);
                    }
                }
                sel.order = vec![3, 1, 0, 2];
                let f = doc.frame(&sel, 5).unwrap();
                assert_eq!((f.w, f.h), (3, 5));
                assert_eq!(f.sample(7)[0], (1 + 2 + 12 + 48) as f32);
            }
            let image = find("image");
            assert_eq!(doc.nodes[image].depth, 3);
            assert_eq!(
                doc.frame(&doc.select(image), 0).unwrap().sample(0)[0],
                -2.25
            );
            assert_eq!(doc.nodes[find("logical")].class, "logical");
            assert_eq!(doc.nodes[find("{2}")].summary, "'Hello'");
            assert_eq!(
                doc.nodes[find("exact")].summary,
                "9223372036854775809, 9223372036854775810"
            );
            assert_eq!(
                doc.frame(&doc.select(find("signal")), 0).unwrap().auto,
                [-1.1, 10.]
            );
            assert_eq!(
                doc.frame(&doc.select(find("(2).array")), 0)
                    .unwrap()
                    .sample(0)[0],
                1.
            );
        }
        assert!(Document::open(&dir.join("metadata.mat"))
            .unwrap()
            .initial()
            .is_none());
        for name in ["bad.mat", "hdf.mat"] {
            assert!(Document::open(&dir.join(name)).is_err());
        }
    }
    #[test]
    fn complex_and_hyperslabs() {
        let Some(dir) = std::env::var_os("IVA_MAT_FIXTURES") else {
            return;
        };
        let dir = Path::new(&dir);
        for file in ["z5.mat", "z73.mat"] {
            let doc = Document::open(&dir.join(file)).unwrap();
            let find = |name: &str| doc.nodes.iter().position(|n| n.name == name).unwrap();
            assert_eq!(doc.nodes[find("NA")].dims, [2, 79]);
            assert_eq!(doc.nodes[find("name")].summary, "'FPM'");
            for name in ["a", "single", "field"] {
                let mut sel = doc.select(find(name));
                assert!(doc.nodes[sel.id].complex);
                for c in [
                    Component::Amplitude,
                    Component::Phase,
                    Component::Real,
                    Component::Imaginary,
                ] {
                    sel.component = c;
                    for page in [0, 5, 19] {
                        let f = doc.frame(&sel, page).unwrap();
                        for i in 0..6 {
                            let expected =
                                c.value((3 + page * 6 + i / 3 + (i % 3) * 2) as f64, -4.);
                            assert_eq!(f.sample(i)[0], expected as f32);
                            assert_eq!(
                                doc.exact(&sel, page, i).unwrap().parse::<f64>().unwrap(),
                                expected
                            );
                        }
                    }
                }
                sel.component = Component::Real;
                sel.order = vec![3, 1, 0, 2];
                assert_eq!(doc.frame(&sel, 5).unwrap().sample(7)[0], 66.);
            }
            let s = doc.select(find("exact"));
            doc.frame(&s, 0).unwrap();
            assert_eq!(doc.exact(&s, 0, 1).unwrap(), "9223372036854775810");
        }
        let doc = Document::open(&dir.join("large.mat")).unwrap();
        assert!(doc.cache.lock().unwrap().is_none());
        let mut s = doc.initial().unwrap();
        assert_eq!(doc.frame(&s, 4095).unwrap().sample(7 * 512 + 15)[0], 123.25);
        s.order.swap(0, 2);
        assert_eq!(doc.frame(&s, 7).unwrap().sample(4095 * 512 + 15)[0], 123.25);
    }
    #[test]
    fn fpm_sample() {
        let Some(p) = std::env::var_os("IVA_MAT_SAMPLE") else {
            return;
        };
        let doc = Document::open(Path::new(&p)).unwrap();
        let mut s = doc.initial().unwrap();
        let n = &doc.nodes[s.id];
        assert_eq!(n.dims, [256, 256, 79]);
        assert_eq!(n.class, "double");
        assert_eq!(s.count(n), 79);
        // Independent reference: scipy.io.loadmat, moveaxis(2,0), C-order little-endian f32.
        let mut crc = flate2::Crc::new();
        for page in 0..79 {
            crc.update(doc.frame(&s, page).unwrap().bytes());
        }
        assert_eq!(crc.sum(), 0x6eddd699);
        let f = doc.frame(&s, 0).unwrap();
        assert_eq!(f.sample(1)[0], 32512.);
        assert_eq!(f.sample(256)[0], 31232.);
        assert_eq!(f.auto, [11776., 65024.]);
        assert_eq!(
            doc.nodes
                .iter()
                .find(|n| n.name == "deviceName")
                .unwrap()
                .summary,
            "'adafruitLEDmatrix'"
        );
        let b = doc
            .nodes
            .iter()
            .position(|n| n.name == "background")
            .unwrap();
        assert_eq!(doc.frame(&doc.select(b), 0).unwrap().w, 79);
        s.order.swap(0, 2);
        let f = doc.frame(&s, 0).unwrap();
        assert_eq!((f.w, f.h), (256, 79));
        assert_eq!(
            f.sample(78 * 256)[0],
            doc.frame(&doc.select(0), 78).unwrap().sample(0)[0]
        );
    }
}
