//! Animated, lossless WebP, in pure Rust.
//!
//! [`image-webp`](https://crates.io/crates/image-webp) encodes single lossless
//! (VP8L) images; this module puts them into the extended file format's
//! animation chunks (`VP8X`, `ANIM`, `ANMF`, see
//! <https://developers.google.com/speed/webp/docs/riff_container>).
//!
//! Like libwebp's animation encoder, it stores only what changed: each frame
//! is the smallest rectangle around the pixels that differ from the frame
//! before, encoded twice, once as it is and once with the unchanged pixels
//! transparent (blended onto the frame before), and whichever is smaller is
//! kept. A frame that is the same as the one before only lengthens that one.

use std::io::{self, Write};

use image_webp::{ColorType, EncodingError, WebPEncoder};

/// Bytes per pixel of the frames: RGBA.
const CHANNELS: usize = 4;
type Pixel = [u8; CHANNELS];

/// The `VP8X` flags of an animation, and of one with transparent pixels.
const ANIMATION_FLAG: u8 = 1 << 1;
const ALPHA_FLAG: u8 = 1 << 4;
/// The `ANMF` flags: draw the frame over the canvas without blending.
const NO_BLENDING: u8 = 1 << 1;
/// The longest a frame can last, in milliseconds (24 bits).
const MAX_DURATION: u32 = (1 << 24) - 1;

/// A rectangle of the canvas, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rect {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

/// One frame of the animation, encoded.
#[derive(Debug)]
struct Frame {
    rect: Rect,
    /// The `VP8L` bitstream.
    bitstream: Vec<u8>,
    /// Whether it is blended onto the frame before (it has transparent pixels).
    blended: bool,
    duration: u32,
}

/// Collects the frames of an animation and writes them as an animated WebP.
#[derive(Debug)]
pub struct AnimationEncoder {
    width: usize,
    height: usize,
    /// The canvas as of the last frame, RGBA.
    canvas: Vec<u8>,
    frames: Vec<Frame>,
}

impl AnimationEncoder {
    /// An animation of `width` × `height` pixels (at most 16384 each).
    pub fn new(width: u32, height: u32) -> Self {
        let (width, height) = (width as usize, height as usize);
        Self {
            width,
            height,
            canvas: vec![0; width * height * CHANNELS],
            frames: Vec::new(),
        }
    }

    /// Frames added so far; a frame like the one before doesn't count.
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    /// Adds a frame of opaque RGBA pixels, shown for `duration` milliseconds.
    ///
    /// # Panics
    ///
    /// If `rgba` doesn't hold exactly `width` × `height` pixels.
    pub fn add_frame(&mut self, rgba: &[u8], duration: u32) -> Result<(), EncodingError> {
        assert_eq!(rgba.len(), self.canvas.len(), "a frame of the canvas' size");
        let Some(rect) = self.changed_rect(rgba) else {
            if let Some(last) = self.frames.last_mut() {
                last.duration = last.duration.saturating_add(duration);
                return Ok(());
            }
            // The first frame is always stored, even if it is transparent black.
            return self.push(rgba, self.whole_canvas(), duration);
        };
        self.push(rgba, rect, duration)
    }

