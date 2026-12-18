//! Finder thumbnail / Quick Look extension bridge.
use super::*;
use std::ffi::{c_char, CStr};

/// # Safety
/// path is a NUL-terminated UTF-8 TIFF path, dst has edge*edge*4 writable bytes,
/// dimensions has space for two uint32_t values. Buffers cannot overlap.
#[no_mangle]
pub unsafe extern "C" fn iva_preview(
    path: *const c_char,
    edge: u32,
    dst: *mut u8,
    dimensions: *mut u32,
) -> bool {
    if path.is_null() || dst.is_null() || dimensions.is_null() || !(1..=2048).contains(&edge) {
        return false;
    }
    std::panic::catch_unwind(|| -> Result<()> {
        let path = Path::new(CStr::from_ptr(path).to_str()?);
        if !matches!(
            path.extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_lowercase()
                .as_str(),
            "tif" | "tiff"
        ) {
            return Err("TIFF required".into());
        }
        let frame = Stack::open(path)?.get(0)?;
        let size = frame.w.max(frame.h);
        let scale = edge.min(size) as f64 / size as f64;
        let w = (frame.w as f64 * scale).round().max(1.) as usize;
        let h = (frame.h as f64 * scale).round().max(1.) as usize;
        let buf = std::slice::from_raw_parts_mut(dst, w * h * 4);
        let [lo, hi] = frame.auto;
        for y in 0..h {
            for x in 0..w {
                let rgb = frame.sample(
                    (y * frame.h as usize / h) * frame.w as usize + x * frame.w as usize / w,
                );
                let base = (y * w + x) * 4;
                for c in 0..3 {
                    buf[base + c] = ((rgb[c] - lo) * 255. / (hi - lo)).round() as u8
                }
                buf[base + 3] = 255;
            }
        }
        dimensions.write(w as u32);
        dimensions.add(1).write(h as u32);
        Ok(())
    })
    .is_ok_and(|v| v.is_ok())
}
