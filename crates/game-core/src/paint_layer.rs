//! The paint on the wall: an RGBA image in wall-local coordinates.
//!
//! It replaces the JavaScript version's off-screen canvas. Strokes are blended
//! like the canvas' "source-over" with straight (non-premultiplied) alpha,
//! rounded to 8 bits per channel.
//!
//! Rectangles may have fractional edges. Instead of anti-aliasing, a pixel
//! belongs to a rectangle if its centre lies inside, the left and top edges
//! included and the right and bottom edges excluded. Rectangles that share an
//! edge thus never both cover a pixel.

use core::ops::Range;

use crate::colour::{Rgb, js_round};
use crate::layout::{Rect, WALL, is_in_window};
use crate::paint::Paint;
use crate::world::{LADDER_FOOT_BELOW_WALL, LADDER_HEIGHT, LADDER_WIDTH};

/// Size of the paint layer, in pixels: one per wall-local unit.
pub const PAINT_LAYER_WIDTH: usize = WALL.width as usize;
pub const PAINT_LAYER_HEIGHT: usize = WALL.height as usize;

/// Coverage is estimated by sampling every n-th pixel in both directions.
pub const COVERAGE_SAMPLE_STEP: usize = 4;

const TRANSPARENT: [u8; 4] = [0; 4];

/// The paint on the wall.
#[derive(Clone, Debug)]
pub struct PaintLayer {
    /// RGBA, row by row from the top left, like `ImageData`.
    pixels: Vec<u8>,
    /// Whether the pixels changed since the last [`PaintLayer::take_dirty`].
    dirty: bool,
}

impl Default for PaintLayer {
    fn default() -> Self {
        Self::new()
    }
}

/// One coat of paint, as `applyPaint` in the JavaScript version puts it on.
#[derive(Clone, Copy, Debug)]
pub struct Coat {
    /// The painted area, in wall-local coordinates.
    pub area: Rect,
    pub paint: Paint,
    /// Opacity of this coat, 0 to 1.
    pub alpha: f64,
    /// Left edge of the ladder, in view coordinates; paint cannot get behind it.
    pub ladder_x: f64,
    /// The strip at either side of the ladder that the brush still reaches.
    pub ladder_gap: f64,
}

impl PaintLayer {
    /// A clean wall.
    pub fn new() -> Self {
        Self {
            pixels: vec![0; PAINT_LAYER_WIDTH * PAINT_LAYER_HEIGHT * 4],
            dirty: true,
        }
    }

    /// Removes all paint.
    pub fn clear(&mut self) {
        self.pixels.fill(0);
        self.dirty = true;
    }

    /// The RGBA bytes, row by row (straight alpha, as `putImageData` expects).
    pub fn rgba(&self) -> &[u8] {
        &self.pixels
    }

    /// The RGBA value of one pixel.
    pub fn pixel(&self, x: usize, y: usize) -> [u8; 4] {
        let i = pixel_offset(x, y);
        [
            self.pixels[i],
            self.pixels[i + 1],
            self.pixels[i + 2],
            self.pixels[i + 3],
        ]
    }

    fn set_pixel(&mut self, x: usize, y: usize, value: [u8; 4]) {
        let i = pixel_offset(x, y);
        self.pixels[i..i + 4].copy_from_slice(&value);
    }

