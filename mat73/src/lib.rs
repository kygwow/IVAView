//! Generic HDF5 keeps native axes. MATLAB v7.3 stores axes in reverse order.
//! Open objects eagerly but read numeric datasets only via two-dimensional hyperslabs.
use std::path::Path;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
const MAX_NODES: usize = 100_000;
#[derive(Default)]
struct Document {
    nodes: Vec<Node>,
    matlab: bool,
}
#[derive(serde::Serialize)]
struct Node {
    name: String,
    depth: usize,
    dims: Vec<usize>,
    class: &'static str,
    summary: String,
    #[serde(serialize_with = "has_data")]
    dataset: Option<Dataset>,
    complex: bool,
}
fn has_data<S: serde::Serializer>(
    d: &Option<Dataset>,
    s: S,
) -> std::result::Result<S::Ok, S::Error> {
    s.serialize_bool(d.is_some())
}
use hdf5::plist::dataset_create::Layout;
use hdf5::{
    types::{FixedAscii, TypeDescriptor as Type},
    Dataset, Group, Hyperslab, LinkType, LocationType, ObjectReference1, ReferencedObject,
    SliceOrIndex as Axis,
};
#[derive(Clone, Copy, hdf5::H5Type)]
#[repr(C)]
struct Pair {
    real: f64,
    imag: f64,
}

