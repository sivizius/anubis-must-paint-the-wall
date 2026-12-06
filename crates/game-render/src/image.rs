//! Images drawn on the canvas, such as the paint layer on the wall.

use core::sync::atomic::{AtomicU64, Ordering};

/// Gives every image its own identity, so backends can cache what they uploaded.
static NEXT_IMAGE_ID: AtomicU64 = AtomicU64::new(0);

/// An image of straight (not premultiplied) RGBA pixels, 4 bytes each, row by row.
///
/// Backends may keep a copy of it (on the GPU, or in an off-screen canvas): they
/// upload it again only when its [`id`](Self::id) or [`revision`](Self::revision)
/// changed, and every change goes through [`pixels_mut`](Self::pixels_mut).
#[derive(Debug)]
pub struct RgbaImage {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    id: u64,
    revision: u64,
}

impl RgbaImage {
    /// A fully transparent image.
    pub fn new(width: u32, height: u32) -> Self {
        Self::from_pixels(width, height, vec![0; width as usize * height as usize * 4])
    }

    /// An image from its pixels.
    ///
    /// # Panics
    ///
    /// If `pixels` does not hold exactly `width × height` RGBA pixels.
    pub fn from_pixels(width: u32, height: u32, pixels: Vec<u8>) -> Self {
        assert_eq!(
            pixels.len(),
            width as usize * height as usize * 4,
            "an RGBA image needs 4 bytes per pixel"
        );
        Self {
            width,
            height,
            pixels,
            id: NEXT_IMAGE_ID.fetch_add(1, Ordering::Relaxed),
            revision: 0,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// The pixels, for changing them; counts as a new revision.
    pub fn pixels_mut(&mut self) -> &mut [u8] {
        self.revision += 1;
        &mut self.pixels
    }

    /// Identifies this image among all images.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Counts the changes to the pixels.
    pub fn revision(&self) -> u64 {
        self.revision
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_count_as_revisions() {
        let mut image = RgbaImage::new(2, 1);
        assert_eq!(image.pixels(), [0; 8]);
        assert_eq!(image.revision(), 0);
        image.pixels_mut()[3] = 255;
        assert_eq!(image.revision(), 1);
        assert_ne!(image.id(), RgbaImage::new(2, 1).id());
    }

    #[test]
    #[should_panic(expected = "4 bytes per pixel")]
    fn rejects_the_wrong_size() {
        RgbaImage::from_pixels(2, 2, vec![0; 15]);
    }
}