    /// Whether the image changed since the last call, so the browser only uploads it then.
    pub fn take_dirty(&mut self) -> bool {
        core::mem::take(&mut self.dirty)
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Applies one coat, except behind the ladder and on the windows.
    /// Returns whether any pixel changed: new paint, or another colour on old paint.
    pub fn apply(&mut self, coat: &Coat) -> bool {
        let clip = LadderClip::new(coat.ladder_x, coat.ladder_gap);
        let mut changed = false;
        for band in coat.paint.bands() {
            let top = coat.area.y.max(band.top);
            let bottom = coat.area.bottom().min(band.bottom);
            if bottom <= top {
                continue;
            }
            let columns = pixel_span(coat.area.x, coat.area.right(), PAINT_LAYER_WIDTH);
            for y in pixel_span(top, bottom, PAINT_LAYER_HEIGHT) {
                for x in columns.clone() {
                    changed |= self.paint_pixel(x, y, band.colour, coat.alpha, &clip);
                }
            }
        }
        if changed {
            self.dirty = true;
        }
        changed
    }

    /// Paints one pixel, unless clipped; windows are erased. Returns whether it changed.
    fn paint_pixel(
        &mut self,
        x: usize,
        y: usize,
        colour: Rgb,
        alpha: f64,
        clip: &LadderClip,
    ) -> bool {
        let centre_x = x as f64 + 0.5;
        let centre_y = y as f64 + 0.5;
        if !clip.allows(centre_x, centre_y) {
            return false;
        }
        let before = self.pixel(x, y);
        let after = if is_in_window(x as f64, y as f64) {
            TRANSPARENT
        } else {
            source_over(before, colour, alpha)
        };
        self.set_pixel(x, y, after);
        after != before
    }

    /// How much of the wall is painted, in percent, sampled like `updateCoverage`:
    /// every 4th pixel outside the windows, with `tolerance` of the wall allowed to stay unpainted.
    pub fn painted_percent(&self, tolerance: f64) -> u32 {
        let required = (1.0 - tolerance).max(0.01);
        let mut coverage = 0.0;
        let mut samples = 0;
        for_each_paintable_sample(|x, y| {
            coverage += f64::from(self.pixel(x, y)[3]) / 255.0;
            samples += 1;
        });
        js_round(coverage / (f64::from(samples) * required) * 100.0) as u32
    }
}

fn pixel_offset(x: usize, y: usize) -> usize {
    (y * PAINT_LAYER_WIDTH + x) * 4
}

/// The pixels whose centres lie in `[start, end)`, within `0..limit`.
fn pixel_span(start: f64, end: f64, limit: usize) -> Range<usize> {
    let limit = limit as f64;
    let first = (start - 0.5).ceil().clamp(0.0, limit);
    let after_last = (end - 0.5).ceil().clamp(0.0, limit);
    first as usize..after_last.max(first) as usize
}

/// Calls `visit(x, y)` for every sampled wall pixel that is not part of a window.
pub fn for_each_paintable_sample(mut visit: impl FnMut(usize, usize)) {
    for y in (0..PAINT_LAYER_HEIGHT).step_by(COVERAGE_SAMPLE_STEP) {
        for x in (0..PAINT_LAYER_WIDTH).step_by(COVERAGE_SAMPLE_STEP) {
            if !is_in_window(x as f64, y as f64) {
                visit(x, y);
            }
        }
    }
}

/// The number of pixels the coverage samples.
pub fn paintable_sample_count() -> u32 {
    let mut count = 0;
    for_each_paintable_sample(|_, _| count += 1);
    count
}

/// Where paint can go with the ladder in front of the wall: left of, right of
/// and above the ladder (the clip rectangles of `applyPaint`).
struct LadderClip {
    areas: [Option<Rect>; 3],
}

impl LadderClip {
    fn new(ladder_x: f64, gap: f64) -> Self {
        let left = ladder_x - WALL.x + gap;
        let right = ladder_x + LADDER_WIDTH - WALL.x - gap;
        let top = (WALL.height + LADDER_FOOT_BELOW_WALL - LADDER_HEIGHT).max(0.0);
        Self {
            areas: [
                Some(Rect::new(0.0, 0.0, left.max(0.0), WALL.height)),
                Some(Rect::new(
                    right.min(WALL.width),
                    0.0,
                    (WALL.width - right).max(0.0),
                    WALL.height,
                )),
                (top > 0.0).then(|| Rect::new(left, 0.0, right - left, top)),
            ],
        }
    }

