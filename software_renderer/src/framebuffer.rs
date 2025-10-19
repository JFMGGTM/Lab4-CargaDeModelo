use crate::color::Color;

pub struct Framebuffer {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u32>, // RGBA8 empaquetado en u32 (R,G,B,A en to_le_bytes)
}

impl Framebuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            data: vec![0; (width * height) as usize],
        }
    }

    #[inline]
    pub fn clear(&mut self, c: Color) {
        self.data.fill(c.to_u32());
    }

    #[inline]
    pub fn put_pixel(&mut self, x: i32, y: i32, c: Color) {
        if x < 0 || y < 0 { return; }
        let (x, y) = (x as u32, y as u32);
        if x >= self.width || y >= self.height { return; }
        let idx = (y * self.width + x) as usize;
        self.data[idx] = c.to_u32();
    }
}
