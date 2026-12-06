//! Converting the drawn frame for the window: tiny-skia draws premultiplied
//! RGBA bytes, softbuffer shows one `u32` per pixel as `0x00RRGGBB`.
//!
//! Frames are drawn on the CPU, which takes about as long as there are pixels:
//! a full HD frame takes most of a frame at 60 Hz. Larger windows (a 4K
//! screen) are therefore drawn at a whole fraction of their size, and each
//! pixel is shown as a square of 2 × 2 (or more) pixels.

/// The most pixels drawn per frame: full HD.
pub const MAX_DRAWN_PIXELS: u64 = 1920 * 1080;

/// By how much a window of `width` × `height` pixels is drawn smaller: 1 up to full HD, 2 up
/// to 4K, and so on.
pub fn scale_divisor(width: u32, height: u32) -> u32 {
    let mut divisor = 1;
    while u64::from(width.div_ceil(divisor)) * u64::from(height.div_ceil(divisor))
        > MAX_DRAWN_PIXELS
    {
        divisor += 1;
    }
    divisor
}

/// The size a window of `width` × `height` pixels is drawn at.
pub fn drawn_size(width: u32, height: u32) -> (u32, u32) {
    let divisor = scale_divisor(width, height);
    (width.div_ceil(divisor), height.div_ceil(divisor))
}

/// Shows a frame of `rgba` pixels (premultiplied, `rgba_width` wide) in `out`, a window
/// `out_width` pixels wide, each pixel as a square of `divisor` × `divisor` pixels; what does
/// not fit is cut off.
pub fn scale_to_0rgb(rgba: &[u8], rgba_width: u32, divisor: u32, out: &mut [u32], out_width: u32) {
    let (rgba_width, divisor, out_width) =
        (rgba_width as usize, divisor as usize, out_width as usize);
    if divisor == 1 && rgba_width == out_width {
        premultiplied_rgba_to_0rgb(rgba, out);
        return;
    }
    let mut row = vec![0; rgba_width];
    for (index, out_row) in out.chunks_mut(out_width).enumerate() {
        let source = index / divisor;
        let Some(rgba_row) = rgba.get(source * rgba_width * 4..(source + 1) * rgba_width * 4)
        else {
            break;
        };
        if index % divisor == 0 {
            premultiplied_rgba_to_0rgb(rgba_row, &mut row);
        }
        for (x, target) in out_row.iter_mut().enumerate() {
            *target = row.get(x / divisor).copied().unwrap_or(0);
        }
    }
}

/// Converts premultiplied RGBA pixels into softbuffer's `0RGB`, as if over black: the
/// premultiplied colour channels are exactly that. (A frame of the game is opaque anyway,
/// as `begin_frame` fills the whole canvas first.) Converts as many pixels as both hold.
pub fn premultiplied_rgba_to_0rgb(rgba: &[u8], out: &mut [u32]) {
    for (&[red, green, blue, _], target) in rgba.as_chunks::<4>().0.iter().zip(out.iter_mut()) {
        let [red, green, blue] = [red, green, blue].map(u32::from);
        *target = (red << 16) | (green << 8) | blue;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opaque_pixels_keep_their_colour() {
        let rgba = [0x12, 0x34, 0x56, 0xff, 0xff, 0x00, 0x80, 0xff];
        let mut out = [0; 2];
        premultiplied_rgba_to_0rgb(&rgba, &mut out);
        assert_eq!(out, [0x0012_3456, 0x00ff_0080]);
    }

    #[test]
    fn translucent_pixels_are_shown_over_black() {
        // Half-transparent white, premultiplied: (128, 128, 128, 128).
        let mut out = [0xffff_ffff];
        premultiplied_rgba_to_0rgb(&[128, 128, 128, 128], &mut out);
        assert_eq!(out, [0x0080_8080]);
        premultiplied_rgba_to_0rgb(&[0, 0, 0, 0], &mut out);
        assert_eq!(out, [0], "transparent is black");
    }

    #[test]
    fn large_windows_are_drawn_smaller() {
        assert_eq!(scale_divisor(1280, 720), 1);
        assert_eq!(scale_divisor(1920, 1080), 1);
        assert_eq!(drawn_size(1920, 1200), (960, 600));
        assert_eq!(drawn_size(3840, 2160), (1920, 1080));
        assert_eq!(drawn_size(3841, 2160), (1281, 720));
        assert_eq!(scale_divisor(1, 1), 1);
    }

    #[test]
    fn each_pixel_becomes_a_square() {
        // 2 × 2 pixels, shown at twice the size in a window of 3 × 3: the rest is cut off.
        let rgba = [
            1, 0, 0, 255, 2, 0, 0, 255, //
            3, 0, 0, 255, 4, 0, 0, 255,
        ];
        let mut out = [0; 9];
        scale_to_0rgb(&rgba, 2, 2, &mut out, 3);
        let red = |value: u32| value << 16;
        assert_eq!(out, [1, 1, 2, 1, 1, 2, 3, 3, 4].map(red),);
    }

    #[test]
    fn the_same_size_is_converted_directly() {
        let mut out = [0; 2];
        scale_to_0rgb(&[1, 2, 3, 255, 4, 5, 6, 255], 2, 1, &mut out, 2);
        assert_eq!(out, [0x0001_0203, 0x0004_0506]);
    }

    #[test]
    fn converts_as_many_pixels_as_both_hold() {
        let mut out = [7; 3];
        premultiplied_rgba_to_0rgb(&[1, 2, 3, 255], &mut out);
        assert_eq!(out, [0x0001_0203, 7, 7]);
    }
}