fn open(path: &Path) -> Result<Document> {
    let file = hdf5::File::open(path)?;
    let mut doc = Document {
        matlab: path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("mat")),
        ..Default::default()
    };
    if !doc.matlab {
        doc.attributes(&file, 0)?;
    }
    doc.group(&file, 0, None)?;
    if doc.nodes.is_empty() {
        return Err("No supported datasets".into());
    }
    Ok(doc)
}
fn classname(ds: &Dataset) -> String {
    ds.attr("MATLAB_class")
        .and_then(|a| a.read_scalar::<FixedAscii<64>>())
        .map(|v| v.as_str().to_owned())
        .unwrap_or_default()
}
#[derive(Clone, Copy, hdf5::H5Type)]
#[repr(C)]
struct ShortPair {
    r: f64,
    i: f64,
}
impl From<ShortPair> for Pair {
    fn from(v: ShortPair) -> Self {
        Self {
            real: v.r,
            imag: v.i,
        }
    }
}
impl Document {
    fn attributes(&mut self, obj: &hdf5::Location, depth: usize) -> Result<()> {
        use hdf5::types::{VarLenAscii, VarLenUnicode};
        for name in obj.attr_names()? {
            if self.nodes.len() >= MAX_NODES {
                return Err("Attribute limit".into());
            }
            let a = obj.attr(&name)?;
            let dt = a.dtype()?;
            let summary = match dt.to_descriptor() {
                Ok(Type::Float(_) | Type::Integer(_) | Type::Unsigned(_)) if a.size() <= 16 => {
                    a.read_raw::<f64>().map(|v| {
                        v.iter()
                            .map(|x| x.to_string())
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                }
                Ok(Type::VarLenUnicode) if a.ndim() == 0 => {
                    a.read_scalar::<VarLenUnicode>().map(|s| s.to_string())
                }
                Ok(Type::VarLenAscii) if a.ndim() == 0 => {
                    a.read_scalar::<VarLenAscii>().map(|s| s.to_string())
                }
                Ok(Type::FixedAscii(_)) if a.ndim() == 0 => {
                    a.read_scalar::<FixedAscii<256>>().map(|s| s.to_string())
                }
                _ => Ok(format!("{} elements", a.size())),
            }
            .unwrap_or_default()
            .chars()
            .take(512)
            .collect();
            self.nodes.push(Node {
                name: format!("@{name}"),
                depth,
                dims: a.shape(),
                class: "attr",
                summary,
                dataset: None,
                complex: false,
            });
        }
        Ok(())
    }
    fn group(&mut self, g: &Group, depth: usize, name: Option<String>) -> Result<()> {
        if depth > 48 || self.nodes.len() >= MAX_NODES {
            return Err("MAT group nesting limit".into());
        }
        let names = g
            .member_names()?
            .into_iter()
            .filter(|n| !self.matlab || !n.starts_with('#'))
            .collect::<Vec<_>>();
        if let Some(name) = name {
            self.nodes.push(Node {
                name,
                depth: depth - 1,
                dims: vec![1, 1],
                class: if self.matlab { "struct" } else { "group" },
                summary: format!("{} fields", names.len()),

                dataset: None,
                complex: false,
            });
        }
        if !self.matlab && depth > 0 {
            self.attributes(g, depth)?;
        }
        for key in names {
            if !matches!(g.link_info(&key)?.link_type, LinkType::Hard) {
                continue;
            }
            match g.loc_type_by_name(&key)? {
                LocationType::Group => self.group(&g.group(&key)?, depth + 1, Some(key))?,
                LocationType::Dataset => self.dataset(g.dataset(&key)?, depth, key)?,
                _ => {}
            }
        }
        Ok(())
    }
    fn dataset(&mut self, ds: Dataset, depth: usize, name: String) -> Result<()> {
        if depth > 48 || self.nodes.len() >= MAX_NODES {
            return Err("MAT field limit".into());
        }
        let dc = ds.dcpl()?;
        if !dc.external().is_empty() || matches!(ds.layout(), Layout::Virtual) {
            return Ok(());
        }
        let mut dims = ds.shape();
        if self.matlab {
            dims.reverse();
        }
        if dims.len() == 1 {
            dims.push(1);
        }
        if dims.len() > 32 {
            return Err("MAT rank exceeds 32".into());
        }
        let count = dims
            .iter()
            .try_fold(1usize, |v, &d| v.checked_mul(d))
            .ok_or("MAT dimensions overflow")?;
        let kind = if self.matlab {
            classname(&ds)
        } else {
            String::new()
        };
        let dt = ds.dtype()?;
        let Ok(descriptor) = dt.to_descriptor() else {
            return Ok(());
        };
        let short_pair = matches!(&descriptor,Type::Compound(c) if c.fields.len()==2 && ["r","i"].iter().all(|k|c.fields.iter().any(|f|f.name==*k)));
        let complex = short_pair
            || matches!(&descriptor,Type::Compound(c) if c.fields.len()==2 && ["real","imag"].iter().all(|k|c.fields.iter().any(|f|f.name==*k)));
        let class = match kind.as_str() {
            "double" => "double",
            "single" => "single",
            "uint8" => "uint8",
            "int8" => "int8",
            "uint16" => "uint16",
            "int16" => "int16",
            "uint32" => "uint32",
            "int32" => "int32",
            "uint64" => "uint64",
            "int64" => "int64",
            "char" => "char",
            "logical" => "logical",
            "cell" => "cell",
            _ => match &descriptor {
                Type::Reference(_) => "refs",
                Type::Integer(_) => match dt.size() {
                    1 => "int8",
                    2 => "int16",
                    4 => "int32",
                    _ => "int64",
                },
                Type::Unsigned(_) => match dt.size() {
                    1 => "uint8",
                    2 => "uint16",
                    4 => "uint32",
                    _ => "uint64",
                },
                Type::Float(_) if !self.matlab => {
                    if dt.size() == 4 {
                        "float32"
                    } else {
                        "float64"
                    }
                }
                Type::Float(_) => {
                    if dt.size() == 4 {
                        "single"
                    } else {
                        "double"
                    }
                }
                _ if complex => "complex",
                _ => "other",
            },
        };
        let mut node = Node {
            name,
            depth,
            dims,
            class,
            summary: String::new(),

            dataset: None,
            complex,
        };
        if count == 0 || self.matlab && ds.attr_names()?.iter().any(|s| s == "MATLAB_empty") {
            node.summary = "[]".into();
        } else if matches!(descriptor, Type::Reference(_)) {
            if count > MAX_NODES {
                return Err("Too many MAT references".into());
            }
            node.summary = format!("{count} entries");
            self.nodes.push(node);
            for (i, r) in ds.read_raw::<ObjectReference1>()?.iter().enumerate() {
                let label = format!("{{{}}}", i + 1);
                match ds.dereference(r) {
                    Ok(ReferencedObject::Dataset(d)) => self.dataset(d, depth + 1, label)?,
                    Ok(ReferencedObject::Group(g)) => self.group(&g, depth + 2, Some(label))?,
                    _ => {}
                }
            }
            return Ok(());
        } else if class == "char" {
            node.summary = if count <= 4096 {
                format!(
                    "'{}'",
                    String::from_utf16_lossy(&ds.read_raw::<u16>()?)
                        .chars()
                        .take(256)
                        .collect::<String>()
                )
            } else {
                format!("{count} chars")
            };
        } else if complex
            || matches!(
                descriptor,
                Type::Float(_) | Type::Integer(_) | Type::Unsigned(_)
            )
        {
            if count == 1 {
                node.summary = if complex {
                    let z = if short_pair {
                        Pair::from(ds.read_raw::<ShortPair>()?[0])
                    } else {
                        ds.read_raw::<Pair>()?[0]
                    };
                    format!("{} {:+}i", z.real, z.imag)
                } else if matches!(descriptor, Type::Unsigned(_)) {
                    ds.read_raw::<u64>()?[0].to_string()
                } else if matches!(descriptor, Type::Integer(_)) {
                    ds.read_raw::<i64>()?[0].to_string()
                } else {
                    ds.read_raw::<f64>()?[0].to_string()
                };
            } else {
                node.summary = if complex {
                    "complex".into()
                } else {
                    format!("{count} elements")
                };
                node.dataset = Some(ds.clone());
            }
        } else {
            node.summary = "unsupported".into();
        }
        self.nodes.push(node);
        if !self.matlab {
            self.attributes(&ds, depth + 1)?;
        }
        Ok(())
    }
}

mod boundary;
use boundary::Data;
fn read(doc: &Document, id: usize, order: &[usize], page: usize) -> Result<Data> {
    let node = doc.nodes.get(id).ok_or("Invalid variable")?;
    let ds = node.dataset.as_ref().ok_or("No dataset")?;
    let mut check = order.to_vec();
    check.sort_unstable();
    if order.len() < 2 || check.into_iter().ne(0..node.dims.len()) {
        return Err("Invalid axes".into());
    }
    if node.dims[order[0]] * node.dims[order[1]] > 64 * 1024 * 1024 {
        return Err("Plane too large".into());
    }
    let rank = node.dims.len();
    let axis = |d| if doc.matlab { rank - 1 - d } else { d };
    let mut axes = vec![Axis::Index(0); rank];
    for &d in &order[..2] {
        axes[axis(d)] = Axis::SliceTo {
            start: 0,
            step: 1,
            end: node.dims[d],
            block: 1,
        };
    }
    let mut p = page;
    for &d in &order[2..] {
        axes[axis(d)] = Axis::Index(p % node.dims[d]);
        p /= node.dims[d];
    }
    if p != 0 {
        return Err("Invalid plane".into());
    }
    let selection = Hyperslab::from(axes);
    let dtype = ds.dtype()?;
    macro_rules! read {
        ($t:ty) => {
            if ds.ndim() == 1 {
                ds.read_raw::<$t>()?
            } else {
                ds.read_slice_2d::<$t, _>(selection)?
                    .into_raw_vec_and_offset()
                    .0
            }
        };
    }
    let data = if node.complex {
        if matches!(dtype.to_descriptor()?,Type::Compound(c) if c.fields.iter().any(|f|f.name=="r"))
        {
            Data::Complex(read!(ShortPair).into_iter().map(Pair::from).collect())
        } else {
            Data::Complex(read!(Pair))
        }
    } else if dtype.size() == 8 && matches!(dtype.to_descriptor()?, Type::Integer(_)) {
        Data::Int(read!(i64))
    } else if dtype.size() == 8 && matches!(dtype.to_descriptor()?, Type::Unsigned(_)) {
        Data::Uint(read!(u64))
    } else {
        Data::Real(read!(f64))
    };

    Ok(data)
}
