//! The GPU drawing backend of Anubis MUST Paint the Wall: `game-render`'s
//! [`Canvas`](game_render::Canvas) on [vello](https://github.com/linebender/vello),
//! a 2D renderer in compute shaders, on [wgpu](https://wgpu.rs) (Vulkan, Metal,
//! Direct3D 12; see `docs/gpu-rendering.md`).
//!
//! [`GpuCanvas`] records a frame on the CPU; [`GpuRenderer`] draws it on the GPU,
//! into a texture that can be read back, or into a window. Text uses the same
//! embedded Noto Sans as the tiny-skia backend (`game-render-skia`), which stays
//! the fallback where there is no suitable GPU. `tests/screenshots.rs` compares
//! whole frames with that backend's reference images.

mod canvas;
mod paint;
mod path;
mod renderer;
mod text;

pub use canvas::GpuCanvas;
pub use renderer::{Gpu, GpuError, GpuRenderer};
pub use vello;
pub use vello::wgpu;
