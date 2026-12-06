//! Blending premultiplied pixels by hand, for the shapes drawn faster than
//! tiny-skia's pipeline draws them (images and plain rectangles).

use tiny_skia::BlendMode;

/// Pixels are RGBA, one byte per channel.
pub const BYTES_PER_PIXEL: usize = 4;

/// How new drawing is added to the pixels below it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    SourceOver,
    Plus,
}

impl Blend {
    pub fn of(mode: BlendMode) -> Option<Self> {
        match mode {
            BlendMode::SourceOver => Some(Self::SourceOver),
            BlendMode::Plus => Some(Self::Plus),
            _ => None,
        }
    }
}

/// Blends a premultiplied colour into a premultiplied pixel.
pub fn blend_into(pixel: &mut [u8], colour: [u8; 4], blend: Blend) {
    let remaining = 255 - u32::from(colour[3]);
    for (target, source) in pixel.iter_mut().zip(colour) {
        let source = u32::from(source);
        let below = u32::from(*target);
        *target = match blend {
            Blend::SourceOver => source + divide_by_255(below * remaining),
            Blend::Plus => (source + below).min(255),
        } as u8;
    }
}

/// `value / 255`, rounded, for values up to 255²: the usual shift trick.
fn divide_by_255(value: u32) -> u32 {
    let value = value + 128;
    (value + (value >> 8)) >> 8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divides_by_255() {
        for value in 0..=255 * 255 {
            assert_eq!(divide_by_255(value), (value as f64 / 255.0).round() as u32);
        }
    }

    #[test]
    fn blends_over_and_adds() {
        let mut pixel = [0, 0, 200, 255];
        blend_into(&mut pixel, [100, 0, 0, 128], Blend::SourceOver);
        assert_eq!(pixel, [100, 0, 100, 255]);
        blend_into(&mut pixel, [200, 10, 0, 200], Blend::Plus);
        assert_eq!(pixel, [255, 10, 100, 255]);
    }
}
