//! The GPU, and drawing a [`GpuCanvas`]'s frame on it: into a texture that can be
//! read back (screenshot tests, benchmarks), or into a window.

use core::fmt;
use std::sync::mpsc;

use vello::wgpu::{self, util::TextureBlitter};
use vello::{AaConfig, AaSupport, RenderParams, Renderer, RendererOptions, peniko::Color};

use crate::canvas::GpuCanvas;

/// What can go wrong on the way to the GPU.
#[derive(Debug)]
pub enum GpuError {
    /// No adapter (GPU or software renderer) was found.
    NoAdapter(wgpu::RequestAdapterError),
    /// The adapter would not open a device with what vello needs.
    NoDevice(wgpu::RequestDeviceError),
    /// Vello could not set up its pipelines, or draw.
    Vello(vello::Error),
    /// The window's surface could not be created.
    Surface(wgpu::CreateSurfaceError),
    /// The window's surface offers neither `Rgba8Unorm` nor `Bgra8Unorm`.
    UnsupportedSurfaceFormat,
    /// The window's surface gave no texture to draw into (lost, outdated, occluded, …).
    NoSurfaceTexture(&'static str),
    /// Reading the frame back from the GPU failed.
    ReadBack(wgpu::BufferAsyncError),
    /// Width or height is zero.
    EmptySize,
}

impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAdapter(error) => write!(f, "no GPU adapter: {error}"),
            Self::NoDevice(error) => write!(f, "no suitable GPU device: {error}"),
            Self::Vello(error) => write!(f, "vello: {error}"),
            Self::Surface(error) => write!(f, "no window surface: {error}"),
            Self::UnsupportedSurfaceFormat => {
                write!(f, "the window surface supports no RGBA or BGRA format")
            }
            Self::NoSurfaceTexture(why) => write!(f, "no surface texture: {why}"),
            Self::ReadBack(error) => write!(f, "reading the frame back failed: {error}"),
            Self::EmptySize => write!(f, "the canvas has no pixels"),
        }
    }
}

impl std::error::Error for GpuError {}

impl From<vello::Error> for GpuError {
    fn from(error: vello::Error) -> Self {
        Self::Vello(error)
    }
}

/// A GPU (or a software renderer standing in for one), opened for drawing.
///
/// Which one is chosen follows wgpu's environment variables: `WGPU_BACKEND`
/// (`vulkan`, `metal`, `dx12`, `gl`), `WGPU_ADAPTER_NAME` and
/// `WGPU_POWER_PREF`; by default the most powerful one.
pub struct Gpu {
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl Gpu {
    /// Opens a GPU to draw off-screen.
    pub fn new() -> Result<Self, GpuError> {
        let instance = new_instance();
        pollster::block_on(Self::open(&instance, None))
    }

    async fn open(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
    ) -> Result<Self, GpuError> {
        let adapter = wgpu::util::initialize_adapter_from_env_or_default(instance, surface)
            .await
            .map_err(GpuError::NoAdapter)?;
        let optional = wgpu::Features::CLEAR_TEXTURE | wgpu::Features::PIPELINE_CACHE;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("game-render-gpu"),
                required_features: adapter.features() & optional,
                required_limits: wgpu::Limits::default(),
                ..Default::default()
            })
            .await
            .map_err(GpuError::NoDevice)?;
        Ok(Self {
            adapter,
            device,
            queue,
        })
    }

    /// The adapter's name, driver and backend, as wgpu reports them.
    pub fn adapter_info(&self) -> wgpu::AdapterInfo {
        self.adapter.get_info()
    }

    /// Whether this is a renderer on the CPU (such as Mesa's llvmpipe), whose
    /// timings say nothing about a GPU.
    pub fn is_software(&self) -> bool {
        self.adapter_info().device_type == wgpu::DeviceType::Cpu
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// Blocks until the GPU has done all the work submitted so far.
    pub fn wait(&self) {
        // Polling only fails if the device is lost; the next submission reports that.
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }
}

fn new_instance() -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::from_env().unwrap_or_default(),
        flags: wgpu::InstanceFlags::from_build_config().with_env(),
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    })
}

/// The texture vello draws into: its compute shaders write to a storage texture.
struct Target {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    width: u32,
    height: u32,
}

impl Target {
    fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("game-render-gpu target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Self {
            texture,
            view,
            width,
            height,
        }
    }
}

/// A window's surface, which the target is copied onto to be shown.
struct WindowSurface {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    blitter: TextureBlitter,
}

/// Draws the game on the GPU with [vello](https://github.com/linebender/vello):
/// off-screen, or into a window.
///
/// ```no_run
/// # use game_render_gpu::GpuRenderer;
/// # use game_render::Canvas;
/// let mut renderer = GpuRenderer::offscreen(800, 450)?;
/// let canvas = renderer.begin_frame();
/// canvas.fill_rect(0.0, 0.0, 800.0, 450.0);
/// renderer.render()?;
/// let rgba = renderer.read_pixels()?;
/// # Ok::<(), game_render_gpu::GpuError>(())
/// ```
pub struct GpuRenderer {
    gpu: Gpu,
    renderer: Renderer,
    canvas: GpuCanvas,
    target: Target,
    surface: Option<WindowSurface>,
}

impl GpuRenderer {
    /// A renderer that draws into a texture of `width` × `height` pixels, to be read back.
    pub fn offscreen(width: u32, height: u32) -> Result<Self, GpuError> {
        Self::with_gpu(Gpu::new()?, width, height)
    }

