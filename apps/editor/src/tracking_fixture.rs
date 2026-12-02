//! Original mathematical footage with exact corner truth; no third-party imagery.
use anyhow::Result;
use kurbo::Point;
use scene_core::*;
pub const SIZE: [f64; 2] = [112., 72.];
pub const CENTER: [f64; 2] = [145., 110.];
pub fn corners(frame: u32, planar: bool) -> [[f64; 2]; 4] {
    let t = frame as f64;
    let angle = t * 0.012;
    let scale = 1. + t * 0.005;
    let mut c = [[-56., -36.], [56., -36.], [56., 36.], [-56., 36.]];
    for p in &mut c {
        let (x, y) = (p[0], p[1]);
        let z = if planar {
            1. + t * 0.000045 * x + t * 0.00003 * y
        } else {
            1.
        };
        p[0] = 145. + t * 0.8 + scale * (x * angle.cos() - y * angle.sin()) / z;
        p[1] = 110. + t * 0.25 + scale * (x * angle.sin() + y * angle.cos()) / z;
    }
    c
}
pub fn frame(frame: u32, planar: bool, occluded: bool) -> Result<vello_cpu::Pixmap> {
    let map = ProjectiveMap::new(corners(frame, planar))?;
    let mut p = vello_cpu::Pixmap::new(360, 240);
    for y in 0..240 {
        for x in 0..360 {
            let uv = map.unproject(Point::new(x as f64, y as f64))?;
            let (u, v) = (uv.x * 112., uv.y * 72.);
            let mut color = if x % 40 == 0 || y % 40 == 0 {
                [195, 211, 208, 255]
            } else {
                [230, 238, 230, 255]
            };
            if (-0.15..1.15).contains(&uv.x) && (-0.25..1.25).contains(&uv.y) {
                let f = if occluded {
                    126.
                } else {
                    128. + 30. * (u * 0.23).sin()
                        + 26. * (v * 0.29).sin()
                        + 30. * ((u + v) * 0.31).sin()
                        + 22. * (u * 0.37 - v * 0.19).cos()
                };
                let gray = f.clamp(0., 255.) as u8;
                color = [
                    gray,
                    (gray as f64 * 0.78 + 20.) as u8,
                    (gray as f64 * 0.5 + 20.) as u8,
                    255,
                ];
            }
            p.data_as_u8_slice_mut()[((y * 360 + x) * 4) as usize..][..4].copy_from_slice(&color);
        }
    }
    Ok(p)
}
#[cfg(test)]
pub fn document(planar: bool, occlusion: bool) -> Result<(Document, Id)> {
    let mut d = Document::new("Surface study", 720, 480)?;
    let parent = d.root.id;
    let frames = (0..36)
        .map(|n| {
            frame(n, planar, occlusion && (16..19).contains(&n))?
                .into_png()
                .map_err(Into::into)
        })
        .collect::<Result<Vec<_>>>()?;
    History::default().execute(
        &mut d,
        "Reference",
        TrackingEdit::Import {
            parent,
            start: 0,
            video: DecodedVideo {
                name: "Original surface footage".into(),
                width: 360,
                height: 240,
                fps_num: 24,
                fps_den: 1,
                frames,
            },
        }
        .into(),
    )?;
    let video = *d.tracking.videos.keys().next().unwrap();
    Ok((d, video))
}
