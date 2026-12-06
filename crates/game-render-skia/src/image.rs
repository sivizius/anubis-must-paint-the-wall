//! Drawing images that are only scaled and moved, such as the paint layer:
//! sampled bilinearly (like the browser's image smoothing) in fixed point.
//!
//! tiny-skia draws images through its high-precision pipeline, which took
//! about 35 ms for the paint layer at 1920 × 1080; this skips what is not
//! painted and takes a few milliseconds at most.

use std::ops::RangeInclusive;

use game_render::RgbaImage;
use tiny_skia::{ColorU8, Mask, Pixmap, Transform};

use crate::blend::{BYTES_PER_PIXEL, Blend, blend_into};

/// Fixed-point weights: 1.0 is this much.
const ONE: u32 = 256;

/// An image ready to draw: premultiplied, as tiny-skia stores pixels, and
/// with the columns of each row that are not fully transparent.
pub struct SourceImage {
    pub pixmap: Pixmap,
    /// For each row, the first to the last column with any opacity (`None` if there is none).
    painted_columns: Vec<Option<RangeInclusive<usize>>>,
}

impl SourceImage {
    /// Converts straight RGBA; `None` for an empty image.
    pub fn new(image: &RgbaImage) -> Option<Self> {
        let mut pixmap = Pixmap::new(image.width(), image.height())?;
        for (target, source) in pixmap
            .pixels_mut()
            .iter_mut()
            .zip(image.pixels().as_chunks::<BYTES_PER_PIXEL>().0)
        {
            let [red, green, blue, alpha] = *source;
            *target = ColorU8::from_rgba(red, green, blue, alpha).premultiply();
        }
        let painted_columns = pixmap
            .data()
            .chunks_exact(image.width() as usize * BYTES_PER_PIXEL)
            .map(painted_columns)
            .collect();
        Some(Self {
            pixmap,
            painted_columns,
        })
    }

    /// The columns with any opacity in either of two rows.
    fn painted_columns(&self, upper: usize, lower: usize) -> Option<RangeInclusive<usize>> {
        match (&self.painted_columns[upper], &self.painted_columns[lower]) {
            (Some(a), Some(b)) => Some(*a.start().min(b.start())..=*a.end().max(b.end())),
            (Some(a), None) | (None, Some(a)) => Some(a.clone()),
            (None, None) => None,
        }
    }
}

/// The first to the last pixel of a row that is not fully transparent.
fn painted_columns(row: &[u8]) -> Option<RangeInclusive<usize>> {
    let width = row.len() / BYTES_PER_PIXEL;
    let is_painted = |column: &usize| row[column * BYTES_PER_PIXEL + 3] != 0;
    let first = (0..width).find(is_painted)?;
    let last = (first..width).rev().find(is_painted).unwrap_or(first);
    Some(first..=last)
}

/// Where an image goes: scaled by `scale_*`, its top left corner at `left`, `top`, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub left: f32,
    pub top: f32,
    pub scale_x: f32,
    pub scale_y: f32,
}

impl Placement {
    /// The placement for an image at the origin under `transform`, if it neither rotates nor skews it.
    pub fn of(transform: &Transform) -> Option<Self> {
        let only_scales = transform.kx == 0.0 && transform.ky == 0.0;
        let positive = transform.sx > 0.0 && transform.sy > 0.0;
        (only_scales && positive).then_some(Self {
            left: transform.tx,
            top: transform.ty,
            scale_x: transform.sx,
            scale_y: transform.sy,
        })
    }
}

/// The two source pixels a target pixel's centre falls between along one axis, and its weight towards the second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Tap {
    first: usize,
    second: usize,
    weight: u32,
}

/// The target pixels whose centres the image covers along one axis, with their taps in the source.
fn taps(start: f32, scale: f32, source_size: u32, target_size: u32) -> (usize, Vec<Tap>) {
    let end = start + source_size as f32 * scale;
    let first = (start - 0.5).ceil().max(0.0) as usize;
    let last = ((end - 0.5).floor() as i64).min(i64::from(target_size) - 1);
    let last_source = source_size as usize - 1;
    let taps = (first as i64..=last)
        .map(|target| {
            let position =
                ((target as f32 + 0.5 - start) / scale - 0.5).clamp(0.0, last_source as f32);
            let first = position.floor() as usize;
            Tap {
                first,
                second: (first + 1).min(last_source),
                weight: ((position - first as f32) * ONE as f32).round() as u32,
            }
        })
        .collect();
    (first, taps)
}