    /// Writes the animation, played in an endless loop over `background` (RGBA).
    pub fn write(&self, mut writer: impl Write, background: [u8; 4]) -> io::Result<()> {
        let has_alpha = self.frames.iter().any(|frame| frame.blended);
        let mut vp8x = Vec::with_capacity(10);
        vp8x.push(ANIMATION_FLAG | if has_alpha { ALPHA_FLAG } else { 0 });
        vp8x.extend_from_slice(&[0; 3]);
        vp8x.extend_from_slice(&u24(self.width - 1));
        vp8x.extend_from_slice(&u24(self.height - 1));

        let [red, green, blue, alpha] = background;
        let mut anim = vec![blue, green, red, alpha];
        anim.extend_from_slice(&0u16.to_le_bytes()); // loop for ever

        let frames: Vec<Vec<u8>> = self.frames.iter().map(anmf).collect();
        let size = 4
            + chunk_size(vp8x.len())
            + chunk_size(anim.len())
            + frames
                .iter()
                .map(|frame| chunk_size(frame.len()))
                .sum::<usize>();
        let size = u32::try_from(size)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "too large for WebP"))?;

        writer.write_all(b"RIFF")?;
        writer.write_all(&size.to_le_bytes())?;
        writer.write_all(b"WEBP")?;
        write_chunk(&mut writer, b"VP8X", &vp8x)?;
        write_chunk(&mut writer, b"ANIM", &anim)?;
        for frame in &frames {
            write_chunk(&mut writer, b"ANMF", frame)?;
        }
        writer.flush()
    }

    fn whole_canvas(&self) -> Rect {
        Rect {
            x: 0,
            y: 0,
            width: self.width,
            height: self.height,
        }
    }

    /// The smallest rectangle around the pixels that differ from the canvas,
    /// starting at even coordinates (WebP stores offsets halved).
    fn changed_rect(&self, rgba: &[u8]) -> Option<Rect> {
        let row_bytes = self.width * CHANNELS;
        let rows = || {
            rgba.chunks_exact(row_bytes)
                .zip(self.canvas.chunks_exact(row_bytes))
        };
        let differs = |(new, old): (&[u8], &[u8])| new != old;
        let top = rows().position(differs)?;
        let bottom = self.height - rows().rev().position(differs).unwrap_or_default();
        let (mut left, mut right) = (self.width, 0);
        for (new, old) in rows().take(bottom).skip(top) {
            let pixels = || pixels(new).iter().zip(pixels(old));
            let differs = |(new, old): (&Pixel, &Pixel)| new != old;
            if let Some(first) = pixels().position(differs) {
                left = left.min(first);
                right = right.max(self.width - pixels().rev().position(differs).unwrap_or(0));
            }
        }
        let (x, y) = (left & !1, top & !1);
        Some(Rect {
            x,
            y,
            width: right - x,
            height: bottom - y,
        })
    }

    /// Encodes the `rect` of the frame `rgba` and makes it the canvas.
    fn push(&mut self, rgba: &[u8], rect: Rect, duration: u32) -> Result<(), EncodingError> {
        let mut opaque = Vec::with_capacity(rect.width * rect.height * 3);
        let mut blended = Vec::with_capacity(rect.width * rect.height * CHANNELS);
        let row_bytes = self.width * CHANNELS;
        for row in rect.y..rect.y + rect.height {
            let start = row * row_bytes + rect.x * CHANNELS;
            let end = start + rect.width * CHANNELS;
            for (new, old) in pixels(&rgba[start..end])
                .iter()
                .zip(pixels(&self.canvas[start..end]))
            {
                opaque.extend_from_slice(&new[..3]);
                blended.extend_from_slice(if new == old { &[0; CHANNELS] } else { new });
            }
            self.canvas[start..end].copy_from_slice(&rgba[start..end]);
        }
        let opaque = encode(&opaque, rect, ColorType::Rgb8)?;
        // The first frame has nothing to blend onto.
        let blended = if self.frames.is_empty() {
            None
        } else {
            Some(encode(&blended, rect, ColorType::Rgba8)?)
        };
        let (bitstream, blended) = match blended {
            Some(blended) if blended.len() < opaque.len() => (blended, true),
            _ => (opaque, false),
        };
        self.frames.push(Frame {
            rect,
            bitstream,
            blended,
            duration: duration.min(MAX_DURATION),
        });
        Ok(())
    }
}

/// The pixels of RGBA bytes.
fn pixels(rgba: &[u8]) -> &[Pixel] {
    rgba.as_chunks().0
}

/// The `VP8L` bitstream of an image of `rect`'s size.
fn encode(pixels: &[u8], rect: Rect, colour: ColorType) -> Result<Vec<u8>, EncodingError> {
    let mut file = Vec::new();
    // At most 16384 × 16384 pixels, which the encoder checks.
    let (width, height) = (rect.width as u32, rect.height as u32);
    WebPEncoder::new(&mut file).encode(pixels, width, height, colour)?;
    // A simple file: "RIFF", its size, "WEBP", then the one chunk "VP8L", its size and the bitstream.
    let length = u32::from_le_bytes([file[16], file[17], file[18], file[19]]) as usize;
    Ok(file[20..20 + length].to_vec())
}

/// The payload of a frame's `ANMF` chunk.
fn anmf(frame: &Frame) -> Vec<u8> {
    let mut chunk = Vec::with_capacity(16 + 8 + frame.bitstream.len());
    chunk.extend_from_slice(&u24(frame.rect.x / 2));
    chunk.extend_from_slice(&u24(frame.rect.y / 2));
    chunk.extend_from_slice(&u24(frame.rect.width - 1));
    chunk.extend_from_slice(&u24(frame.rect.height - 1));
    chunk.extend_from_slice(&u24(frame.duration as usize));
    chunk.push(if frame.blended { 0 } else { NO_BLENDING });
    write_chunk(&mut chunk, b"VP8L", &frame.bitstream).expect("writing to memory");
    chunk
}

/// The 24-bit little-endian number `value` (which must fit).
fn u24(value: usize) -> [u8; 3] {
    let [a, b, c, _] = (value as u32).to_le_bytes();
    [a, b, c]
}

/// The size of a chunk with this payload: its header, the payload and the padding to an even size.
fn chunk_size(payload: usize) -> usize {
    8 + payload + payload % 2
}

