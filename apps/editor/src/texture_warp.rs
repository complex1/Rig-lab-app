//! One premultiplied resampling path shared by CPU/GPU preview and export.
use anyhow::{Result, ensure};
use scene_core::kurbo::{Affine, Point, Rect, Vec2};
use scene_core::{Mesh, barycentric, point};
use vello_cpu::Pixmap;

pub fn raster(source: Pixmap, mesh: &Mesh) -> Result<(Pixmap, Rect, Affine)> {
    let mapping = mesh.texture.as_ref().expect("Raster mesh mapping");
    if mesh.texture_identity() {
        return Ok((
            source,
            Rect::new(0., 0., mapping.width as f64, mapping.height as f64),
            Affine::IDENTITY,
        ));
    }
    mesh.validate_texture_pose()?;
    let points: std::collections::BTreeMap<_, _> = mesh
        .vertices
        .iter()
        .map(|(id, v)| (*id, point(v.rest) + Vec2::new(v.offset[0], v.offset[1])))
        .collect();
    let bounds = points
        .values()
        .fold(None, |b: Option<Rect>, p| {
            Some(b.map_or(Rect::from_points(*p, *p), |b| b.union_pt(*p)))
        })
        .unwrap();
    let bounds = Rect::new(
        bounds.x0.floor(),
        bounds.y0.floor(),
        bounds.x1.ceil(),
        bounds.y1.ceil(),
    );
    ensure!(
        bounds.width() > 0.
            && bounds.height() > 0.
            && bounds.width() <= 4096.
            && bounds.height() <= 4096.
            && bounds.area() <= 4_194_304.,
        "Raster mesh output exceeds 4096 px per side / 4 megapixels; reduce displacement or source resolution"
    );
    let (w, h) = (bounds.width() as usize, bounds.height() as usize);
    let mut work = 0usize;
    let mut tiles = Vec::new();
    for face in &mesh.triangles {
        let tri = face.map(|id| points[&id]);
        let b = tri
            .iter()
            .fold(Rect::from_points(tri[0], tri[0]), |b, p| b.union_pt(*p));
        let [x0, y0, x1, y1] = [
            (b.x0 - bounds.x0).floor().max(0.) as usize,
            (b.y0 - bounds.y0).floor().max(0.) as usize,
            (b.x1 - bounds.x0).ceil().min(w as f64) as usize,
            (b.y1 - bounds.y0).ceil().min(h as f64) as usize,
        ];
        work = work.saturating_add((x1 - x0) * (y1 - y0) * 4);
        ensure!(
            work <= 134_217_728,
            "Raster mesh resampling exceeds 128 million subpixel candidates; simplify the mesh"
        );
        tiles.push((*face, tri, [x0, y0, x1, y1]));
    }
    let mut sums = vec![[0u16; 4]; w * h];
    let mut claimed = vec![0u8; w * h];
    let pixels = source.data_as_u8_slice();
    let sample = |uv: Point, ch: usize| {
        let sx = (uv.x * source.width() as f64 - 0.5).clamp(0., source.width() as f64 - 1.);
        let sy = (uv.y * source.height() as f64 - 0.5).clamp(0., source.height() as f64 - 1.);
        let (x, y) = (sx.floor() as usize, sy.floor() as usize);
        let (nx, ny) = (
            (x + 1).min(source.width() as usize - 1),
            (y + 1).min(source.height() as usize - 1),
        );
        let (tx, ty) = (sx - x as f64, sy - y as f64);
        let get = |x, y| pixels[(y * source.width() as usize + x) * 4 + ch] as f64;
        ((get(x, y) * (1. - tx) + get(nx, y) * tx) * (1. - ty)
            + (get(x, ny) * (1. - tx) + get(nx, ny) * tx) * ty)
            .round() as u16
    };
    let mut output = Pixmap::new(w as u16, h as u16);
    for (face, tri, [x0, y0, x1, y1]) in tiles {
        for y in y0..y1 {
            for x in x0..x1 {
                let index = y * w + x;
                if claimed[index] & 16 == 0
                    && let Some(weights) = barycentric(
                        Point::new(bounds.x0 + x as f64 + 0.5, bounds.y0 + y as f64 + 0.5),
                        tri,
                    )
                {
                    let uv = face
                        .iter()
                        .zip(weights)
                        .fold(Vec2::ZERO, |sum, (id, w)| {
                            sum + point(mapping.uv[id]).to_vec2() * w
                        })
                        .to_point();
                    for ch in 0..4 {
                        output.data_as_u8_slice_mut()[index * 4 + ch] = sample(uv, ch) as u8;
                    }
                    claimed[index] |= 16;
                }
                for (bit, (dx, dy)) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)]
                    .into_iter()
                    .enumerate()
                {
                    if claimed[index] & (1 << bit) != 0 {
                        continue;
                    }
                    let p = Point::new(bounds.x0 + x as f64 + dx, bounds.y0 + y as f64 + dy);
                    let Some(weights) = barycentric(p, tri) else {
                        continue;
                    };
                    let uv = face
                        .iter()
                        .zip(weights)
                        .fold(Vec2::ZERO, |sum, (id, w)| {
                            sum + point(mapping.uv[id]).to_vec2() * w
                        })
                        .to_point();
                    for (ch, sum) in sums[index].iter_mut().enumerate() {
                        *sum += sample(uv, ch);
                    }
                    claimed[index] |= 1 << bit;
                }
            }
        }
    }
    for (index, (dst, sum)) in output
        .data_as_u8_slice_mut()
        .chunks_exact_mut(4)
        .zip(sums)
        .enumerate()
    {
        if claimed[index] & 31 == 31 {
            continue;
        }
        for ch in 0..4 {
            dst[ch] = ((sum[ch] + 2) / 4).min(255) as u8;
        }
    }
    Ok((output, bounds, Affine::translate((bounds.x0, bounds.y0))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use scene_core::*;
    fn mesh() -> Mesh {
        let mut d = Document::new("Texture", 8, 8).unwrap();
        let root = d.root.id;
        let mut h = History::default();
        h.execute(
            &mut d,
            "Image",
            RasterEdit::New {
                parent: root,
                name: "Pixels".into(),
                width: 8,
                height: 8,
            }
            .into(),
        )
        .unwrap();
        let node = d.root.children().unwrap()[0].id;
        h.execute(
            &mut d,
            "Mesh",
            TextureMeshEdit::Create {
                node,
                columns: 3,
                rows: 3,
            }
            .into(),
        )
        .unwrap();
        d.controls.meshes.values().next().unwrap().clone()
    }
    fn pixels() -> Pixmap {
        let mut p = Pixmap::new(8, 8);
        for (i, p) in p.data_as_u8_slice_mut().chunks_exact_mut(4).enumerate() {
            let (x, y) = (i % 8, i / 8);
            p.copy_from_slice(&[(x * 16) as u8, (y * 16) as u8, 24, 128]);
        }
        p
    }
    #[test]
    fn identity_keeps_exact_premultiplied_pixels_and_source_retriangulation_is_invisible() {
        let m = mesh();
        let p = pixels();
        let bytes = p.data_as_u8_slice().to_vec();
        let (out, bounds, tx) = raster(p, &m).unwrap();
        assert_eq!(out.data_as_u8_slice(), bytes);
        assert_eq!(bounds, Rect::new(0., 0., 8., 8.));
        assert_eq!(tx, Affine::IDENTITY);
    }
    #[test]
    fn translated_triangles_have_no_internal_alpha_seams_and_inverse_agrees() {
        let mut m = mesh();
        for v in m.vertices.values_mut() {
            v.offset = [3., -2.];
        }
        let (out, bounds, tx) = raster(pixels(), &m).unwrap();
        assert_eq!(out.data_as_u8_slice(), pixels().data_as_u8_slice());
        assert_eq!(bounds, Rect::new(3., -2., 11., 6.));
        assert_eq!(tx, Affine::translate((3., -2.)));
        assert!(out.data_as_u8_slice().chunks_exact(4).all(|p| p[3] == 128));
        assert_eq!(
            m.texture_source(Point::new(7., 2.)).unwrap(),
            Point::new(4., 4.)
        );
    }
    #[test]
    fn interior_warp_changes_pixels_and_invalid_folds_or_surface_budgets_fail() {
        let mut m = mesh();
        let id = *m
            .vertices
            .iter()
            .find(|(_, v)| v.rest == [4., 4.])
            .unwrap()
            .0;
        m.vertices.get_mut(&id).unwrap().offset = [1., -1.];
        let out = raster(pixels(), &m).unwrap().0;
        assert_ne!(out.data_as_u8_slice(), pixels().data_as_u8_slice());
        assert!(out.data_as_u8_slice().chunks_exact(4).all(|p| p[3] == 128));
        m.vertices.get_mut(&id).unwrap().offset = [20., 0.];
        assert!(raster(pixels(), &m).is_err());
        let mut m = mesh();
        for v in m.vertices.values_mut() {
            v.offset = [v.rest[0] * 1000., v.rest[1] * 1000.];
        }
        assert!(raster(pixels(), &m).is_err());
    }
}
