use iva_core::Stack;
use std::path::PathBuf;
#[test]
fn image_fixtures() {
    let Some(dir) = std::env::var_os("IVA_FIXTURES") else {
        return;
    };
    let dir = PathBuf::from(dir);
    let codecs = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("Codecs");
    for sub in ["science", "codec-tests", "stills"] {
        for file in std::fs::read_dir(dir.join(sub)).unwrap().flatten() {
            let p = file.path();
            if !p.is_file() {
                continue;
            }
            let name = p.file_name().unwrap().to_string_lossy();
            println!("{name}");
            let result = Stack::with_codecs(&p, Some(&codecs));
            if name.starts_with("bad.") {
                assert!(result.is_err());
                continue;
            }
            let mut st = result.unwrap();
            st.index().unwrap();
            let f = st.get(0).unwrap();
            println!(
                "{} x {} {} count={} delay={} {:?}",
                f.w,
                f.h,
                f.label(),
                st.count,
                f.delay,
                st.layout.as_ref().map(|l| [l.z, l.c, l.t])
            );
            if name.starts_with("anim.") || name.starts_with("restore.") {
                assert_eq!(st.count, 3);
                assert!(f.delay > 0);
                for i in [1, 2, 0] {
                    assert_eq!(st.get(i).unwrap().w, 64);
                }
            }
            if name == "TZCYX.ome.tif" {
                let path = std::ffi::CString::new(p.to_str().unwrap()).unwrap();
                let mut buf = [0u8; 16 * 16 * 4];
                let mut dims = [0u32; 2];
                assert!(unsafe {
                    iva_core::preview::iva_preview(
                        path.as_ptr(),
                        16,
                        buf.as_mut_ptr(),
                        dims.as_mut_ptr(),
                    )
                });
                assert_eq!(dims, [16, 11]);
                assert_eq!(buf[3], 255);
                assert!(buf[16 * 11 * 4 - 4] > 220);
            }
            if sub != "science" {
                continue;
            }
            if name.starts_with("speed.") {
                assert_eq!(st.layout.as_ref().unwrap().c, 3);
                continue;
            }
            if st.count == 1 {
                continue;
            }
            let layout = st.layout.clone().expect("scientific axes");
            for i in 0..st.count {
                let [z, c, t] = layout.coords(i);
                let val = (10000 * t + 1000 * z + 100 * c + 4) as f32;
                let expected = if name.starts_with("float") {
                    val / 8. - 1.25
                } else {
                    val
                };
                let f = st.get(i).unwrap();
                assert_eq!(f.sample(4)[0], expected, "{name} index {i}");
            }
            let mut channels = layout.channels.clone();
            for (i, ch) in channels.iter_mut().enumerate() {
                ch.color = if i == 0 { [255, 0, 0] } else { [0, 255, 0] };
                ch.range = Some([0., 255.]);
            }
            if !name.starts_with("float") {
                let f = st.composite(0, &channels).unwrap();
                assert_eq!(f.sample(4), [4., 104., 0.]);
            }
        }
    }
}
