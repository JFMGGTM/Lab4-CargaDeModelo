use glam::{Vec3, IVec3};
use anyhow::{Result, bail};

pub struct ObjMesh {
    pub vertices: Vec<Vec3>,
    pub faces:    Vec<IVec3>, // índices 0-based
}

pub fn load_obj(path: &str) -> Result<ObjMesh> {
    let content = std::fs::read_to_string(path)?;
    let mut v = Vec::<Vec3>::new();
    let mut f = Vec::<IVec3>::new();

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let mut it = line.split_whitespace();
        match it.next() {
            Some("v") => {
                let x: f32 = it.next().ok_or_else(|| anyhow::anyhow!("v x"))?.parse()?;
                let y: f32 = it.next().ok_or_else(|| anyhow::anyhow!("v y"))?.parse()?;
                let z: f32 = it.next().ok_or_else(|| anyhow::anyhow!("v z"))?.parse()?;
                v.push(Vec3::new(x, y, z));
            }
            Some("f") => {
                let tokens: Vec<&str> = it.collect();
                if tokens.len() < 3 { continue; }

                // Parse "i", "i/j", "i/j/k" → usamos solo índice de posición
                let mut idx: Vec<i32> = Vec::with_capacity(tokens.len());
                for t in tokens {
                    let first = t.split('/').next().unwrap();
                    let i: i32 = first.parse()?;
                    idx.push(i - 1); // OBJ es 1-based → 0-based
                }

                // Triangulación en fan si hay más de 3 vértices
                for k in 1..(idx.len() - 1) {
                    f.push(IVec3::new(idx[0], idx[k], idx[k + 1]));
                }
            }
            _ => {}
        }
    }

    if v.is_empty() || f.is_empty() {
        bail!("OBJ vacío o sin caras válidas");
    }

    Ok(ObjMesh { vertices: v, faces: f })
}