fn write_chunk(mut writer: impl Write, name: &[u8; 4], payload: &[u8]) -> io::Result<()> {
    writer.write_all(name)?;
    writer.write_all(&(payload.len() as u32).to_le_bytes())?;
    writer.write_all(payload)?;
    if payload.len() % 2 == 1 {
        writer.write_all(&[0])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use image_webp::{LoopCount, WebPDecoder};

    use super::*;

    const WIDTH: u32 = 37;
    const HEIGHT: u32 = 21;
    const BACKGROUND: [u8; 4] = [0x12, 0x34, 0x56, 0xff];

    /// A frame of a square of `colour` at `x`, on a gradient.
    fn frame(x: usize, colour: [u8; 3]) -> Vec<u8> {
        let mut pixels = Vec::new();
        for row in 0..HEIGHT as usize {
            for column in 0..WIDTH as usize {
                let rgb = if (x..x + 5).contains(&column) && (7..12).contains(&row) {
                    colour
                } else {
                    [column as u8 * 6, row as u8 * 11, 200]
                };
                pixels.extend_from_slice(&rgb);
                pixels.push(0xff);
            }
        }
        pixels
    }

    /// The decoder, and every frame with its duration.
    type Decoded<'a> = (WebPDecoder<Cursor<&'a [u8]>>, Vec<(Vec<u8>, u32)>);

    fn decode(bytes: &[u8]) -> Decoded<'_> {
        let mut decoder = WebPDecoder::new(Cursor::new(bytes)).expect("a WebP");
        let mut frames = Vec::new();
        for _ in 0..decoder.num_frames() {
            let mut buffer = vec![0; decoder.output_buffer_size().expect("a size")];
            let duration = decoder.read_frame(&mut buffer).expect("a frame");
            frames.push((buffer, duration));
        }
        (decoder, frames)
    }

    #[test]
    fn decodes_to_the_same_frames() {
        let inputs = [
            frame(3, [255, 0, 0]),
            frame(4, [255, 0, 0]),
            frame(20, [0, 255, 0]),
            frame(20, [0, 0, 255]),
            frame(31, [9, 9, 9]),
        ];
        let mut encoder = AnimationEncoder::new(WIDTH, HEIGHT);
        for (index, input) in inputs.iter().enumerate() {
            encoder
                .add_frame(input, 30 + index as u32)
                .expect("encoded");
        }
        assert_eq!(encoder.frame_count(), inputs.len());
        let mut bytes = Vec::new();
        encoder.write(&mut bytes, BACKGROUND).expect("written");

        let (decoder, frames) = decode(&bytes);
        assert!(decoder.is_animated());
        assert_eq!(decoder.dimensions(), (WIDTH, HEIGHT));
        assert_eq!(decoder.loop_count(), LoopCount::Forever);
        assert_eq!(decoder.num_frames() as usize, inputs.len());
        for (index, ((output, duration), input)) in frames.iter().zip(&inputs).enumerate() {
            assert_eq!(*duration, 30 + index as u32, "frame {index}");
            // Decoded with alpha if any frame is blended, else without.
            let rgba: Vec<u8> = if decoder.has_alpha() {
                output.clone()
            } else {
                output
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .flat_map(|&[red, green, blue]| [red, green, blue, 0xff])
                    .collect()
            };
            // Lossless: exactly the same pixels.
            assert!(rgba == *input, "frame {index} differs");
        }
        // Some frames are stored blended, some not.
        assert!(encoder.frames.iter().any(|frame| frame.blended));
        assert!(encoder.frames.iter().skip(1).any(|frame| !frame.blended));
    }

    #[test]
    fn stores_only_what_changed() {
        let mut encoder = AnimationEncoder::new(WIDTH, HEIGHT);
        encoder
            .add_frame(&frame(3, [255, 0, 0]), 10)
            .expect("encoded");
        encoder
            .add_frame(&frame(5, [255, 0, 0]), 10)
            .expect("encoded");
        assert_eq!(encoder.frames[0].rect, encoder.whole_canvas());
        // Columns 3 to 9 changed, rows 7 to 11; the rectangle starts at even coordinates.
        assert_eq!(
            encoder.frames[1].rect,
            Rect {
                x: 2,
                y: 6,
                width: 8,
                height: 6
            }
        );
    }

    #[test]
    fn lengthens_the_frame_before_instead_of_repeating_it() {
        let mut encoder = AnimationEncoder::new(WIDTH, HEIGHT);
        let still = frame(3, [255, 0, 0]);
        encoder.add_frame(&still, 33).expect("encoded");
        encoder.add_frame(&still, 34).expect("encoded");
        encoder
            .add_frame(&frame(8, [255, 0, 0]), 33)
            .expect("encoded");
        assert_eq!(encoder.frame_count(), 2);
        let mut bytes = Vec::new();
        encoder.write(&mut bytes, BACKGROUND).expect("written");
        let (decoder, frames) = decode(&bytes);
        assert_eq!(decoder.loop_duration(), 100);
        assert_eq!(frames[0].1, 67);
    }

    #[test]
    fn stores_a_first_frame_like_the_empty_canvas() {
        let mut encoder = AnimationEncoder::new(2, 2);
        encoder.add_frame(&[0; 16], 50).expect("encoded");
        encoder.add_frame(&[0; 16], 50).expect("encoded");
        assert_eq!(encoder.frame_count(), 1);
        assert_eq!(encoder.frames[0].duration, 100);
    }

    #[test]
    fn pads_odd_chunks() {
        let mut bytes = Vec::new();
        write_chunk(&mut bytes, b"TEST", &[1, 2, 3]).expect("written");
        assert_eq!(bytes, b"TEST\x03\x00\x00\x00\x01\x02\x03\x00");
        assert_eq!(chunk_size(3), bytes.len());
        assert_eq!(u24(0x0a0b0c), [0x0c, 0x0b, 0x0a]);
    }
}