    /// A renderer on a GPU opened already, drawing off-screen.
    pub fn with_gpu(gpu: Gpu, width: u32, height: u32) -> Result<Self, GpuError> {
        if width == 0 || height == 0 {
            return Err(GpuError::EmptySize);
        }
        let renderer = Renderer::new(
            &gpu.device,
            RendererOptions {
                use_cpu: false,
                antialiasing_support: AaSupport::area_only(),
                num_init_threads: None,
                pipeline_cache: None,
            },
        )?;
        let target = Target::new(&gpu.device, width, height);
        Ok(Self {
            gpu,
            renderer,
            canvas: GpuCanvas::new(width, height),
            target,
            surface: None,
        })
    }

    /// A renderer that shows its frames in a window (a winit window in an `Arc`,
    /// say) of `width` × `height` pixels, with vertical sync.
    pub fn for_window(
        window: impl Into<wgpu::SurfaceTarget<'static>>,
        width: u32,
        height: u32,
    ) -> Result<Self, GpuError> {
        let instance = new_instance();
        let surface = instance.create_surface(window).map_err(GpuError::Surface)?;
        let gpu = pollster::block_on(Gpu::open(&instance, Some(&surface)))?;
        let format = surface
            .get_capabilities(&gpu.adapter)
            .formats
            .into_iter()
            .find(|format| {
                matches!(
                    format,
                    wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Bgra8Unorm
                )
            })
            .ok_or(GpuError::UnsupportedSurfaceFormat)?;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoVsync,
            color_space: wgpu::SurfaceColorSpace::Auto,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
        };
        let blitter = TextureBlitter::new(&gpu.device, format);
        let mut renderer = Self::with_gpu(gpu, width, height)?;
        renderer.surface = Some(WindowSurface {
            surface,
            config,
            blitter,
        });
        renderer.configure_surface();
        Ok(renderer)
    }

    fn configure_surface(&self) {
        if let Some(window) = &self.surface {
            window.surface.configure(&self.gpu.device, &window.config);
        }
    }

    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    pub fn width(&self) -> u32 {
        self.target.width
    }

    pub fn height(&self) -> u32 {
        self.target.height
    }

    /// Changes the size of the frames (after the window was resized, say);
    /// returns `false` (and changes nothing) if either side is zero.
    pub fn resize(&mut self, width: u32, height: u32) -> bool {
        if width == 0 || height == 0 {
            return false;
        }
        if (width, height) != (self.target.width, self.target.height) {
            self.target = Target::new(&self.gpu.device, width, height);
            if let Some(window) = &mut self.surface {
                window.config.width = width;
                window.config.height = height;
            }
            self.configure_surface();
        }
        true
    }

    /// Starts a new frame, empty and transparent, and returns the canvas to draw it on.
    pub fn begin_frame(&mut self) -> &mut GpuCanvas {
        self.canvas
            .begin_frame(self.target.width, self.target.height);
        &mut self.canvas
    }

    /// The canvas of the current frame.
    pub fn canvas(&mut self) -> &mut GpuCanvas {
        &mut self.canvas
    }

    /// Submits the frame drawn on the canvas to the GPU, to draw it into the
    /// texture; returns before the GPU has finished (see [`Gpu::wait`]).
    pub fn render(&mut self) -> Result<(), GpuError> {
        let params = RenderParams {
            base_color: Color::TRANSPARENT,
            width: self.target.width,
            height: self.target.height,
            antialiasing_method: AaConfig::Area,
        };
        let scene = self.canvas.finish();
        self.renderer.render_to_texture(
            &self.gpu.device,
            &self.gpu.queue,
            scene,
            &self.target.view,
            &params,
        )?;
        Ok(())
    }

    /// Draws the frame and shows it in the window; off-screen, only draws it.
    pub fn present(&mut self) -> Result<(), GpuError> {
        self.render()?;
        let Some(window) = &self.surface else {
            return Ok(());
        };
        let frame = match window.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                // Configured again, the next frame will have a texture.
                window.surface.configure(&self.gpu.device, &window.config);
                return Err(GpuError::NoSurfaceTexture("outdated or lost"));
            }
            _ => return Err(GpuError::NoSurfaceTexture("timeout, occluded or invalid")),
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("game-render-gpu present"),
            });
        window
            .blitter
            .copy(&self.gpu.device, &mut encoder, &self.target.view, &view);
        self.gpu.queue.submit([encoder.finish()]);
        self.gpu.queue.present(frame);
        Ok(())
    }

    /// The frame drawn last (by [`render`](Self::render)), as straight
    /// (not premultiplied) RGBA, row by row; waits for the GPU.
    pub fn read_pixels(&self) -> Result<Vec<u8>, GpuError> {
        let Target {
            texture,
            width,
            height,
            ..
        } = &self.target;
        let row_bytes = width * 4;
        let padded_row_bytes = row_bytes.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("game-render-gpu read-back"),
            size: u64::from(padded_row_bytes) * u64::from(*height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("game-render-gpu read-back"),
            });
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row_bytes),
                    rows_per_image: None,
                },
            },
            texture.size(),
        );
        self.gpu.queue.submit([encoder.finish()]);
        let (sender, receiver) = mpsc::channel();
        buffer.map_async(wgpu::MapMode::Read, .., move |result| {
            // The receiver waits below, so the message always arrives.
            let _ = sender.send(result);
        });
        self.gpu.wait();
        receiver
            .recv()
            .unwrap_or(Err(wgpu::BufferAsyncError))
            .map_err(GpuError::ReadBack)?;
        let mapped = buffer
            .get_mapped_range(..)
            .map_err(|_| GpuError::ReadBack(wgpu::BufferAsyncError))?;
        let pixels = mapped
            .chunks_exact(padded_row_bytes as usize)
            .flat_map(|row| &row[..row_bytes as usize])
            .copied()
            .collect();
        drop(mapped);
        buffer.unmap();
        Ok(pixels)
    }
}
