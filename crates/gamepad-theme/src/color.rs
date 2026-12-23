//! A tiny, dependency-free RGBA colour type with WCAG contrast maths.

/// 8-bit-per-channel colour stored as `0xRRGGBBAA`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgba(pub u32);

impl Rgba {
    /// Opaque colour from `0xRRGGBB`.
    pub const fn hex(rgb: u32) -> Self {
        Rgba((rgb << 8) | 0xff)
    }

    /// Same colour with alpha `a` in `0..=255`.
    pub const fn with_alpha(self, a: u8) -> Self {
        Rgba((self.0 & 0xffff_ff00) | a as u32)
    }

    /// Red, green, blue, alpha as `0.0..=1.0`.
    pub fn to_f32(self) -> [f32; 4] {
        let c = |shift: u32| ((self.0 >> shift) & 0xff) as f32 / 255.0;
        [c(24), c(16), c(8), c(0)]
    }

    /// Alpha-composites `self` over an opaque `bg`.
    pub fn over(self, bg: Rgba) -> Rgba {
        let [r, g, b, a] = self.to_f32();
        let [br, bgc, bb, _] = bg.to_f32();
        let mix = |f: f32, b: f32| ((f * a + b * (1.0 - a)) * 255.0).round() as u32;
        Rgba((mix(r, br) << 24) | (mix(g, bgc) << 16) | (mix(b, bb) << 8) | 0xff)
    }

    /// WCAG 2.x relative luminance (alpha ignored).
    pub fn luminance(self) -> f32 {
        let [r, g, b, _] = self.to_f32();
        let lin = |c: f32| {
            if c <= 0.039_28 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
    }

    /// WCAG contrast ratio between `self` and `other` (`1.0..=21.0`).
    pub fn contrast(self, other: Rgba) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        let (hi, lo) = if a > b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_on_white_is_21() {
        // FR-005-05
        let r = Rgba::hex(0x000000).contrast(Rgba::hex(0xffffff));
        assert!((r - 21.0).abs() < 0.01);
    }

    #[test]
    fn hex_and_alpha() {
        // FR-005-04
        assert_eq!(Rgba::hex(0x123456).0, 0x1234_56ff);
        assert_eq!(Rgba::hex(0x123456).with_alpha(0x80).0, 0x1234_5680);
    }

    #[test]
    fn over_blends_halfway() {
        // FR-005-04
        let c = Rgba::hex(0xffffff)
            .with_alpha(128)
            .over(Rgba::hex(0x000000));
        let [r, _, _, a] = c.to_f32();
        assert!((r - 0.502).abs() < 0.01);
        assert!((a - 1.0).abs() < f32::EPSILON);
    }
}
