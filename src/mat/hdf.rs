//! Load optional array codecs from the application directory, never the image folder.
use super::*;
use libloading::Library;
use std::{ffi::c_void, sync::OnceLock};
#[path = "../../mat73/src/abi.rs"]
mod abi;
use abi::*;

struct Api {
    open: unsafe extern "C" fn(*const u8, usize) -> Reply,
    read: unsafe extern "C" fn(*const c_void, usize, *const usize, usize, usize) -> Reply,
    free: unsafe extern "C" fn(*mut c_void),
    _library: Library,
}
static ARRAYS: OnceLock<Api> = OnceLock::new();
static CODEC: OnceLock<Api> = OnceLock::new();
fn api(allow_load: bool, arrays: bool) -> Result<&'static Api> {
    let (codec, name) = if arrays {
        (&ARRAYS, "iva_arrays")
    } else {
        (&CODEC, "iva_mat73")
    };
    if let Some(a) = codec.get() {
        return Ok(a);
    }
    if !allow_load {
        return Err("Deferred array thumbnail".into());
    }
    let exe = std::env::current_exe()?;
    let dir = exe.parent().unwrap();
    #[cfg(test)]
    let dir = dir
        .ancestors()
        .find(|p| p.ends_with("release") || p.ends_with("debug"))
        .unwrap_or(dir);
    let path = dir.join("Codecs").join(libloading::library_filename(name));
    // Versioned C symbols. Keep one library alive through all file and slab drops.
    unsafe {
        let lib =
            Library::new(&path).map_err(|e| format!("Array codec {}: {e}", path.display()))?;
        let _ = codec.set(Api {
            open: *lib.get(b"iva_array_open_v1")?,
            read: *lib.get(b"iva_array_read_v1")?,
            free: *lib.get(b"iva_array_free_v1")?,
            _library: lib,
        });
    }
    Ok(codec.get().unwrap())
}
struct Buffer(Reply, &'static Api);
// Codecs synchronize reads with hdf5-metno or the archive cache mutex.
// A borrow keeps the allocation alive until all readers finish.
unsafe impl Send for Buffer {}
unsafe impl Sync for Buffer {}
impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe { (self.1.free)(self.0.owner) }
    }
}
impl Buffer {
    fn check(self) -> Result<Self> {
        if self.0.kind == ERROR {
            return Err(String::from_utf8_lossy(self.bytes()).into_owned().into());
        }
        Ok(self)
    }
    fn bytes(&self) -> &[u8] {
        // Metadata and errors have byte lengths in ABI v1.
        assert!(matches!(self.0.kind, META | ERROR));
        unsafe { std::slice::from_raw_parts(self.0.ptr, self.0.len) }
    }
}
pub(super) struct File(Buffer, bool);
#[derive(serde::Deserialize)]
struct Metadata {
    name: String,
    depth: usize,
    class: String,
    summary: String,
    dims: Vec<usize>,
    dataset: bool,
    complex: bool,
}
pub(super) fn open(path: &Path, allow_load: bool) -> Result<Document> {
    let matlab = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("mat"));
    let arrays = path.extension().is_some_and(|e| {
        ["npy", "npz", "csv", "tsv"]
            .iter()
            .any(|ext| e.eq_ignore_ascii_case(ext))
    });
    let path = path.to_str().ok_or("Invalid array path")?;
    let api = api(allow_load, arrays)?;
    let buffer = Buffer(unsafe { (api.open)(path.as_ptr(), path.len()) }, api).check()?;
    let meta: Vec<Metadata> = serde_json::from_slice(buffer.bytes())?;
    let file = Arc::new(File(buffer, matlab));
    let nodes = meta
        .into_iter()
        .map(|m| Node {
            name: m.name,
            depth: m.depth,
            class: m.class,
            summary: m.summary,
            dims: m.dims,
            values: None,
            imag: None,
            complex: m.complex,
            dataset: m.dataset.then(|| file.clone()),
        })
        .collect();
    Ok(Document {
        nodes,
        ..Default::default()
    })
}
pub(super) struct Slab {
    selection: Selection,
    page: usize,
    w: usize,
    h: usize,
    data: Buffer,
    transpose: bool,
}
impl Slab {
    pub(super) fn matches(&self, s: &Selection, page: usize) -> bool {
        self.page == page && self.selection.id == s.id && self.selection.order == s.order
    }
    pub(super) fn read(file: &File, s: &Selection, node: &Node, page: usize) -> Result<Self> {
        let (h, w) = s.size(node);

        let File(handle, matlab) = file;
        let api = handle.1;
        let data = Buffer(
            unsafe { (api.read)(handle.0.owner, s.id, s.order.as_ptr(), s.order.len(), page) },
            api,
        )
        .check()?;
        if data.0.len != w * h || !matches!(data.0.kind, REAL | COMPLEX | INT | UINT) {
            return Err("Invalid array plane".into());
        }
        Ok(Self {
            selection: s.clone(),
            page,
            w,
            h,
            data,
            transpose: *matlab == (s.order[0] < s.order[1]),
        })
    }
    fn index(&self, i: usize) -> usize {
        if self.transpose {
            i % self.w * self.h + i / self.w
        } else {
            i
        }
    }
    pub(super) fn value(&self, i: usize, component: Component) -> f64 {
        let j = self.index(i);

        // The codec keeps the typed Vec aligned and alive until Buffer::drop.
        let b = &self.data.0;
        assert!(j < b.len);
        unsafe {
            match b.kind {
                REAL => *b.ptr.cast::<f64>().add(j),
                COMPLEX => {
                    let [re, im] = *b.ptr.cast::<[f64; 2]>().add(j);
                    component.value(re, im)
                }
                UINT => *b.ptr.cast::<u64>().add(j) as f64,
                INT => *b.ptr.cast::<i64>().add(j) as f64,
                _ => unreachable!(),
            }
        }
    }
    pub(super) fn exact(&self, i: usize, component: Component) -> Option<String> {
        if i >= self.w * self.h {
            return None;
        }
        let j = self.index(i);
        let b = &self.data.0;
        Some(unsafe {
            match b.kind {
                INT => (*b.ptr.cast::<i64>().add(j)).to_string(),
                UINT => (*b.ptr.cast::<u64>().add(j)).to_string(),
                _ => self.value(i, component).to_string(),
            }
        })
    }
}
