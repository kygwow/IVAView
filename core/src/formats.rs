use super::*;
pub const RAW: &[&str] = &[
    "dng", "cr2", "cr3", "crw", "nef", "nrw", "arw", "sr2", "srf", "raf", "orf", "rw2", "pef",
    "srw", "3fr", "iiq", "mos", "erf", "kdc", "dcr", "mef", "mrw", "rwl", "x3f", "raw",
];
pub const BASIC: &[&str] = &["tif", "tiff", "jpg", "jpeg", "bmp", "png", "ico"];
pub const EXTRA: &[&str] = &[
    "webp", "gif", "svg", "apng", "heic", "heif", "avif", "jxl", "psd", "exr",
];
pub fn extensions() -> impl Iterator<Item = &'static str> {
    BASIC.iter().chain(EXTRA).chain(RAW).copied()
}
pub(crate) fn animated(path: &Path) -> Result<bool> {
    use std::io::{Read, Seek, SeekFrom};
    let mut r = BufReader::new(File::open(path)?);
    r.seek(SeekFrom::Start(33))?;
    let mut chunk = [0u8; 8];
    while r.read_exact(&mut chunk).is_ok() {
        match &chunk[4..] {
            b"acTL" => return Ok(true),
            b"IDAT" | b"IEND" => break,
            _ => {
                r.seek(SeekFrom::Current(
                    u32::from_be_bytes(chunk[..4].try_into()?) as i64 + 4,
                ))?;
            }
        }
    }
    Ok(false)
}
impl Frame {
    pub fn scalar(&self) -> bool {
        matches!(
            self.data,
            Pixels::Gray(_) | Pixels::Word(_) | Pixels::Float(_)
        )
    }
    pub fn histogram(&self, bins: usize, limit: usize) -> Vec<u64> {
        let mut out = vec![0; bins];
        if bins == 0 {
            return out;
        }
        let n = self.w as usize * self.h as usize;
        for i in (0..n).step_by((n / limit.max(1)).max(1)) {
            let p = self.sample(i);
            let v = if self.scalar() {
                p[0]
            } else {
                0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]
            };
            if v.is_finite() {
                let j = ((v - self.bounds[0]) / (self.bounds[1] - self.bounds[0]) * bins as f32)
                    as usize;
                out[j.min(bins - 1)] += 1;
            }
        }
        out
    }
}
