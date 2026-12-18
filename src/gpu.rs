use crate::data::{Frame, Pixels, Result};
use std::sync::Arc;
use wgpu::*;
use winit::window::Window;

pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
    pub surface: Surface<'static>,
    pub config: SurfaceConfiguration,
    pub gui: egui_wgpu::Renderer,
    pipeline: RenderPipeline,
    uniform: Buffer,
    // Weak keys never keep discarded source pixels alive.
    binding: Option<(std::sync::Weak<Frame>, BindGroup, usize)>,
    recent: std::collections::VecDeque<(std::sync::Weak<Frame>, BindGroup, usize)>,
    pub adapter: String,
}
impl Gpu {
    pub fn instance() -> Instance {
        Instance::new(&InstanceDescriptor {
            backends: wgpu::Backends::from_env().unwrap_or(if cfg!(windows) {
                Backends::VULKAN
            } else {
                Backends::PRIMARY
            }),
            ..Default::default()
        })
    }
    pub fn surface(win: Arc<Window>, instance: Instance) -> Result<(Instance, Surface<'static>)> {
        let surface = instance.create_surface(win.clone())?;
        Ok((instance, surface))
    }
    pub async fn new(
        win: Arc<Window>,
        (instance, surface): (Instance, Surface<'static>),
    ) -> Result<Self> {
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::LowPower,
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .ok_or("No GPU available")?;
        let info = adapter.get_info();
        let (device, queue) = adapter
            .request_device(
                &DeviceDescriptor {
                    memory_hints: MemoryHints::MemoryUsage,
                    required_limits: Limits::default().using_resolution(adapter.limits()),
                    ..Default::default()
                },
                None,
            )
            .await?;
        let size = win.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("Unsupported surface")?;
        let caps = surface.get_capabilities(&adapter);
        if let Some(&format) = caps
            .formats
            .iter()
            .find(|x| matches!(x, TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm))
        {
            config.format = format;
        }
        let gui = egui_wgpu::Renderer::new(&device, config.format, None, 1, false);
        let shader = device.create_shader_module(include_wgsl!("image.wgsl"));
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                targets: &[Some(config.format.into())],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        let uniform = device.create_buffer(&BufferDescriptor {
            label: None,
            size: 48,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Ok(Self {
            device,
            queue,
            surface,
            config,
            gui,
            pipeline,
            uniform,
            binding: None,
            recent: Default::default(),
            adapter: format!("{} / {:?}", info.name, info.backend),
        })
    }
    pub fn configure(&mut self, w: u32, h: u32) {
        self.config.width = w.max(1);
        self.config.height = h.max(1);
        self.surface.configure(&self.device, &self.config);
    }
    pub fn image(
        &mut self,
        enc: &mut CommandEncoder,
        target: &TextureView,
        f: Option<&Arc<Frame>>,
        mut params: [f32; 12],
    ) -> bool {
        let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
            color_attachments: &[Some(RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(Color {
                        r: 0.047,
                        g: 0.059,
                        b: 0.082,
                        a: 1.,
                    }),
                    store: StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        let Some(f) = f else {
            self.binding = None;
            self.recent.clear();
            return true;
        };
        if f.w.max(f.h) > self.device.limits().max_texture_dimension_2d {
            return false;
        }
        let (format, bpp, kind) = match f.data {
            Pixels::Gray(_) => (TextureFormat::R8Uint, 1, 0.),
            Pixels::Word(_) => (TextureFormat::R16Uint, 2, 0.),
            Pixels::Float(_) => (TextureFormat::R32Uint, 4, 1.),
            Pixels::Linear(_) => (TextureFormat::Rgba32Uint, 16, 4.),
            Pixels::Color(_) => (TextureFormat::Rgba8Uint, 4, 2.),
            Pixels::Wide(_) => (TextureFormat::Rgba16Uint, 8, 3.),
        };
        if self
            .binding
            .as_ref()
            .is_none_or(|x| x.0.as_ptr() != Arc::as_ptr(f))
        {
            self.recent.retain(|x| x.0.strong_count() > 0);
            let cached = self
                .recent
                .iter()
                .position(|x| x.0.as_ptr() == Arc::as_ptr(f))
                .and_then(|i| self.recent.remove(i));
            if let Some(prev) = self.binding.take() {
                if prev.0.strong_count() > 0 && prev.2 <= 4 * 1024 * 1024 {
                    self.recent.push_front(prev);
                }
            }
            while self.recent.len() > 8
                || self.recent.iter().map(|x| x.2).sum::<usize>() > 12 * 1024 * 1024
            {
                self.recent.pop_back();
            }
            self.binding = cached;
        }
        if self.binding.is_none() {
            let size = Extent3d {
                width: f.w,
                height: f.h,
                depth_or_array_layers: 1,
            };
            let tex = self.device.create_texture(&TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
            });
            // Limit transient staging memory for multi-megapixel planes.
            let stride = f.w * bpp;
            let rows = (4 * 1024 * 1024 / stride).max(1);
            for (index, bytes) in f.bytes().chunks((stride * rows) as usize).enumerate() {
                let mut copy = tex.as_image_copy();
                copy.origin.y = index as u32 * rows;
                let height = bytes.len() as u32 / stride;
                self.queue.write_texture(
                    copy,
                    bytes,
                    TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(stride),
                        rows_per_image: None,
                    },
                    Extent3d { height, ..size },
                );
                if copy.origin.y + height < f.h {
                    self.queue.submit([]);
                    let _ = self.device.poll(Maintain::Wait);
                }
            }
            let group = self.device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &self.pipeline.get_bind_group_layout(0),
                entries: &[
                    BindGroupEntry {
                        binding: 0,
                        resource: BindingResource::TextureView(
                            &tex.create_view(&Default::default()),
                        ),
                    },
                    BindGroupEntry {
                        binding: 1,
                        resource: self.uniform.as_entire_binding(),
                    },
                ],
            });
            self.binding = Some((Arc::downgrade(f), group, f.bytes().len()));
        }
        params[7] = kind;
        params[9] = self.config.format.is_srgb() as u8 as f32;
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&params));
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.binding.as_ref().unwrap().1, &[]);
        pass.draw(0..3, 0..1);
        true
    }
}
