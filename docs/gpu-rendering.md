# Drawing on the GPU

- **Issue:** #65 (desktop 1b: explore graphics acceleration)
- **Date:** 2026-12-07
- **Result:** `crates/game-render-gpu`, the game's `Canvas` on [vello](https://github.com/linebender/vello) and
  [wgpu](https://wgpu.rs). It draws every screenshot of the tiny-skia backend within a small tolerance, off-screen
  or into a window. tiny-skia stays the fallback. The desktop app of v2.0.0 draws with tiny-skia only (see
  [ADR 0002](adr/0002-native-desktop.md)); vello is there to try.

The desktop version draws through the `Canvas` trait (`crates/game-render/src/canvas.rs`), so a backend is
anything that can do paths with fills and strokes, clipping, transforms, linear and radial gradients, the
"lighter" composite mode, text and images. `game-render-skia` does that on the CPU with tiny-skia: about 4 ms a
frame at 800 × 450 and 15 to 17 ms at 1920 × 1080 here, and 50 to 60 ms at 3840 × 2160, which is too slow for
4K at 60 frames per second. This document compares the ways of drawing on the GPU instead.

## The candidates, as of December 2026

| | vello | femtovg | Skia (`skia-safe`) | lyon + own wgpu pipeline |
| --- | --- | --- | --- | --- |
| Version | 0.12.0 (2026-11-11) | 0.29.1 (2026-12-05) | 0.158.0 (2026-11-25) | 1.0.19 (2026-03-08) |
| Releases | about every 6 weeks, API still changing | monthly, API still changing | follows Chrome's Skia | stable, rarely |
| Maintained by | Linebender (also tiny-skia, kurbo, skrifa) | community | community bindings of Google's Skia | one maintainer |
| Licence | Apache-2.0 OR MIT | MIT OR Apache-2.0 | MIT (Skia: BSD-3-Clause) | MIT OR Apache-2.0 |
| How it draws | compute shaders, analytic area coverage | stencil and cover, nanovg's fringe AA | Skia's GPU backend (Ganesh/Graphite) | triangles from the CPU |
| Graphics APIs | wgpu 30: Vulkan, Metal, D3D12; OpenGL 4.3+ | OpenGL (ES) 3.0+, wgpu 31 | OpenGL, Vulkan, Metal, D3D | whatever we build on wgpu |
| Clipping | any path (clip layers) | rectangles and any path | any path | ours to build (stencil) |
| Gradients | linear, two-point radial, sweep | linear, radial, two-point, conic | all of the canvas' | ours to build |
| "lighter" | `Compose::Plus` in a layer | `CompositeOperation::Lighter` | `BlendMode::Plus` | blend state, ours |
| Text | glyph outlines (skrifa), or our paths | own layout and shaping | SkParagraph, or our paths | ours (paths) |
| Images | yes (atlas, bilinear) | yes | yes | ours |
| Build in Nix | plain Rust | plain Rust | downloads prebuilt binaries or builds Skia (gn, ninja, clang; long) | plain Rust |

All four licences are permissive and compatible with the EUPL-1.2; `cargo deny check` accepts everything vello
pulls in. wgpu itself (MIT OR Apache-2.0) is the common ground of vello, femtovg's wgpu backend and lyon.

**vello** fits the trait best: its scene model has every operation the canvas needs, its anti-aliasing works like
tiny-skia's (coverage of the pixel's area, by the same people), and it shares kurbo, peniko and skrifa with the
rest of Linebender's crates, so the text code of `game-render-skia` carries over almost unchanged. It needs compute
shaders, so no OpenGL ES 3.0 or WebGL2; for those, Linebender builds `vello_hybrid` (0.2.0, younger) on the same
scene model, and `vello_cpu` (0.4.0) as a CPU renderer that could one day replace tiny-skia.

**femtovg** is closest to the canvas' API and runs on older hardware (OpenGL ES 3.0), and it has grown path
clipping, layers and two-point gradients since the overview in #65. Its anti-aliasing is nanovg's (a fringe of
triangles along each edge), which differs more from tiny-skia's and the browser's along curves and thin strokes,
and it draws with many small draw calls instead of one scene. It is the best second candidate, for GPUs without
compute shaders.

**Skia** would be pixel-identical to Chrome, but `skia-safe` either downloads prebuilt Skia binaries in its build
script (which the Nix sandbox forbids) or builds Skia from source with gn, ninja, Python and clang, for a long time,
and adds a C++ library of several megabytes. Worth it as a reference, not as the backend.

