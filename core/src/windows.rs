//! ABI from native/windows/codec_api.h and still_api.h. The owning worker
//! never moves a COM apartment or codec pointer between threads.
use super::*;
use libloading::os::windows::Library;
use std::{
    ffi::c_void,
    os::windows::ffi::OsStrExt,
    ptr::null_mut,
    sync::{mpsc, OnceLock},
};

static LIBS: [OnceLock<Library>; 4] = [const { OnceLock::new() }; 4];
fn library(index: usize, folder: &Path) -> Result<&'static Library> {
    let name = ["IVACodecs.dll", "IVACamera.dll", "IVAPsd.dll", "IVAExr.dll"][index];
    if let Some(lib) = LIBS[index].get() {
        return Ok(lib);
    }
    let file = folder.join(name);
    if !file.is_absolute() {
        return Err("Codec folder must be absolute".into());
    }
    // Only resolve dependencies beside the trusted module or in System32.
    let lib = unsafe { Library::load_with_flags(&file, 0x100 | 0x800) }
        .map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(LIBS[index].get_or_init(|| lib))
}
#[repr(C)]
#[derive(Default)]
struct Image {
    w: u32,
    h: u32,
    count: u32,
    delay: u32,
    passes: u32,
    rgba: *const u8,
}
type Read = unsafe extern "C" fn(*mut *mut c_void, *const u16, u32, *mut Image) -> bool;
type Close = unsafe extern "C" fn(*mut c_void);
#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, flags: u32) -> i32;
    fn CoUninitialize();
}
fn area(w: u32, h: u32) -> Option<usize> {
    let n = (w as usize).checked_mul(h as usize)?;
    (1..=134217728).contains(&n).then_some(n)
}

pub fn extended(path: &Path, ext: &str, folder: &Path) -> Result<(Frame, usize, Option<Reader>)> {
    let index = match ext {
        "psd" => 2,
        "exr" => 3,
        _ if RAW.contains(&ext) => 1,
        _ => 0,
    };
    let lib = library(index, folder)?;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    if index != 0 {
        return Ok((still(lib, &wide, false)?, 1, None));
    }
    let read = unsafe { *lib.get::<Read>(b"ivaRead\0")? };
    let close = unsafe { *lib.get::<Close>(b"ivaClose\0")? };
    let (commands, rx) = mpsc::channel::<u32>();
    let (tx, response) = mpsc::channel::<Result<(Frame, usize)>>();
    std::thread::spawn(move || unsafe {
        let com = CoInitializeEx(null_mut(), 0);
        let mut session = null_mut();
        while let Ok(i) = rx.recv() {
            let mut im = Image::default();
            let item = (|| -> Result<_> {
                if !read(&mut session, wide.as_ptr(), i, &mut im)
                    || im.rgba.is_null()
                    || im.count == 0
                    || im.count > 100000
                {
                    return Err("Unsupported or damaged image".into());
                }
                let n = area(im.w, im.h).ok_or("Invalid image dimensions")?;
                // The DLL owns this buffer until the next call.
                let mut f = Frame::new(
                    im.w,
                    im.h,
                    Pixels::Color(std::slice::from_raw_parts(im.rgba, n * 4).to_vec()),
                )?;
                if im.count > 1 {
                    f.delay = if im.delay == 0 {
                        100
                    } else {
                        im.delay.clamp(10, 65535000)
                    };
                    f.passes = im.passes;
                }
                Ok((f, im.count as usize))
            })();
            if tx.send(item).is_err() {
                break;
            }
        }
        if !session.is_null() {
            close(session)
        }
        if com >= 0 {
            CoUninitialize()
        }
    });
    let fetch = move |i| -> Result<(Frame, usize)> {
        commands.send(i)?;
        response.recv()?
    };
    let (first, n) = fetch(0)?;
    let reader: Option<Reader> = if n > 1 {
        Some(Box::new(move |i| Ok(fetch(i as u32)?.0)))
    } else {
        None
    };
    Ok((first, n, reader))
}
#[repr(C)]
struct Output {
    owner: *mut Storage,
    allocate: extern "C" fn(*mut Output, u32, u32, i32, i32, bool) -> bool,
    samples: *mut u16,
    linear: *mut f32,
    alpha: *mut u8,
}
#[derive(Default)]
struct Storage {
    w: u32,
    h: u32,
    c: usize,
    bits: i32,
    ints: Vec<u16>,
    floats: Vec<f32>,
    alpha: Vec<u8>,
}
extern "C" fn allocate(ptr: *mut Output, w: u32, h: u32, c: i32, bits: i32, alpha: bool) -> bool {
    let Some(n) = area(w, h) else { return false };
    if !matches!(c, 1 | 3) || !matches!(bits, 8 | 16 | 32) || n * c as usize > 180000000 {
        return false;
    }
    // Storage and Output are live for the synchronous DLL call only.
    let out = unsafe { &mut *ptr };
    let s = unsafe { &mut *out.owner };
    s.w = w;
    s.h = h;
    s.c = c as usize;
    s.bits = bits;
    s.ints = vec![0; n * s.c];
    out.samples = s.ints.as_mut_ptr();
    if bits == 32 {
        s.floats = vec![0.; n * s.c];
        out.linear = s.floats.as_mut_ptr();
    }
    if alpha {
        s.alpha = vec![255; n];
        out.alpha = s.alpha.as_mut_ptr();
    }
    true
}
pub fn camera_preview(path: &Path, folder: &Path) -> Result<Frame> {
    let wide: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
    let lib = library(1, folder)?;
    let com = unsafe { CoInitializeEx(null_mut(), 0) };
    let result = still(lib, &wide, true);
    if com >= 0 {
        unsafe { CoUninitialize() };
    }
    result
}
fn still(lib: &Library, path: &[u16], preview: bool) -> Result<Frame> {
    type ReadStill = unsafe extern "C" fn(*const u16, bool, *mut Output) -> bool;
    let mut s = Storage::default();
    let mut out = Output {
        owner: &mut s,
        allocate,
        samples: null_mut(),
        linear: null_mut(),
        alpha: null_mut(),
    };
    if !unsafe { lib.get::<ReadStill>(b"ivaReadStill\0")?(path.as_ptr(), preview, &mut out) }
        || s.c == 0
    {
        return Err("Still image decode failed".into());
    }
    let gray = s.c == 1 && s.alpha.is_empty();
    let alpha = |i: usize| s.alpha.get(i).copied().unwrap_or(255);
    let px = match s.bits {
        32 if gray => Pixels::Float(s.floats),
        16 if gray => Pixels::Word(s.ints),
        8 if gray => Pixels::Gray(s.ints.into_iter().map(|v| v as u8).collect()),
        32 => Pixels::Linear(
            s.floats
                .chunks_exact(s.c)
                .enumerate()
                .flat_map(|(i, v)| [v[0], v[1 % s.c], v[2 % s.c], alpha(i) as f32 / 255.])
                .collect(),
        ),
        16 => Pixels::Wide(
            s.ints
                .chunks_exact(s.c)
                .enumerate()
                .flat_map(|(i, v)| [v[0], v[1 % s.c], v[2 % s.c], alpha(i) as u16 * 257])
                .collect(),
        ),
        _ => Pixels::Color(
            s.ints
                .chunks_exact(s.c)
                .enumerate()
                .flat_map(|(i, v)| [v[0] as u8, v[1 % s.c] as u8, v[2 % s.c] as u8, alpha(i)])
                .collect(),
        ),
    };
    Frame::new(s.w, s.h, px)
}
