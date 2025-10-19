use glam::IVec2;
use crate::{color::Color, framebuffer::Framebuffer};

#[inline]
fn edge(a: IVec2, b: IVec2, p: IVec2) -> i32 {
    (p.x - a.x) * (b.y - a.y) - (p.y - a.y) * (b.x - a.x)
}

pub fn draw_triangle_fill(fb: &mut Framebuffer, p0: IVec2, p1: IVec2, p2: IVec2, color: Color) {
    // Bounding box
    let min_x = p0.x.min(p1.x).min(p2.x).max(0);
    let min_y = p0.y.min(p1.y).min(p2.y).max(0);
    let max_x = p0.x.max(p1.x).max(p2.x).min(fb.width as i32 - 1);
    let max_y = p0.y.max(p1.y).max(p2.y).min(fb.height as i32 - 1);

    // Área para orientación; si es 0, degenerado
    let area = edge(p0, p1, p2);
    if area == 0 { return; }
    let (a, b, c) = if area > 0 { (p0, p1, p2) } else { (p0, p2, p1) };

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let p = IVec2::new(x, y);
            let w0 = edge(b, c, p);
            let w1 = edge(c, a, p);
            let w2 = edge(a, b, p);
            if w0 >= 0 && w1 >= 0 && w2 >= 0 {
                fb.put_pixel(x, y, color);
            }
        }
    }
}

// (Opcional) wireframe
pub fn draw_triangle_wire(fb: &mut Framebuffer, p0: IVec2, p1: IVec2, p2: IVec2, color: Color) {
    draw_line(fb, p0, p1, color);
    draw_line(fb, p1, p2, color);
    draw_line(fb, p2, p0, color);
}

fn draw_line(fb: &mut Framebuffer, p0: IVec2, p1: IVec2, color: Color) {
    // Bresenham
    let (mut x0, mut y0) = (p0.x, p0.y);
    let (x1, y1) = (p1.x, p1.y);
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        fb.put_pixel(x0, y0, color);
        if x0 == x1 && y0 == y1 { break; }
        let e2 = 2 * err;
        if e2 >= dy { err += dy; x0 += sx; }
        if e2 <= dx { err += dx; y0 += sy; }
    }
}
