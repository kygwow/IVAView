//! Optional NumPy and delimited numeric table reader. No pickle or Python runtime.
use npyz::{DType, Endianness, NpyHeader, TypeChar};
use std::{
    fs::File,
    io::{BufReader, Read},
    path::Path,
    sync::Mutex,
};
#[path = "../../mat73/src/boundary.rs"]
mod boundary;
use boundary::Data;
type Pair = [f64; 2];
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
const LIMIT: usize = 512 * 1024 * 1024;
type Archive = zip::ZipArchive<BufReader<File>>;
struct Source {
    archive: Option<Archive>,
    cached: Option<(usize, Vec<u8>)>,
}
struct Document {
    nodes: Vec<Node>,
    source: Mutex<Source>,
}
#[derive(serde::Serialize)]
struct Node {
    name: String,
    depth: usize,
    dims: Vec<usize>,
    class: String,
    summary: String,
    dataset: bool,
    complex: bool,
    #[serde(skip)]
    layout: Layout,
}
struct Layout {
    entry: usize,
    strides: Vec<usize>,
    size: usize,
    bytes: usize,
    big: bool,
    kind: TypeChar,
}
fn header(r: &mut impl Read) -> Result<NpyHeader> {
    // Bound the declared header length before handing it to the parser.
    let mut prefix = [0u8; 12];
    r.read_exact(&mut prefix[..10])?;
    let (len, n) = match prefix[6] {
        1 => (u16::from_le_bytes(prefix[8..10].try_into()?) as usize, 10),
        2 | 3 => {
            r.read_exact(&mut prefix[10..])?;
            (u32::from_le_bytes(prefix[8..].try_into()?) as usize, 12)
        }
        _ => return Err("Unsupported NPY version".into()),
    };
    if len > 1024 * 1024 {
        return Err("NPY header exceeds 1 MiB".into());
    }
    Ok(NpyHeader::from_reader(prefix[..n].chain(r))?)
}
fn describe(name: String, entry: usize, h: NpyHeader) -> Result<Node> {
    let mut dims = h
        .shape()
        .iter()
        .map(|&d| usize::try_from(d))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if dims.len() > 32 {
        return Err("Array rank exceeds 32".into());
    }
    let count = dims
        .iter()
        .try_fold(1usize, |n, &d| n.checked_mul(d))
        .ok_or("Array dimensions overflow")?;
    let mut strides = h.strides().iter().map(|&s| s as usize).collect::<Vec<_>>();
    if dims.len() < 2 {
        dims.resize(2, 1);
        strides.resize(2, 0);
    }
    let (kind, size, big) = match h.dtype() {
        DType::Plain(t) => (
            t.type_char(),
            t.num_bytes().unwrap_or(0),
            t.endianness() == Endianness::Big,
        ),
        _ => (TypeChar::Object, 0, false),
    };
    let ty = match (kind, size) {
        (TypeChar::Int, 1 | 2 | 4 | 8) => "int",
        (TypeChar::Uint, 1 | 2 | 4 | 8) => "uint",
        (TypeChar::Float, 4 | 8) => "float",
        (TypeChar::Complex, 8 | 16) => "complex",
        (TypeChar::Bool, 1) => "bool",
        _ => "unsupported",
    };
    let bytes = count.checked_mul(size).unwrap_or(usize::MAX);
    let dataset = count > 0 && bytes <= LIMIT && ty != "unsupported";
    let summary = if ty == "unsupported" {
        "unsupported dtype".into()
    } else if bytes > LIMIT {
        "over 512 MiB".into()
    } else {
        format!("{count} elements")
    };
    let class = if matches!(ty, "bool" | "unsupported") {
        ty.into()
    } else {
        format!("{ty}{}", size * 8)
    };
    Ok(Node {
        name,
        depth: 0,
        dims,
        class,
        summary,
        dataset,
        complex: kind == TypeChar::Complex,
        layout: Layout {
            entry,
            strides,
            size,
            bytes,
            big,
            kind,
        },
    })
}
fn payload(r: &mut impl Read, n: usize) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    r.take(n as u64 + 1).read_to_end(&mut buf)?;
    if buf.len() != n {
        return Err("NPY payload does not match dimensions".into());
    }
    Ok(buf)
}
fn table(file: File, delimiter: u8, name: String) -> Result<(Node, Vec<u8>)> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .trim(csv::Trim::All)
        .delimiter(delimiter)
        .from_reader(file);
    let mut buf = Vec::new();
    let mut cols = 0;
    let mut heading = String::new();
    for (i, row) in reader.records().enumerate() {
        let row = row?;
        cols = row.len();
        let number = |s: &str| {
            if s.is_empty() || s.eq_ignore_ascii_case("NA") {
                Ok(f64::NAN)
            } else {
                s.parse::<f64>()
            }
        };
        if i == 0 && row.iter().any(|x| number(x).is_err()) {
            heading = row
                .iter()
                .take(32)
                .collect::<Vec<_>>()
                .join(", ")
                .chars()
                .take(256)
                .collect();
            continue;
        }
        for (j, s) in row.iter().enumerate() {
            if buf.len() >= LIMIT {
                return Err("Table exceeds 512 MiB decoded".into());
            }
            let x = number(s)
                .map_err(|_| format!("Non-numeric value at row {}, column {}", i + 1, j + 1))?;
            buf.extend(x.to_le_bytes());
        }
    }
    if buf.is_empty() {
        return Err("No numeric rows".into());
    }
    let count = buf.len() / 8;
    let summary = if heading.is_empty() {
        format!("{count} elements")
    } else {
        heading
    };
    Ok((
        Node {
            name,
            depth: 0,
            dims: vec![count / cols, cols],
            class: "float64".into(),
            summary,
            dataset: true,
            complex: false,
            layout: Layout {
                entry: 0,
                strides: vec![cols, 1],
                size: 8,
                bytes: buf.len(),
                big: false,
                kind: TypeChar::Float,
            },
        },
        buf,
    ))
}
fn open(path: &Path) -> Result<Document> {
    let file = File::open(path)?;
    let name = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut nodes = vec![];
    let mut source = Source {
        archive: None,
        cached: None,
    };
    match path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
        .as_str()
    {
        "npz" => {
            let mut zip = Archive::new(BufReader::new(file))?;
            if zip.len() > 100_000 {
                return Err("Too many NPZ entries".into());
            }
            for i in 0..zip.len() {
                let mut item = zip.by_index(i)?;
                if let Some(name) = item.name().strip_suffix(".npy").map(str::to_owned) {
                    nodes.push(describe(name, i, header(&mut item)?)?);
                }
            }
            source.archive = Some(zip);
        }
        "npy" => {
            let mut reader = BufReader::new(file);
            let node = describe(name, 0, header(&mut reader)?)?;
            if node.dataset {
                source.cached = Some((0, payload(&mut reader, node.layout.bytes)?));
            }
            nodes.push(node);
        }
        ext @ ("csv" | "tsv") => {
            if file.metadata()?.len() > LIMIT as u64 {
                return Err("Table exceeds 512 MiB".into());
            }
            let (node, buf) = table(file, if ext == "csv" { b',' } else { b'\t' }, name)?;
            nodes.push(node);
            source.cached = Some((0, buf));
        }
        _ => return Err("Unknown array format".into()),
    }
    if nodes.is_empty() {
        return Err("No arrays in archive".into());
    }
    Ok(Document {
        nodes,
        source: Mutex::new(source),
    })
}
fn read(doc: &Document, id: usize, order: &[usize], mut page: usize) -> Result<Data> {
    let n = doc
        .nodes
        .get(id)
        .filter(|v| v.dataset)
        .ok_or("Invalid dataset")?;
    let mut sorted = order.to_vec();
    sorted.sort_unstable();
    if sorted.into_iter().ne(0..n.dims.len()) {
        return Err("Invalid axes".into());
    }
    let l = &n.layout;
    let mut base = 0;
    for &d in &order[2..] {
        base += page % n.dims[d] * l.strides[d];
        page /= n.dims[d];
    }
    let (y, x) = (order[0], order[1]);
    if page != 0 || n.dims[y] * n.dims[x] > 64 * 1024 * 1024 {
        return Err("Invalid or oversized plane".into());
    }
    let mut src = doc.source.lock().map_err(|_| "Archive unavailable")?;
    if !src.cached.as_ref().is_some_and(|(k, _)| *k == id) {
        src.cached = None;
        let mut item = src
            .archive
            .as_mut()
            .ok_or("Missing archive")?
            .by_index(l.entry)?;
        header(&mut item)?;
        let buf = payload(&mut item, l.bytes)?;
        drop(item);
        src.cached = Some((id, buf));
    }
    let bytes = &src.cached.as_ref().unwrap().1;
    // Return native axis order. The common slab view handles swapped Y and X.
    let (a, b) = (x.min(y), x.max(y));
    let samples = (0..n.dims[a] * n.dims[b]).map(|i| {
        let offset = (base + i / n.dims[b] * l.strides[a] + i % n.dims[b] * l.strides[b]) * l.size;
        &bytes[offset..offset + l.size]
    });
    let bits = |s: &[u8]| {
        let mut w = [0u8; 8];
        w[..s.len()].copy_from_slice(s);
        if l.big {
            w[..s.len()].reverse()
        }
        u64::from_le_bytes(w)
    };
    let float = |s: &[u8]| {
        if s.len() == 4 {
            f32::from_bits(bits(s) as u32) as f64
        } else {
            f64::from_bits(bits(s))
        }
    };
    Ok(match l.kind {
        TypeChar::Int => {
            let shift = 64 - l.size * 8;
            Data::Int(
                samples
                    .map(|s| ((bits(s) << shift) as i64) >> shift)
                    .collect(),
            )
        }
        TypeChar::Uint | TypeChar::Bool => Data::Uint(samples.map(bits).collect()),
        TypeChar::Float => Data::Real(samples.map(float).collect()),
        TypeChar::Complex => Data::Complex(
            samples
                .map(|s| {
                    let (a, b) = s.split_at(l.size / 2);
                    [float(a), float(b)]
                })
                .collect(),
        ),
        _ => return Err("Unsupported dtype".into()),
    })
}
