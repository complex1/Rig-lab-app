//! Geometry-only OBJ review. No external file references or material execution.
use anyhow::{Context, Result, bail, ensure};
use scene_core::*;
use std::{io::Read, path::Path};
#[derive(Clone)]
pub struct ObjReview {
    pub mesh: Geometry3D,
    pub original: Asset,
    pub notes: Vec<String>,
    pub bounds: [Vec3; 2],
    pub fit: f64,
    pub flip_y: bool,
}
pub fn parse(name: &str, bytes: &[u8], flip_y: bool, fit: f64) -> Result<ObjReview> {
    ensure!(bytes.len() <= 2 * 1024 * 1024, "OBJ input exceeds 2 MiB");
    ensure!(
        fit.is_finite() && (1. ..=2000.).contains(&fit),
        "Fit size must be 1–2000 units"
    );
    let text = std::str::from_utf8(bytes).context("OBJ must be UTF-8 text")?;
    let mut vertices = Vec::<Vec3>::new();
    let mut triangles = Vec::new();
    let mut normals = 0;
    let mut uv = 0;
    let mut groups = 0;
    for (line_no, line) in text.lines().enumerate() {
        ensure!(
            line_no < 100000 && line.len() <= 8192,
            "OBJ text exceeds line/count limits"
        );
        let mut words = line.split('#').next().unwrap_or("").split_whitespace();
        let Some(kind) = words.next() else {
            continue;
        };
        let values = words.collect::<Vec<_>>();
        match kind {
            "v" => {
                ensure!(
                    values.len() == 3,
                    "OBJ v needs exactly X Y Z (line {})",
                    line_no + 1
                );
                let p: Vec3 = [values[0].parse()?, values[1].parse()?, values[2].parse()?];
                ensure!(
                    p.iter().all(|v| v.is_finite() && v.abs() <= 1e6),
                    "Invalid OBJ vertex"
                );
                vertices.push(p);
                ensure!(vertices.len() <= 4096, "OBJ exceeds 4096 vertices");
            }
            "f" => {
                ensure!(
                    (3..=4).contains(&values.len()),
                    "OBJ supports triangles and convex quads; triangulate larger polygons first"
                );
                let mut face = Vec::new();
                for value in values {
                    let parts = value.split('/').collect::<Vec<_>>();
                    ensure!(
                        parts.len() <= 3 && !parts[0].is_empty(),
                        "Invalid OBJ face token"
                    );
                    let resolve = |s: &str, count: usize| -> Result<usize> {
                        let n: i64 = s.parse()?;
                        let i = if n < 0 { count as i64 + n } else { n - 1 };
                        ensure!(
                            n != 0 && i >= 0 && (i as usize) < count,
                            "OBJ face index is out of bounds"
                        );
                        Ok(i as usize)
                    };
                    let index = resolve(parts[0], vertices.len())?;
                    if parts.len() > 1 && !parts[1].is_empty() {
                        resolve(parts[1], uv)?;
                    }
                    if parts.len() > 2 && !parts[2].is_empty() {
                        resolve(parts[2], normals)?;
                    }
                    face.push(index as u32);
                }
                if face.len() == 4 {
                    let p = face
                        .iter()
                        .map(|i| vertices[*i as usize])
                        .collect::<Vec<_>>();
                    let normal = cross3(sub3(p[1], p[0]), sub3(p[2], p[0]));
                    let length = normal.iter().map(|v| v * v).sum::<f64>().sqrt();
                    ensure!(length > 1e-8, "Collapsed OBJ quad");
                    let dot = |v: Vec3| (0..3).map(|i| v[i] * normal[i]).sum::<f64>();
                    ensure!(
                        dot(sub3(p[3], p[0])).abs() / length < 1e-4,
                        "OBJ quad must be planar; triangulate it first"
                    );
                    for i in 0..4 {
                        ensure!(
                            dot(cross3(
                                sub3(p[(i + 1) % 4], p[i]),
                                sub3(p[(i + 2) % 4], p[(i + 1) % 4])
                            )) > 1e-10,
                            "OBJ quad must be convex and consistently wound"
                        );
                    }
                }
                for i in 1..face.len() - 1 {
                    let mut t = [face[0], face[i], face[i + 1]];
                    if flip_y {
                        t.swap(1, 2);
                    }
                    triangles.push(t);
                }
                ensure!(triangles.len() <= 8192, "OBJ exceeds 8192 triangles");
            }
            "vn" => {
                ensure!(values.len() == 3, "OBJ normal needs three numbers");
                for v in values {
                    ensure!(v.parse::<f64>()?.is_finite(), "Invalid OBJ normal");
                }
                normals += 1;
            }
            "vt" => {
                ensure!(
                    (1..=3).contains(&values.len()),
                    "Invalid OBJ texture coordinate"
                );
                for v in values {
                    ensure!(
                        v.parse::<f64>()?.is_finite(),
                        "Invalid OBJ texture coordinate"
                    );
                }
                uv += 1;
            }
            "o" | "g" => groups += 1,
            "s" => {
                ensure!(values.len() == 1, "Invalid OBJ smoothing record");
            }
            "mtllib" | "usemtl" => bail!(
                "OBJ material/texture libraries are not supported. Export geometry only and choose a solid material in Rig Lab."
            ),
            _ => bail!(
                "Unsupported OBJ record '{kind}' at line {}; use polygon geometry only",
                line_no + 1
            ),
        }
    }
    ensure!(
        !vertices.is_empty() && !triangles.is_empty(),
        "OBJ contains no polygon geometry"
    );
    let mut bounds = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    for p in &vertices {
        for (i, v) in p.iter().enumerate() {
            bounds[0][i] = bounds[0][i].min(*v);
            bounds[1][i] = bounds[1][i].max(*v);
        }
    }
    let size = (0..3)
        .map(|i| bounds[1][i] - bounds[0][i])
        .fold(0_f64, f64::max);
    ensure!(size > 1e-8, "OBJ bounds are collapsed");
    let center: Vec3 = std::array::from_fn(|i| (bounds[0][i] + bounds[1][i]) / 2.);
    for p in &mut vertices {
        for i in 0..3 {
            p[i] = (p[i] - center[i]) * fit / size;
        }
        if flip_y {
            p[1] = -p[1];
        }
    }
    let mesh = Geometry3D {
        name: name.into(),
        vertices,
        triangles,
        color: [0.1, 0.61, 0.55, 1.],
        double_sided: false,
    };
    mesh.validate()?;
    let mut notes = vec![
        "Centered and uniformly fitted to the requested longest side.".into(),
        format!(
            "{} object/group records merged into one geometry object.",
            groups
        ),
    ];
    if normals > 0 {
        notes.push(
            "Authored normals are validated; rendering uses calculated flat face normals.".into(),
        );
    }
    if uv > 0 {
        notes.push("UV indices are validated; UVs/textures are not retained by this geometry-only importer.".into());
    }
    Ok(ObjReview {
        mesh,
        original: Asset {
            name: name.into(),
            bytes: bytes.to_vec(),
        },
        notes,
        bounds,
        fit,
        flip_y,
    })
}
pub fn read(path: &Path, flip_y: bool, fit: f64) -> Result<ObjReview> {
    let file = std::fs::File::open(path)?;
    ensure!(file.metadata()?.is_file(), "Choose a local OBJ file");
    let mut bytes = Vec::new();
    file.take(2 * 1024 * 1024 + 1).read_to_end(&mut bytes)?;
    parse(
        path.file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Geometry.obj"),
        &bytes,
        flip_y,
        fit,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negative_indices_quads_axis_conversion_and_original_bytes_are_reviewed() {
        let b = b"o tile\nv 0 0 0\nv 2 0 0\nv 2 1 0\nv 0 1 0\nf -4 -3 -2 -1\n";
        let r = parse("tile.obj", b, true, 200.).unwrap();
        assert_eq!(r.mesh.triangles, vec![[0, 2, 1], [0, 3, 2]]);
        assert_eq!(r.mesh.vertices[0], [-100., 50., 0.]);
        assert_eq!(r.original.bytes, b);
        assert_eq!(r.bounds, [[0., 0., 0.], [2., 1., 0.]]);
    }
    #[test]
    fn material_references_bad_topology_nonfinite_indices_and_limits_are_rejected() {
        for b in [
            "mtllib secret.mtl\n",
            "v NaN 0 0\n",
            "v 0 0 0\nf 0 1 2\n",
            "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 5\n",
            "v 0 0 0\nv 1 1 0\nv 0 1 0\nv 1 0 0\nf 1 2 3 4\n",
        ] {
            assert!(parse("bad.obj", b.as_bytes(), true, 100.).is_err());
        }
        assert!(parse("huge.obj", &vec![b' '; 2 * 1024 * 1024 + 1], true, 100.).is_err());
    }
}
