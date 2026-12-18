use super::*;
use image::{
    codecs::{gif::GifDecoder, png::PngDecoder, webp::WebPDecoder},
    AnimationDecoder,
};
fn frames(path: &Path, ext: &str) -> Result<image::Frames<'static>> {
    let input = BufReader::new(File::open(path)?);
    Ok(match ext {
        "gif" => GifDecoder::new(input)?.into_frames(),
        "webp" => WebPDecoder::new(input)?.into_frames(),
        _ => PngDecoder::new(input)?.apng()?.into_frames(),
    })
}
fn rgba(im: image::RgbaImage) -> Result<Frame> {
    Frame::new(im.width(), im.height(), Pixels::Color(im.into_raw()))
}
pub fn extended(path: &Path, ext: &str, _folder: &Path) -> Result<(Frame, usize, Option<Reader>)> {
    if ext == "svg" {
        let opt = resvg::usvg::Options::default();
        let tree = resvg::usvg::Tree::from_data(&std::fs::read(path)?, &opt)?;
        let size = tree.size().to_int_size();
        if u64::from(size.width()) * u64::from(size.height()) > 67108864 {
            return Err("Large SVG".into());
        }
        let mut pix =
            resvg::tiny_skia::Pixmap::new(size.width(), size.height()).ok_or("Invalid SVG")?;
        resvg::render(&tree, Default::default(), &mut pix.as_mut());
        let mut v = pix.take();
        for p in v.chunks_exact_mut(4) {
            if p[3] > 0 {
                for i in 0..3 {
                    p[i] = (p[i] as u32 * 255 / p[3] as u32).min(255) as u8;
                }
            }
        }
        return Ok((
            Frame::new(size.width(), size.height(), Pixels::Color(v))?,
            1,
            None,
        ));
    }
    if ext == "exr" {
        let im = image::open(path)?.into_rgba32f();
        return Ok((
            Frame::new(im.width(), im.height(), Pixels::Linear(im.into_raw()))?,
            1,
            None,
        ));
    }
    if matches!(ext, "png" | "apng" | "gif" | "webp") {
        let path = path.to_owned();
        let ext = ext.to_owned();
        let mut decoded = vec![];
        let mut used = 0;
        for item in frames(&path, &ext)? {
            let item = item?;
            let (a, b) = item.delay().numer_denom_ms();
            let mut f = rgba(item.into_buffer())?;
            used += f.bytes().len();
            if used > 256 * 1024 * 1024 || decoded.len() >= 10000 {
                return Err("Animation exceeds 256 MiB limit".into());
            }
            f.delay = if a == 0 { 100 } else { (a / b.max(1)).max(10) };
            f.passes = 0;
            decoded.push(f)
        }
        if decoded.is_empty() {
            return Err("Empty animation".into());
        }
        let n = decoded.len();
        let mut first = decoded.remove(0);
        if n == 1 {
            first.delay = 0;
            return Ok((first, 1, None));
        }
        let read = move |i: usize| -> Result<Frame> {
            let item = if i == 0 {
                let first = frames(&path, &ext)?.next().ok_or("Missing first frame")??;
                let (a, b) = first.delay().numer_denom_ms();
                let mut f = rgba(first.into_buffer())?;
                f.delay = if a == 0 { 100 } else { (a / b.max(1)).max(10) };
                f.passes = 0;
                return Ok(f);
            } else {
                &decoded[i - 1]
            };
            let mut f = Frame::new(item.w, item.h, Pixels::Color(item.bytes().to_vec()))?;
            f.delay = item.delay;
            f.passes = 0;
            Ok(f)
        };
        return Ok((first, n, Some(Box::new(read))));
    }
    #[cfg(target_os = "macos")]
    {
        use std::ffi::{c_char, CString};
        use std::os::unix::ffi::OsStrExt;

        #[derive(Default)]
        struct Output(u32, u32, Vec<u16>);
        type Allocate = unsafe extern "C" fn(*mut Output, u32, u32) -> *mut u16;
        type Decode = unsafe extern "C" fn(*const c_char, *mut Output, Allocate) -> i32;
        unsafe extern "C" fn allocate(dst: *mut Output, w: u32, h: u32) -> *mut u16 {
            let n = w as usize * h as usize * 4;
            let mut buf = Vec::new();
            if buf.try_reserve_exact(n).is_err() {
                return std::ptr::null_mut();
            }
            buf.resize(n, 0);
            *dst = Output(w, h, buf);
            (*dst).2.as_mut_ptr()
        }
        let path = CString::new(path.as_os_str().as_bytes())?;
        let mut out = Output::default();
        // The synchronous callback owns the pixel buffer on the Rust side.
        unsafe {
            let module = libloading::Library::new(_folder.join("libiva_imageio.dylib"))?;
            let decode = module.get::<Decode>(b"iva_imageio")?;
            if decode(path.as_ptr(), &mut out, allocate) == 0 {
                return Err("This file is not supported by macOS ImageIO".into());
            }
        }
        let mut frame = Frame::new(out.0, out.1, Pixels::Wide(out.2))?;
        frame
            .tags
            .push(("Decoder", "macOS ImageIO · sRGB composite".into()));
        Ok((frame, 1, None))
    }
    #[cfg(not(target_os = "macos"))]
    Err("Unsupported format on this platform".into())
}