/// Draws the premultiplied `source` at `placement`, `opacity` from 0 to 1, within `clip`.
pub fn draw_scaled(
    target: &mut Pixmap,
    image: &SourceImage,
    placement: Placement,
    opacity: f32,
    blend: Blend,
    clip: Option<&Mask>,
) {
    let source = &image.pixmap;
    let target_width = target.width();
    let (first_column, columns) = taps(
        placement.left,
        placement.scale_x,
        source.width(),
        target_width,
    );
    let (first_row, rows) = taps(
        placement.top,
        placement.scale_y,
        source.height(),
        target.height(),
    );
    let opacity = (opacity.clamp(0.0, 1.0) * ONE as f32).round() as u32;
    let source_row_length = source.width() as usize * BYTES_PER_PIXEL;
    let source_data = source.data();
    let target_row_length = target_width as usize * BYTES_PER_PIXEL;
    let target_data = target.data_mut();
    for (row_index, row) in rows.iter().enumerate() {
        let y = first_row + row_index;
        let Some(painted) = image.painted_columns(row.first, row.second) else {
            continue;
        };
        // Only the target columns that sample painted pixels.
        let from = columns.partition_point(|column| column.second < *painted.start());
        let to = columns.partition_point(|column| column.first <= *painted.end());
        let upper = &source_data[row.first * source_row_length..][..source_row_length];
        let lower = &source_data[row.second * source_row_length..][..source_row_length];
        let target_row = &mut target_data[y * target_row_length..][..target_row_length];
        let clip_row =
            clip.map(|mask| &mask.data()[y * target_width as usize..][..target_width as usize]);
        for (column_index, column) in columns.iter().enumerate().take(to).skip(from) {
            let x = first_column + column_index;
            let coverage = match clip_row {
                Some(clip_row) => (opacity * u32::from(clip_row[x]) + 127) / 255,
                None => opacity,
            };
            let colour = sample(upper, lower, column, row.weight, coverage);
            if colour != [0; 4] {
                let pixel = &mut target_row[x * BYTES_PER_PIXEL..][..BYTES_PER_PIXEL];
                blend_into(pixel, colour, blend);
            }
        }
    }
}

/// The bilinear mix of four premultiplied pixels, times `coverage`.
fn sample(upper: &[u8], lower: &[u8], column: &Tap, row_weight: u32, coverage: u32) -> [u8; 4] {
    let pixel_at = |row: &[u8], index: usize| -> [u8; 4] {
        let at = index * BYTES_PER_PIXEL;
        [row[at], row[at + 1], row[at + 2], row[at + 3]]
    };
    let taps = [
        pixel_at(upper, column.first),
        pixel_at(upper, column.second),
        pixel_at(lower, column.first),
        pixel_at(lower, column.second),
    ];
    // Shortcuts for the common cases: nothing painted, or evenly painted.
    if taps.iter().all(|tap| tap[3] == 0) {
        return [0; 4];
    }
    let mixed = if taps[1..].iter().all(|tap| *tap == taps[0]) {
        taps[0]
    } else {
        mix(&taps, column.weight, row_weight)
    };
    if coverage == ONE {
        return mixed;
    }
    mixed.map(|channel| ((u32::from(channel) * coverage + ONE / 2) / ONE) as u8)
}

