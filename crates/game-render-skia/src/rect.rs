//! Filling rectangles that are neither rotated nor skewed with one colour,
//! such as the night's shade over the room: each pixel covered by the share
//! of its area inside the rectangle, like the browser does.
//!
//! tiny-skia's pipeline took about 6.5 ms for a translucent rectangle over
//! 1920 × 1080; this takes about a third of that.

use tiny_skia::{Mask, Pixmap, Rect};

use crate::blend::{BYTES_PER_PIXEL, Blend, blend_into};

/// Fixed-point coverage: a whole pixel is this much.
const FULL: u32 = 256;

/// One row or column of pixels a rectangle touches, and how much of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Span {
    index: usize,
    coverage: u32,
}

/// The pixels from `start` to `end` along one axis, with the share of each that is covered.
fn spans(start: f32, end: f32, size: u32) -> Vec<Span> {
    let first = start.floor().max(0.0) as usize;
    let last = (end.ceil().min(size as f32) as usize).max(first);
    (first..last)
        .map(|index| {
            let covered = end.min(index as f32 + 1.0) - start.max(index as f32);
            Span {
                index,
                coverage: (covered.clamp(0.0, 1.0) * FULL as f32).round() as u32,
            }
        })
        .filter(|span| span.coverage > 0)
        .collect()
}

/// A premultiplied colour, times a coverage.
fn scaled(colour: [u8; 4], coverage: u32) -> [u8; 4] {
    if coverage >= FULL {
        return colour;
    }
    colour.map(|channel| ((u32::from(channel) * coverage + FULL / 2) / FULL) as u8)
}

/// Fills `rect` (in pixels) with a premultiplied colour, within `clip`.
pub fn fill_rect(
    target: &mut Pixmap,
    rect: Rect,
    colour: [u8; 4],
    blend: Blend,
    clip: Option<&Mask>,
) {
    let width = target.width() as usize;
    let columns = spans(rect.left(), rect.right(), target.width());
    let rows = spans(rect.top(), rect.bottom(), target.height());
    let row_length = width * BYTES_PER_PIXEL;
    let data = target.data_mut();
    for row in rows {
        let target_row = &mut data[row.index * row_length..][..row_length];
        let clip_row = clip.map(|mask| &mask.data()[row.index * width..][..width]);
        match clip_row {
            None if row.coverage == FULL => fill_full_row(target_row, &columns, colour, blend),
            _ => fill_row(target_row, &columns, row.coverage, clip_row, colour, blend),
        }
    }
}

/// A row covered fully and without a clip: only its ends may be covered partly.
fn fill_full_row(row: &mut [u8], columns: &[Span], colour: [u8; 4], blend: Blend) {
    let inner = columns.iter().position(|column| column.coverage == FULL);
    let outer_end = columns.iter().rposition(|column| column.coverage == FULL);
    let (Some(first), Some(last)) = (inner, outer_end) else {
        return fill_row(row, columns, FULL, None, colour, blend);
    };
    fill_row(row, &columns[..first], FULL, None, colour, blend);
    fill_row(row, &columns[last + 1..], FULL, None, colour, blend);
    let pixels = &mut row
        [columns[first].index * BYTES_PER_PIXEL..(columns[last].index + 1) * BYTES_PER_PIXEL];
    let opaque_over = blend == Blend::SourceOver && colour[3] == u8::MAX;
    for pixel in pixels.as_chunks_mut::<BYTES_PER_PIXEL>().0 {
        if opaque_over {
            *pixel = colour;
        } else {
            blend_into(pixel, colour, blend);
        }
    }
}

/// A row pixel by pixel, each covered by its share of the rectangle and the clip.
fn fill_row(
    row: &mut [u8],
    columns: &[Span],
    row_coverage: u32,
    clip_row: Option<&[u8]>,
    colour: [u8; 4],
    blend: Blend,
) {
    for column in columns {
        let mut coverage = row_coverage * column.coverage / FULL;
        if let Some(clip_row) = clip_row {
            coverage = (coverage * u32::from(clip_row[column.index]) + 127) / 255;
        }
        let pixel = &mut row[column.index * BYTES_PER_PIXEL..][..BYTES_PER_PIXEL];
        blend_into(pixel, scaled(colour, coverage), blend);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(pixmap: &Pixmap, x: u32, y: u32) -> [u8; 4] {
        let at = (y * pixmap.width() + x) as usize * BYTES_PER_PIXEL;
        pixmap.data()[at..at + BYTES_PER_PIXEL].try_into().unwrap()
    }

    #[test]
    fn covers_pixels_by_area() {
        assert_eq!(
            spans(0.5, 2.0, 10),
            [
                Span {
                    index: 0,
                    coverage: 128
                },
                Span {
                    index: 1,
                    coverage: FULL
                }
            ]
        );
        assert_eq!(spans(-5.0, 1.0, 10).len(), 1, "clipped to the pixmap");
        assert!(spans(12.0, 15.0, 10).is_empty());
        assert!(spans(1.2, 1.2, 10).is_empty());
    }

    #[test]
    fn fills_with_soft_edges() {
        let mut target = Pixmap::new(3, 1).unwrap();
        let rect = Rect::from_ltrb(0.0, 0.0, 1.5, 1.0).unwrap();
        fill_rect(&mut target, rect, [255, 0, 0, 255], Blend::SourceOver, None);
        assert_eq!(pixel(&target, 0, 0), [255, 0, 0, 255]);
        assert_eq!(pixel(&target, 1, 0), [128, 0, 0, 128]);
        assert_eq!(pixel(&target, 2, 0), [0; 4]);
    }

    #[test]
    fn fills_within_the_clip() {
        let mut target = Pixmap::new(2, 1).unwrap();
        let mut clip = Mask::new(2, 1).unwrap();
        clip.data_mut()[1] = 255;
        let rect = Rect::from_ltrb(0.0, 0.0, 2.0, 1.0).unwrap();
        fill_rect(
            &mut target,
            rect,
            [0, 0, 100, 100],
            Blend::Plus,
            Some(&clip),
        );
        assert_eq!(pixel(&target, 0, 0), [0; 4]);
        assert_eq!(pixel(&target, 1, 0), [0, 0, 100, 100]);
    }
}
