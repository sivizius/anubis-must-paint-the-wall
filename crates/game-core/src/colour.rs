//! Colours, as the game uses them: opaque RGB, written as `#rrggbb`.

use core::fmt;

/// An opaque colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Parses `#rrggbb` (case-insensitive). Usable in constants: invalid input fails to compile there.
    pub const fn hex(text: &str) -> Self {
        match Self::parse(text) {
            Some(colour) => colour,
            None => panic!("not a #rrggbb colour"),
        }
    }

    /// Parses `#rrggbb` (case-insensitive), or returns `None`.
    pub const fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        if bytes.len() != 7 || bytes[0] != b'#' {
            return None;
        }
        let (Some(r), Some(g), Some(b)) = (
            hex_byte(bytes[1], bytes[2]),
            hex_byte(bytes[3], bytes[4]),
            hex_byte(bytes[5], bytes[6]),
        ) else {
            return None;
        };
        Some(Self { r, g, b })
    }

    /// Mixes towards `other` by `amount` (0 = self, 1 = other), rounding like the JavaScript version.
    pub fn mix(self, other: Self, amount: f64) -> Self {
        let channel = |a: u8, b: u8| {
            let a = f64::from(a);
            js_round(a + (f64::from(b) - a) * amount).clamp(0.0, 255.0) as u8
        };
        Self {
            r: channel(self.r, other.r),
            g: channel(self.g, other.g),
            b: channel(self.b, other.b),
        }
    }
}

impl fmt::Display for Rgb {
    /// Formats as `#rrggbb`, lower case.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

const fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

const fn hex_byte(high: u8, low: u8) -> Option<u8> {
    match (hex_digit(high), hex_digit(low)) {
        (Some(h), Some(l)) => Some(h * 16 + l),
        _ => None,
    }
}

/// `Math.round` of JavaScript: halves round towards positive infinity.
pub fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats() {
        let colour = Rgb::hex("#5BCEFA");
        assert_eq!(colour, Rgb::new(0x5b, 0xce, 0xfa));
        assert_eq!(colour.to_string(), "#5bcefa");
        assert_eq!(Rgb::parse("5bcefa"), None);
        assert_eq!(Rgb::parse("#5bcefg"), None);
    }

    #[test]
    fn mixes_like_the_javascript_version() {
        let black = Rgb::hex("#000000");
        let white = Rgb::hex("#ffffff");
        assert_eq!(black.mix(white, 0.5), Rgb::new(128, 128, 128));
        assert_eq!(black.mix(white, 0.0), black);
        assert_eq!(black.mix(white, 1.0), white);
    }

    #[test]
    fn rounds_halves_up() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
    }
}