**lyon** only tessellates: gradients, clipping (stencil), blending and anti-aliasing (MSAA) would all be ours to
write and to keep working on four graphics APIs. Too much for a game this size.

## What was implemented

`crates/game-render-gpu` (a workspace member; it builds and is linted and tested with the others):

- `GpuCanvas` implements `Canvas` by recording a vello `Scene` on the CPU: paths are built in pixels as in the
  tiny-skia backend (the same arc approximation, in kurbo's types), strokes are drawn in the current coordinates so
  that line widths scale, gradients get the current transform as their brush transform, `clip` pushes a clip layer
  that `restore` pops again, `globalAlpha` multiplies the brush, and "lighter" draws through a layer blended with
  `Compose::Plus`. Text uses the same embedded Noto Sans, laid out in the same way, as glyph outlines; images are
  converted once per revision.
- `GpuRenderer` draws the scene on the GPU: `GpuRenderer::offscreen(width, height)` into a texture that
  `read_pixels()` reads back (straight RGBA), or `GpuRenderer::for_window(window, width, height)` into a window's
  surface (anything wgpu takes as a `SurfaceTarget`, such as an `Arc<winit::window::Window>`). Every frame is
  `begin_frame()` (returns the canvas), drawing, then `present()` (or `render()` off-screen); `resize()` follows the
  window. `Gpu::is_software()` tells a real GPU from a CPU stand-in such as llvmpipe.
- `tests/screenshots.rs` draws the nine states of the tiny-skia backend's screenshot tests and compares them with
  its reference images, with a tolerance of 12 (instead of 8) per channel and 1 % (instead of 0.2 %) of the
  pixels beyond that. They need a GPU or a software renderer, so they are `#[ignore]`d by default.
- `examples/gpu_frame_time.rs` measures both backends at 800 × 450, 1280 × 720, 1920 × 1080 and 3840 × 2160.

The adapter follows wgpu's environment variables: `WGPU_BACKEND` (`vulkan`, `metal`, `dx12`, `gl`),
`WGPU_ADAPTER_NAME`, `WGPU_POWER_PREF`.

## Correctness

This machine has no GPU and no display, so everything ran on Mesa 26.3.1's llvmpipe (LLVM 21), from nixpkgs: through
Vulkan (lavapipe) and through OpenGL 4.6 (surfaceless EGL). Both pass all nine screenshot tests. Beyond the tolerance
of 12 per channel, 0.35 % to 0.74 % of the pixels differ from tiny-skia's references; the differences are one-pixel
seams along the edges of shapes and text (vello and tiny-skia cover edge pixels a little differently), and faint
rings in the torches' glow, where the two quantise the radial gradient differently. Nothing is missing or misplaced.
The frames are saved as `target/tmp/gpu-<name>.png`.

Run them on lavapipe like this (on a machine with a GPU, leave out `VK_DRIVER_FILES`):

```sh
mesa=$(nix build --no-link --print-out-paths --inputs-from . nixpkgs#mesa)
loader=$(nix build --no-link --print-out-paths --inputs-from . nixpkgs#vulkan-loader)
export VK_DRIVER_FILES=$mesa/share/vulkan/icd.d/lvp_icd.x86_64.json LD_LIBRARY_PATH=$loader/lib
nix develop --command cargo test --package game-render-gpu --test screenshots -- --ignored
```

wgpu loads `libvulkan.so.1` at run time, which on NixOS is not on the library path: there, keep `LD_LIBRARY_PATH`
as above (the loader from nixpkgs finds the system's drivers in `/run/opengl-driver`).

## Measurements

`cargo run --profile fast --package game-render-gpu --example gpu_frame_time`, 300 frames per run after 30 to warm
up, a game in which Anubis paints. "Frame" is from the first drawing call until the frame is finished (for vello:
recording the scene, handing it to the GPU, and waiting for the GPU); "CPU" is the processor time of the whole
process per frame, in all threads.

**Caveat: vello ran on llvmpipe, which emulates the GPU on the CPU, with all 128 threads of this machine.** Its
frame times and its CPU time say nothing about a real GPU. tiny-skia's numbers are real (one thread). Only the
CPU side of vello, recording and submitting the scene, is representative.

| Time of day | Size | tiny-skia frame | tiny-skia CPU | vello frame (llvmpipe) | vello recording | vello submitted |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| morning | 800 × 450 | 4.2 ms | 4.5 ms | 6.6 ms | 0.16 ms | 0.45 ms |
| morning | 1280 × 720 | 8.2 ms | 8.4 ms | 10.9 ms | 0.17 ms | 0.53 ms |
| morning | 1920 × 1080 | 15.2 ms | 15.2 ms | 17.2 ms | 0.27 ms | 0.77 ms |
| morning | 3840 × 2160 | 50.2 ms | 49.0 ms | 43.6 ms | 0.19 ms | 0.70 ms |
| night | 800 × 450 | 4.5 ms | 4.9 ms | 6.4 ms | 0.19 ms | 0.52 ms |
| night | 1280 × 720 | 9.5 ms | 9.6 ms | 10.4 ms | 0.17 ms | 0.50 ms |
| night | 1920 × 1080 | 17.4 ms | 17.6 ms | 17.7 ms | 0.20 ms | 0.62 ms |
| night | 3840 × 2160 | 60.9 ms | 59.7 ms | 41.0 ms | 0.22 ms | 0.57 ms |

(vello on llvmpipe used 70 to 980 ms of processor time per frame, spread over 128 threads.)

What can be read from this already:

- On the CPU, a vello frame costs well under a millisecond, whatever the size: the scene is the same at 4K as at
  800 × 450, and the pixels are the GPU's work. tiny-skia's cost grows with the pixels, to 3 to 4 frames' worth
  at 4K.
- Setting vello up (adapter, device, compiling its shaders) took 120 ms on llvmpipe; on a GPU it depends on the
  driver's shader cache.
- A stripped release build (opt-level "z", LTO) of the benchmark is 4.9 MB, against 1.1 MB for tiny-skia's: vello
  and wgpu (with naga, for all graphics APIs) add about 3.7 MB.

### On real hardware

To measure where it matters, on a laptop and a desktop with real GPUs:

```sh
cargo run --profile fast --package game-render-gpu --example gpu_frame_time
cargo run --profile fast --package game-render-gpu --example gpu_frame_time -- --frames 1000 --gpu-only
WGPU_BACKEND=gl cargo run --profile fast --package game-render-gpu --example gpu_frame_time  # OpenGL instead
```

It prints the adapter first and warns if it is a software renderer. Power use (issue #65 asks for it) is best read
with the operating system's tools while the benchmark runs (`powertop`, `powermetrics` on macOS).

## What's missing

- **The window path is untested** here, for want of a display: `for_window` and `present` follow vello's own
  `util::RenderContext` (draw into a storage texture, copy it onto the surface with wgpu's `TextureBlitter`), but
  the desktop app should try them first on all three systems.
- **"lighter" inside a clip** adds to the clip's content only, not to what is below it, because vello's clip layers
  are still isolated ([linebender/vello#1198](https://github.com/linebender/vello/issues/1198)). The game draws its
  lights outside of clips, so its frames are unaffected; the doc comment of `GpuCanvas::draw` says so.
- The canvas keeps no pixels between frames: each frame starts transparent (the game paints its background first).
- vello needs compute shaders: Vulkan, Metal, D3D12, or OpenGL 4.3 and newer. Older GPUs (OpenGL ES 3.0 only) need
  tiny-skia, or later `vello_hybrid` or femtovg.
- The release profile optimises everything for size (opt-level "z"); when the desktop app ships with vello, give
  vello, vello_encoding, wgpu-core and naga `opt-level = 3`, as tiny-skia has.
- `deny.toml` checks the dependencies for Windows and macOS too, since the desktop app; wgpu's dependencies there
  (`windows`, `objc2-metal`, …) are under MIT or Apache-2.0.
- vello 0.12 pulls in skrifa 0.49, the backends use 0.50: two versions in the build until vello catches up.
- femtovg is not implemented or measured; with the `Canvas` trait in place, it would take a day.

## Recommendation

Make vello the default where a real GPU is found, and tiny-skia the fallback:

- **Choose at start-up.** Try `GpuRenderer::for_window`. If it fails (no adapter, no device with compute shaders,
  no surface), or if `gpu().is_software()` says the adapter is a CPU stand-in such as llvmpipe or WARP, use
  tiny-skia: a software GPU spends many times the processor time for the same frame.
- **Let players choose** in the settings, and with an environment variable for bug reports
  (`ANUBIS_RENDERER=cpu|gpu`, say), and fall back to tiny-skia if a frame fails to draw.
- **Measure first.** Before switching the default, run `gpu_frame_time` on at least an integrated laptop GPU (Intel
  or AMD), a desktop GPU and an Apple Silicon Mac; if vello isn't clearly faster than tiny-skia at 1920 × 1080 there,
  keep tiny-skia as the default and offer vello for large and high-density windows.
- **Keep the screenshot tests** for both backends; CI can run the GPU ones on lavapipe once the dev shell has Mesa.
