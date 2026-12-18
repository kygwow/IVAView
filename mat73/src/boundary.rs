use super::*;
pub(super) enum Data {
    Real(Vec<f64>),
    Complex(Vec<Pair>),
    Int(Vec<i64>),
    Uint(Vec<u64>),
}

#[path = "abi.rs"]
mod abi;
use abi::*;

// The module retains ownership of both handles and buffers across the C ABI.
// No Rust allocator, error object or enum crosses the DLL boundary.
enum Owner {
    File(Document, Vec<u8>),
    Plane(Data),
    Error(String),
}
fn reply(f: impl FnOnce() -> Result<Owner> + std::panic::UnwindSafe) -> Reply {
    let owner = Box::new(match std::panic::catch_unwind(f) {
        Ok(Ok(x)) => x,
        Ok(Err(e)) => Owner::Error(e.to_string()),
        Err(_) => Owner::Error("Array decoder panic".into()),
    });
    let (kind, ptr, len) = match &*owner {
        Owner::Error(e) => (ERROR, e.as_ptr(), e.len()),
        Owner::File(_, v) => (META, v.as_ptr(), v.len()),
        Owner::Plane(Data::Real(v)) => (REAL, v.as_ptr().cast(), v.len()),
        Owner::Plane(Data::Complex(v)) => (COMPLEX, v.as_ptr().cast(), v.len()),
        Owner::Plane(Data::Int(v)) => (INT, v.as_ptr().cast(), v.len()),
        Owner::Plane(Data::Uint(v)) => (UINT, v.as_ptr().cast(), v.len()),
    };
    Reply {
        owner: Box::into_raw(owner).cast(),
        ptr,
        len,
        kind,
    }
}
#[no_mangle]
unsafe extern "C" fn iva_array_open_v1(path: *const u8, len: usize) -> Reply {
    reply(|| {
        let doc = open(Path::new(std::str::from_utf8(std::slice::from_raw_parts(
            path, len,
        ))?))?;
        let meta = serde_json::to_vec(&doc.nodes)?;
        Ok(Owner::File(doc, meta))
    })
}
#[no_mangle]
unsafe extern "C" fn iva_array_read_v1(
    file: *const std::ffi::c_void,
    id: usize,
    axes: *const usize,
    rank: usize,
    page: usize,
) -> Reply {
    reply(|| {
        let Owner::File(doc, _) = &*file.cast::<Owner>() else {
            return Err("Invalid MAT handle".into());
        };
        read(doc, id, std::slice::from_raw_parts(axes, rank), page).map(Owner::Plane)
    })
}
#[no_mangle]
unsafe extern "C" fn iva_array_free_v1(owner: *mut std::ffi::c_void) {
    drop(Box::from_raw(owner.cast::<Owner>()));
}
