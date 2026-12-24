//! An sRGB colour with alpha.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    /// 0 to 1.
    pub a: f32,
}

impl Color {
    pub const fn rgb(hex: u32) -> Color {
        Color { r: (hex >> 16) as u8, g: (hex >> 8) as u8, b: hex as u8, a: 1.0 }
    }

    pub const fn with_alpha(self, a: f32) -> Color {
        Color { a, ..self }
    }

    /// `0xrrggbb`, without the alpha.
    pub const fn hex(self) -> u32 {
        (self.r as u32) << 16 | (self.g as u32) << 8 | self.b as u32
    }

    /// sRGB bytes with full alpha, the renderer's per-primitive colours.
    pub const fn rgb8(self) -> [u8; 4] {
        [self.r, self.g, self.b, 255]
    }

    /// The same with its own alpha.
    pub fn rgba8(self) -> [u8; 4] {
        [self.r, self.g, self.b, (self.a * 255.0).round() as u8]
    }

    /// `#rgb`, `#rrggbb` or `#rrggbbaa`.
    pub fn parse(text: &str) -> Option<Color> {
        let digits = text.strip_prefix('#')?;
        if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let n = u32::from_str_radix(digits, 16).ok()?;
        match digits.len() {
            3 => Some(Color::rgb((n >> 8 & 0xf) * 0x110000 + (n >> 4 & 0xf) * 0x1100 + (n & 0xf) * 0x11)),
            6 => Some(Color::rgb(n)),
            8 => Some(Color::rgb(n >> 8).with_alpha((n & 0xff) as f32 / 255.0)),
            _ => None,
        }
    }

    /// This colour drawn over an opaque one, blended in sRGB as the UI does.
    pub fn over(self, below: Color) -> Color {
        let mix = |top: u8, under: u8| (top as f32 * self.a + under as f32 * (1.0 - self.a)).round() as u8;
        Color { r: mix(self.r, below.r), g: mix(self.g, below.g), b: mix(self.b, below.b), a: 1.0 }
    }

    /// WCAG relative luminance.
    pub fn luminance(self) -> f32 {
        let lin = |c: u8| {
            let c = c as f32 / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    /// WCAG contrast ratio of two opaque colours, 1 to 21.
    pub fn contrast(self, other: Color) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
}

impl From<u32> for Color {
    fn from(hex: u32) -> Color {
        Color::rgb(hex)
    }
}