/// Bilinear interpolation between the upper left, upper right, lower left and lower right pixel.
fn mix(taps: &[[u8; 4]; 4], column_weight: u32, row_weight: u32) -> [u8; 4] {
    let weights = [
        (ONE - column_weight) * (ONE - row_weight),
        column_weight * (ONE - row_weight),
        (ONE - column_weight) * row_weight,
        column_weight * row_weight,
    ];
    let mut colour = [0; 4];
    for (channel, value) in colour.iter_mut().enumerate() {
        let sum: u32 = taps
            .iter()
            .zip(weights)
            .map(|(tap, weight)| u32::from(tap[channel]) * weight)
            .sum();
        *value = ((sum + ONE * ONE / 2) / (ONE * ONE)) as u8;
    }
    colour
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An image of one premultiplied colour.
    fn image(width: u32, height: u32, rgba: [u8; 4]) -> SourceImage {
        source_of(pixmap(width, height, rgba))
    }

    fn source_of(pixmap: Pixmap) -> SourceImage {
        let painted_columns = pixmap
            .data()
            .chunks_exact(pixmap.width() as usize * BYTES_PER_PIXEL)
            .map(painted_columns)
            .collect();
        SourceImage {
            pixmap,
            painted_columns,
        }
    }

    fn pixmap(width: u32, height: u32, rgba: [u8; 4]) -> Pixmap {
        let mut pixmap = Pixmap::new(width, height).unwrap();
        for pixel in pixmap.data_mut().as_chunks_mut::<BYTES_PER_PIXEL>().0 {
            *pixel = rgba;
        }
        pixmap
    }

    fn pixel(pixmap: &Pixmap, x: u32, y: u32) -> [u8; 4] {
        let at = (y * pixmap.width() + x) as usize * 4;
        pixmap.data()[at..at + 4].try_into().unwrap()
    }

    const AT_ORIGIN: Placement = Placement {
        left: 0.0,
        top: 0.0,
        scale_x: 1.0,
        scale_y: 1.0,
    };

    #[test]
    fn copies_unscaled_images() {
        let mut target = pixmap(4, 4, [0, 0, 0, 255]);
        let source = image(2, 2, [200, 100, 0, 255]);
        let placement = Placement {
            left: 1.0,
            top: 2.0,
            ..AT_ORIGIN
        };
        draw_scaled(
            &mut target,
            &source,
            placement,
            1.0,
            Blend::SourceOver,
            None,
        );
        assert_eq!(pixel(&target, 1, 2), [200, 100, 0, 255]);
        assert_eq!(pixel(&target, 2, 3), [200, 100, 0, 255]);
        assert_eq!(pixel(&target, 0, 2), [0, 0, 0, 255]);
        assert_eq!(pixel(&target, 1, 1), [0, 0, 0, 255]);
    }

    #[test]
    fn blends_translucent_images_over() {
        let mut target = pixmap(1, 1, [0, 0, 200, 255]);
        let source = image(1, 1, [100, 0, 0, 128]); // red at half opacity, premultiplied
        draw_scaled(
            &mut target,
            &source,
            AT_ORIGIN,
            1.0,
            Blend::SourceOver,
            None,
        );
        assert_eq!(pixel(&target, 0, 0), [100, 0, 100, 255]);
        draw_scaled(&mut target, &source, AT_ORIGIN, 0.5, Blend::Plus, None);
        assert_eq!(pixel(&target, 0, 0), [150, 0, 100, 255]);
    }

    #[test]
    fn scales_up_smoothly() {
        let mut target = pixmap(4, 1, [0, 0, 0, 255]);
        let mut pixels = pixmap(2, 1, [0, 0, 0, 255]);
        pixels.data_mut()[4..8].copy_from_slice(&[255, 255, 255, 255]);
        let source = source_of(pixels);
        let doubled = Placement {
            scale_x: 2.0,
            ..AT_ORIGIN
        };
        draw_scaled(&mut target, &source, doubled, 1.0, Blend::SourceOver, None);
        let reds: Vec<u8> = (0..4).map(|x| pixel(&target, x, 0)[0]).collect();
        assert_eq!(reds, [0, 64, 191, 255]);
    }

    #[test]
    fn stays_within_the_target_and_the_clip() {
        let mut target = pixmap(2, 2, [0, 0, 0, 0]);
        let source = image(3, 3, [255, 255, 255, 255]);
        let mut clip = Mask::new(2, 2).unwrap();
        clip.data_mut()[0] = 255;
        let placement = Placement {
            left: -1.0,
            top: -1.0,
            ..AT_ORIGIN
        };
        draw_scaled(
            &mut target,
            &source,
            placement,
            1.0,
            Blend::SourceOver,
            Some(&clip),
        );
        assert_eq!(pixel(&target, 0, 0), [255; 4]);
        assert_eq!(pixel(&target, 1, 1), [0; 4]);
    }

    #[test]
    fn converts_straight_alpha_and_finds_the_painted_columns() {
        let mut straight = vec![0; 4 * 2 * 4];
        straight[4..8].copy_from_slice(&[200, 100, 50, 128]);
        straight[8..12].copy_from_slice(&[10, 10, 10, 255]);
        let image = SourceImage::new(&RgbaImage::from_pixels(4, 2, straight)).unwrap();
        assert_eq!(pixel(&image.pixmap, 1, 0), [100, 50, 25, 128]);
        assert_eq!(image.painted_columns, [Some(1..=2), None]);
        assert_eq!(image.painted_columns(1, 0), Some(1..=2));
        assert_eq!(image.painted_columns(1, 1), None);
    }

    #[test]
    fn skips_what_is_not_painted() {
        let mut target = pixmap(4, 1, [9, 9, 9, 255]);
        let mut pixels = pixmap(4, 1, [0; 4]);
        pixels.data_mut()[8..12].copy_from_slice(&[255; 4]);
        let source = source_of(pixels);
        draw_scaled(
            &mut target,
            &source,
            AT_ORIGIN,
            1.0,
            Blend::SourceOver,
            None,
        );
        let reds: Vec<u8> = (0..4).map(|x| pixel(&target, x, 0)[0]).collect();
        assert_eq!(reds, [9, 9, 255, 9]);
    }

    #[test]
    fn only_scales_and_moves() {
        assert!(Placement::of(&Transform::from_row(2.0, 0.0, 0.0, 2.0, 5.0, 1.0)).is_some());
        assert!(Placement::of(&Transform::from_row(0.0, 1.0, -1.0, 0.0, 0.0, 0.0)).is_none());
        assert!(Placement::of(&Transform::from_scale(-1.0, 1.0)).is_none());
    }
}
