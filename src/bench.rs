use super::*;
use wgpu::*;
#[derive(Default)]
pub struct Perf {
    pub first: f64,
    pub gpu_begin: Option<Instant>,
    pub decode: f64,
    pub plane: f64,
    pub gpu: f64,
    pub tick: Option<Instant>,
    pub target: Option<Texture>,
    index: usize,
}
impl Perf {
    pub fn capture(&self, g: &Gpu, path: PathBuf) {
        let tex = self.target.as_ref().unwrap();
        let size = tex.size();
        let stride = (size.width * 4).next_multiple_of(256);
        let buf = g.device.create_buffer(&BufferDescriptor {
            label: None,
            size: stride as u64 * size.height as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = g.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            tex.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buf,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: None,
                },
            },
            size,
        );
        g.queue.submit([enc.finish()]);
        buf.slice(..).map_async(MapMode::Read, |r| r.unwrap());
        let _ = g.device.poll(Maintain::Wait);
        let bytes = buf.slice(..).get_mapped_range();
        let mut image = image::RgbaImage::new(size.width, size.height);
        for (x, y, p) in image.enumerate_pixels_mut() {
            let i = (y * stride + x * 4) as usize;
            p.0.copy_from_slice(&bytes[i..i + 4]);
            if g.config.format.remove_srgb_suffix() == TextureFormat::Bgra8Unorm {
                p.0.swap(0, 2);
            }
        }
        image.save(path).unwrap();
    }
    pub fn prepare(&mut self, g: &Gpu) {
        self.target = Some(g.device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d {
                width: g.config.width,
                height: g.config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: g.config.format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        }));
    }
}
impl App {
    pub fn advance(&mut self, el: &ActiveEventLoop) {
        assert_eq!(
            self.frame.as_ref().unwrap().sample(0)[0],
            (self.perf.index % 3 * 100) as f32
        );
        self.draw();
        if self.perf.index == 0 {
            self.perf.tick = Some(Instant::now());
        }
        if self.perf.index < 20 {
            self.perf.index += 1;
            self.goto(self.perf.index % 3);
            return;
        }
        let step = ms(self.perf.tick.unwrap()) / 20.;
        let t = Instant::now();
        for i in 0..20 {
            self.view.range[0] = i as f32;
            self.draw();
        }
        let levels = ms(t) / 20.;
        let first = self.perf.first;
        let gpu = self.perf.gpu;
        let g = self.gpu.as_mut().unwrap();
        let mut report = format!(
            "first={first:.4}\ngpu={gpu:.4}\nstep={step:.4}\nlevels={levels:.4}\nadapter={}\n",
            g.adapter
        );
        let target = self.perf.target.as_ref().unwrap();
        let size = target.size();
        let xy = vec2(size.width as f32, size.height as f32);
        let surface = target.create_view(&Default::default());
        let mut v = View::default();
        // Verify output on the real GPU, including all kernels and float decoding.
        let stride = (size.width * 4).next_multiple_of(256);
        let buf = g.device.create_buffer(&BufferDescriptor {
            label: None,
            size: stride as u64 * size.height as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        for (data, hi) in [
            (data::Pixels::Word(vec![0, 32768, 65535]), 65535.),
            (data::Pixels::Float(vec![-1., 0., 1.]), 1.),
        ] {
            let frame = Arc::new(Frame::new(3, 1, data).unwrap());
            v.range = [if hi == 1. { -1. } else { 0. }, hi];
            for filter in 0..5 {
                v.filter = filter;
                let mut enc = g.device.create_command_encoder(&Default::default());
                assert!(g.image(&mut enc, &surface, Some(&frame), v.params(&frame, xy)));
                enc.copy_texture_to_buffer(
                    target.as_image_copy(),
                    TexelCopyBufferInfo {
                        buffer: &buf,
                        layout: TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(stride),
                            rows_per_image: None,
                        },
                    },
                    target.size(),
                );
                g.queue.submit([enc.finish()]);
                buf.slice(..).map_async(MapMode::Read, |r| r.unwrap());
                let _ = g.device.poll(Maintain::Wait);
                {
                    let bytes = buf.slice(..).get_mapped_range();
                    let sample = |x: u32| bytes[((size.height / 2) * stride + 4 * x) as usize];
                    assert!(sample(size.width / 2).abs_diff(128) <= 2);
                    assert!(sample(size.width / 6) < 30 && sample(5 * size.width / 6) > 225);
                }
                buf.unmap();
            }
        }
        report.push_str("readback=pass\n");
        std::fs::write(&self.args[3], report).unwrap();
        el.exit();
    }
}
