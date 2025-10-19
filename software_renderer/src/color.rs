#[derive(Clone, Copy, Debug)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self(r, g, b, 255)
    }
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self(r, g, b, a)
    }
    #[inline]
    pub fn to_u32(self) -> u32 {
        // Empaque RGBA en u32 (bytes en little-endian: [R,G,B,A])
        ((self.3 as u32) << 24)
            | ((self.2 as u32) << 16)
            | ((self.1 as u32) << 8)
            | (self.0 as u32)
    }
}
