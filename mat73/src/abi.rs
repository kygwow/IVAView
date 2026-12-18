//! Shared C ABI. len counts elements (pairs for complex), or bytes for metadata/errors.
//! ptr is immutable and valid until exactly one free(owner) in the originating module.
pub const ERROR: u32 = 0;
pub const META: u32 = 1;
pub const REAL: u32 = 2;
pub const COMPLEX: u32 = 3;
pub const INT: u32 = 4;
pub const UINT: u32 = 5;
#[repr(C)]
pub struct Reply {
    pub owner: *mut std::ffi::c_void,
    pub ptr: *const u8,
    pub len: usize,
    pub kind: u32,
}
