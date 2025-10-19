mod color;
mod framebuffer;
mod triangle;
mod obj_loader;
mod transform;

use anyhow::Result;
use glam::{IVec2, Vec3};
use image::RgbaImage;
use minifb::{Key, Window, WindowOptions};

use color::Color;
use framebuffer::Framebuffer;
use obj_loader::load_obj;
use triangle::draw_triangle_fill;
use transform::{compute_center_scale, to_screen};

const SCREEN_W: usize = 800;
const SCREEN_H: usize = 600;

fn save_png_simple(path: &str, fb: &Framebuffer) -> Result<()> {
    // Convierte el u32 RGBA de fb a bytes RGBA y guarda como PNG
    let mut bytes = Vec::<u8>::with_capacity((fb.width * fb.height * 4) as usize);
    for &px in fb.data.iter() {
        bytes.extend_from_slice(&px.to_le_bytes()); // [R,G,B,A]
    }
    let img = RgbaImage::from_raw(fb.width, fb.height, bytes)
        .ok_or_else(|| anyhow::anyhow!("Tamaño inválido para imagen"))?;
    img.save(path)?;
    Ok(())
}

fn main() -> Result<()> {
    // 1) Ventana
    let mut window = Window::new(
        "Software Renderer (Rust, minifb)",
        SCREEN_W,
        SCREEN_H,
        WindowOptions::default(),
    )?;
    window.limit_update_rate(Some(std::time::Duration::from_micros(16_667))); // ~60 FPS

    // 2) Framebuffer
    let mut fb = Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32);
    let bg = Color::rgb(10, 10, 16);
    let tri_color = Color::rgb(255, 215, 0);

    // 3) Cargar OBJ y preparar transformaciones
    let mesh = load_obj("models/creeper.obj")?;
    let (center, scale) = compute_center_scale(&mesh.vertices, SCREEN_W as i32, SCREEN_H as i32);

    // Precomputar posiciones en pantalla
    let mut verts_screen = Vec::<IVec2>::with_capacity(mesh.vertices.len());
    for v in &mesh.vertices {
        let vc: Vec3 = (*v - center) * scale;
        verts_screen.push(to_screen(vc, SCREEN_W as i32, SCREEN_H as i32));
    }

    // 4) Loop
    let mut saved_once = false;
    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Render
        fb.clear(bg);
        for f in &mesh.faces {
            let p0 = verts_screen[f.x as usize];
            let p1 = verts_screen[f.y as usize];
            let p2 = verts_screen[f.z as usize];
            draw_triangle_fill(&mut fb, p0, p1, p2, tri_color);
        }

        // Convertir RGBA u32 → 0x00RRGGBB que espera minifb
        let mut buf_minifb = vec![0u32; fb.data.len()];
        for (i, &px) in fb.data.iter().enumerate() {
            let [r, g, b, _a] = px.to_le_bytes();
            buf_minifb[i] = ((r as u32) << 16) | ((g as u32) << 8) | (b as u32); // 0x00RRGGBB
        }

        window.update_with_buffer(&buf_minifb, SCREEN_W, SCREEN_H)?;

        // Guardar PNG una sola vez
        if !saved_once {
            std::fs::create_dir_all("output").ok();
            if let Err(e) = save_png_simple("output/render.png", &fb) {
                eprintln!("Error guardando PNG: {e}");
            } else {
                println!("Guardado: output/render.png");
            }
            saved_once = true;
        }
    }

    Ok(())
}
