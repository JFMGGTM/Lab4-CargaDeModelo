use glam::{Vec3, IVec2};

pub fn compute_center_scale(vertices: &[Vec3], screen_w: i32, screen_h: i32) -> (Vec3, f32) {
    let mut min = vertices[0];
    let mut max = vertices[0];
    for &p in vertices.iter() {
        min = min.min(p);
        max = max.max(p);
    }
    let center = (min + max) * 0.5;
    let size = max - min;
    let max_dim = size.x.max(size.y).max(size.z).max(1.0);
    let target = 0.8 * (screen_w.min(screen_h) as f32); // 80% del lado menor
    let scale = target / max_dim;
    (center, scale)
}

pub fn to_screen(p: Vec3, w: i32, h: i32) -> IVec2 {
    // Proyección ortográfica; invertimos Y para pantalla
    let x = (p.x + (w as f32) * 0.5).round() as i32;
    let y = (-p.y + (h as f32) * 0.5).round() as i32;
    IVec2::new(x, y)
}