    /// Whether a point is in one of the areas (left and top edges included).
    fn allows(&self, x: f64, y: f64) -> bool {
        self.areas
            .iter()
            .flatten()
            .any(|area| x >= area.x && x < area.right() && y >= area.y && y < area.bottom())
    }
}

/// Blends `colour` at opacity `alpha` over `destination`, with straight alpha, rounded to 8 bits.
fn source_over(destination: [u8; 4], colour: Rgb, alpha: f64) -> [u8; 4] {
    let destination_alpha = f64::from(destination[3]) / 255.0;
    let kept = destination_alpha * (1.0 - alpha);
    let out_alpha = alpha + kept;
    if out_alpha <= 0.0 {
        return TRANSPARENT;
    }
    let channel = |source: u8, below: u8| {
        let value = (f64::from(source) * alpha + f64::from(below) * kept) / out_alpha;
        js_round(value).clamp(0.0, 255.0) as u8
    };
    [
        channel(colour.r, destination[0]),
        channel(colour.g, destination[1]),
        channel(colour.b, destination[2]),
        js_round(out_alpha * 255.0).clamp(0.0, 255.0) as u8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::WINDOWS;
    use crate::paint::{PaintSelection, TRANS_FLAG_STRIPES};

    const RED: Rgb = Rgb::hex("#dc2626");
    const GREEN: Rgb = Rgb::hex("#16a34a");
    /// Far to the right, out of the way.
    const LADDER_AT_RIGHT_EDGE: f64 = WALL.x + WALL.width - LADDER_WIDTH;
    const WHOLE_WALL: Rect = Rect::new(0.0, 0.0, WALL.width, WALL.height);

    fn coat(area: Rect, paint: Paint, alpha: f64) -> Coat {
        Coat {
            area,
            paint,
            alpha,
            ladder_x: LADDER_AT_RIGHT_EDGE,
            ladder_gap: 6.0,
        }
    }

    fn rgb_of(pixel: [u8; 4]) -> Rgb {
        Rgb::new(pixel[0], pixel[1], pixel[2])
    }

    #[test]
    fn starts_clean_and_dirty() {
        let mut layer = PaintLayer::new();
        assert!(layer.rgba().iter().all(|&byte| byte == 0));
        assert_eq!(layer.rgba().len(), 680 * 350 * 4);
        assert!(layer.take_dirty(), "the first image has to be uploaded");
        assert!(!layer.take_dirty());
        assert_eq!(layer.painted_percent(0.04), 0);
    }

    #[test]
    fn counts_only_samples_outside_the_windows() {
        // 170 x 88 samples on the wall, minus 23 x 23 per window.
        assert_eq!(paintable_sample_count(), 170 * 88 - 2 * 23 * 23);
    }

    #[test]
    fn blends_like_the_canvas() {
        let mut layer = PaintLayer::new();
        let area = Rect::new(10.0, 10.0, 1.0, 1.0);
        assert!(layer.apply(&coat(area, Paint::Solid(RED), 0.5)));
        assert_eq!(layer.pixel(10, 10), [0xdc, 0x26, 0x26, 128]);
        assert!(layer.apply(&coat(area, Paint::Solid(GREEN), 0.5)));
        // Alpha 0.5 over alpha 128/255: green weighs 0.5, red 0.249.
        assert_eq!(layer.pixel(10, 10), [0x58, 0x79, 0x3e, 192]);
    }

    #[test]
    fn covers_pixels_whose_centres_are_inside() {
        let mut layer = PaintLayer::new();
        layer.apply(&coat(
            Rect::new(9.6, 20.4, 2.0, 1.2),
            Paint::Solid(RED),
            1.0,
        ));
        let painted = |x, y| layer.pixel(x, y)[3] > 0;
        assert!(!painted(9, 20), "centre 9.5 is left of 9.6");
        assert!(painted(10, 20) && painted(11, 20));
        assert!(!painted(12, 20), "centre 12.5 is right of 11.6");
        assert!(painted(10, 21), "centre 21.5 is above 21.6");
        assert!(!painted(10, 19) && !painted(10, 22));
    }

    #[test]
    fn paints_each_stripe_in_its_own_colour() {
        let mut layer = PaintLayer::new();
        let flag = PaintSelection::default().current();
        layer.apply(&coat(Rect::new(0.0, 0.0, 20.0, WALL.height), flag, 1.0));
        for (stripe, colour) in TRANS_FLAG_STRIPES.iter().enumerate() {
            for y in [stripe * 70, stripe * 70 + 69] {
                assert_eq!(rgb_of(layer.pixel(5, y)), *colour, "row {y}");
            }
        }
    }

    #[test]
    fn leaves_the_windows_clean() {
        let mut layer = PaintLayer::new();
        layer.apply(&coat(WHOLE_WALL, Paint::Solid(RED), 1.0));
        for window in WINDOWS {
            let (x, y) = (window.x as usize, window.y as usize);
            assert_eq!(layer.pixel(x, y), TRANSPARENT);
            assert_eq!(layer.pixel(x + 91, y + 91), TRANSPARENT);
            assert_eq!(layer.pixel(x + 92, y + 92)[3], 255, "just outside");
        }
    }

    #[test]
    fn does_not_paint_behind_the_ladder() {
        let mut layer = PaintLayer::new();
        let ladder_x = 400.0; // wall-local 340 to 376; behind it 346 to 370
        let coat = Coat {
            ladder_x,
            ..coat(WHOLE_WALL, Paint::Solid(RED), 1.0)
        };
        layer.apply(&coat);
        let painted = |x, y| layer.pixel(x, y)[3] > 0;
        assert!(
            painted(345, 200) && painted(370, 200),
            "the gaps at the sides"
        );
        assert!(
            !painted(346, 200) && !painted(369, 200),
            "behind the ladder"
        );
        assert!(!painted(350, 46), "the ladder's top");
        assert!(painted(350, 45), "above the ladder");
        assert!(!painted(350, 349), "down to the floor");
    }

    #[test]
    fn repainting_the_same_colour_is_free_but_another_one_is_not() {
        let mut layer = PaintLayer::new();
        let area = Rect::new(100.0, 250.0, 44.0, 44.0);
        let coat_rate = 8.5 / 60.0;
        let mut strokes = 0;
        while layer.apply(&coat(area, Paint::Solid(RED), coat_rate)) {
            strokes += 1;
            assert!(strokes < 100, "the paint has to settle");
        }
        assert!(layer.pixel(120, 270)[3] >= 250, "nearly opaque");
        assert!(!layer.apply(&coat(area, Paint::Solid(RED), coat_rate)));
        assert!(layer.apply(&coat(area, Paint::Solid(GREEN), coat_rate)));
    }

    #[test]
    fn marks_itself_dirty_only_on_change() {
        let mut layer = PaintLayer::new();
        layer.take_dirty();
        let area = Rect::new(100.0, 100.0, 10.0, 10.0);
        layer.apply(&coat(area, Paint::Solid(RED), 1.0));
        assert!(layer.take_dirty());
        layer.apply(&coat(area, Paint::Solid(RED), 1.0));
        assert!(!layer.take_dirty());
        layer.clear();
        assert!(layer.take_dirty());
    }

    #[test]
    fn a_fully_painted_wall_reaches_100_percent() {
        let mut layer = PaintLayer::new();
        // Even with the ladder in the middle, the tolerance covers the strip behind it.
        let coat = Coat {
            ladder_x: 400.0,
            ..coat(WHOLE_WALL, PaintSelection::default().current(), 0.6)
        };
        let mut percent = 0;
        for _ in 0..20 {
            layer.apply(&coat);
            percent = layer.painted_percent(0.04);
        }
        assert!(percent >= 100, "{percent} %");
    }

    #[test]
    fn coverage_is_proportional_to_the_painted_area() {
        let mut layer = PaintLayer::new();
        layer.apply(&coat(
            Rect::new(0.0, 0.0, 340.0, WALL.height),
            Paint::Solid(RED),
            1.0,
        ));
        // The left half without one window is about half of the paintable samples, divided by 0.96.
        let percent = layer.painted_percent(0.04);
        assert!((50..=53).contains(&percent), "{percent} %");
    }
}
