//! Original bounded region tracker: pyramidal point alignment and robust 2D solves.
use crate::video_io::{AnalyzeOptions, Gray, gray};
use anyhow::{Context, Result, ensure};
use kurbo::Point;
use scene_core::*;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone)]
pub struct RegionOptions {
    pub analysis: AnalyzeOptions,
    pub model: TrackingModel,
    pub size: [f64; 2],
}
fn pixel(g: &Gray, p: [f64; 2]) -> Option<f64> {
    let [x, y] = p;
    if !x.is_finite()
        || !y.is_finite()
        || x < 0.
        || y < 0.
        || x >= (g.width - 1) as f64
        || y >= (g.height - 1) as f64
    {
        return None;
    }
    let (i, j) = (x.floor() as usize, y.floor() as usize);
    let (u, v) = (x - i as f64, y - j as f64);
    Some(
        (1. - v) * ((1. - u) * g.pixels[j * g.width + i] + u * g.pixels[j * g.width + i + 1])
            + v * ((1. - u) * g.pixels[(j + 1) * g.width + i]
                + u * g.pixels[(j + 1) * g.width + i + 1]),
    )
}
fn pyramid(g: Gray) -> Vec<Gray> {
    let mut result = vec![g];
    for _ in 0..2 {
        let g = result.last().unwrap();
        let (w, h) = (g.width / 2, g.height / 2);
        let mut p = vec![0.; w * h];
        for y in 0..h {
            for x in 0..w {
                // A separable binomial prefilter limits aliasing before decimation.
                let mut sum = 0.;
                let weights = [1., 2., 1.];
                for (j, wy) in weights.iter().enumerate() {
                    for (i, wx) in weights.iter().enumerate() {
                        let xx = (2 * x + i).saturating_sub(1).min(g.width - 1);
                        let yy = (2 * y + j).saturating_sub(1).min(g.height - 1);
                        sum += wx * wy * g.pixels[yy * g.width + xx];
                    }
                }
                p[y * w + x] = sum / 16.;
            }
        }
        result.push(Gray {
            width: w,
            height: h,
            pixels: p,
        });
    }
    result
}
fn ncc(a: &Gray, b: &Gray, p: [f64; 2], q: [f64; 2], r: i32) -> Option<f64> {
    let (mut sa, mut sb, mut aa, mut bb, mut ab, mut n) = (0., 0., 0., 0., 0., 0.);
    for y in -r..=r {
        for x in -r..=r {
            let a = pixel(a, [p[0] + x as f64, p[1] + y as f64])?;
            let b = pixel(b, [q[0] + x as f64, q[1] + y as f64])?;
            sa += a;
            sb += b;
            aa += a * a;
            bb += b * b;
            ab += a * b;
            n += 1.;
        }
    }
    let den = ((aa - sa * sa / n) * (bb - sb * sb / n)).max(0.).sqrt();
    (den > 1e-6).then(|| ((ab - sa * sb / n) / den).clamp(-1., 1.))
}
fn align(a: &[Gray], b: &[Gray], p: [f64; 2], guess: [f64; 2], search: f64) -> Option<[f64; 2]> {
    let mut q = guess;
    for level in (0..a.len()).rev() {
        let scale = (1u32 << level) as f64;
        let p = [p[0] / scale, p[1] / scale];
        let mut at = [q[0] / scale, q[1] / scale];
        for _ in 0..18 {
            let (mut xx, mut xy, mut yy, mut bx, mut by) = (0., 0., 0., 0., 0.);
            for dy in -4..=4 {
                for dx in -4..=4 {
                    let t = pixel(&a[level], [p[0] + dx as f64, p[1] + dy as f64])?;
                    let v = [at[0] + dx as f64, at[1] + dy as f64];
                    let value = pixel(&b[level], v)?;
                    let gx = (pixel(&b[level], [v[0] + 1., v[1]])?
                        - pixel(&b[level], [v[0] - 1., v[1]])?)
                        * 0.5;
                    let gy = (pixel(&b[level], [v[0], v[1] + 1.])?
                        - pixel(&b[level], [v[0], v[1] - 1.])?)
                        * 0.5;
                    let error = t - value;
                    xx += gx * gx;
                    xy += gx * gy;
                    yy += gy * gy;
                    bx += gx * error;
                    by += gy * error;
                }
            }
            let det = xx * yy - xy * xy;
            if det < 1e-5 {
                return None;
            }
            let delta = [(yy * bx - xy * by) / det, (xx * by - xy * bx) / det];
            if delta[0].abs() > 5. || delta[1].abs() > 5. {
                return None;
            }
            at[0] += delta[0];
            at[1] += delta[1];
            if delta[0] * delta[0] + delta[1] * delta[1] < 0.0004 {
                break;
            }
        }
        q = [at[0] * scale, at[1] * scale];
    }
    ((q[0] - guess[0]).hypot(q[1] - guess[1]) <= search).then_some(q)
}
fn features(g: &Gray, rect: [f64; 4]) -> Vec<[f64; 2]> {
    let [x0, y0, x1, y1] = rect;
    let mut candidates = Vec::new();
    for cy in 0..6 {
        for cx in 0..8 {
            let x = (x0 + (x1 - x0) * (cx as f64 + 0.5) / 8.).round() as i32;
            let y = (y0 + (y1 - y0) * (cy as f64 + 0.5) / 6.).round() as i32;
            let mut best = (0., [x as f64, y as f64]);
            for dy in -2..=2 {
                for dx in -2..=2 {
                    let p = [(x + dx) as f64, (y + dy) as f64];
                    let mut m = [0.; 3];
                    let mut valid = true;
                    for j in -2..=2 {
                        for i in -2..=2 {
                            let q = [p[0] + i as f64, p[1] + j as f64];
                            let Some((gx, gy)) = pixel(g, [q[0] + 1., q[1]])
                                .zip(pixel(g, [q[0] - 1., q[1]]))
                                .zip(pixel(g, [q[0], q[1] + 1.]).zip(pixel(g, [q[0], q[1] - 1.])))
                                .map(|((a, b), (c, d))| ((a - b) * 0.5, (c - d) * 0.5))
                            else {
                                valid = false;
                                continue;
                            };
                            m[0] += gx * gx;
                            m[1] += gx * gy;
                            m[2] += gy * gy;
                        }
                    }
                    let score =
                        (m[0] + m[2] - ((m[0] - m[2]).powi(2) + 4. * m[1] * m[1]).sqrt()) * 0.5;
                    if valid && score > best.0 {
                        best = (score, p);
                    }
                }
            }
            if best.0 > 80. {
                candidates.push(best.1);
            }
        }
    }
    candidates
}
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for i in 0..n {
        let k = (i..n).max_by(|&j, &k| a[j][i].abs().total_cmp(&a[k][i].abs()))?;
        if a[k][i].abs() < 1e-10 {
            return None;
        }
        a.swap(i, k);
        b.swap(i, k);
        let v = a[i][i];
        for value in a[i].iter_mut().skip(i) {
            *value /= v;
        }
        b[i] /= v;
        let pivot = a[i].clone();
        for k in 0..n {
            if k != i {
                let v = a[k][i];
                for (value, pivot) in a[k].iter_mut().zip(&pivot).skip(i) {
                    *value -= v * pivot;
                }
                b[k] -= v * b[i];
            }
        }
    }
    b.iter().all(|v| v.is_finite()).then_some(b)
}
fn project(h: [f64; 9], p: [f64; 2]) -> Option<[f64; 2]> {
    let w = h[6] * p[0] + h[7] * p[1] + h[8];
    if w.abs() < 1e-8 {
        return None;
    }
    let p = [
        (h[0] * p[0] + h[1] * p[1] + h[2]) / w,
        (h[3] * p[0] + h[4] * p[1] + h[5]) / w,
    ];
    p.iter().all(|v| v.is_finite()).then_some(p)
}
fn fit(points: &[([f64; 2], [f64; 2])], model: TrackingModel) -> Option<[f64; 9]> {
    let n = if model == TrackingModel::Similarity {
        4
    } else {
        8
    };
    if points.len() < n / 2 {
        return None;
    }
    // Normalize coordinates to avoid ill-conditioned pixel-space normal equations.
    let mean = |side: bool| {
        let mut p = [0.; 2];
        for (a, b) in points {
            let q = if side { b } else { a };
            p[0] += q[0];
            p[1] += q[1];
        }
        p.map(|v| v / points.len() as f64)
    };
    let a = mean(false);
    let b = mean(true);
    let scale = (points
        .iter()
        .map(|(p, _)| (p[0] - a[0]).powi(2) + (p[1] - a[1]).powi(2))
        .sum::<f64>()
        / points.len() as f64)
        .sqrt()
        .max(1.);
    let mut normal = vec![vec![0.; n]; n];
    let mut rhs = vec![0.; n];
    for (p, q) in points {
        let (x, y, u, v) = (
            (p[0] - a[0]) / scale,
            (p[1] - a[1]) / scale,
            (q[0] - b[0]) / scale,
            (q[1] - b[1]) / scale,
        );
        let rows = if n == 4 {
            vec![(vec![x, -y, 1., 0.], u), (vec![y, x, 0., 1.], v)]
        } else {
            vec![
                (vec![x, y, 1., 0., 0., 0., -u * x, -u * y], u),
                (vec![0., 0., 0., x, y, 1., -v * x, -v * y], v),
            ]
        };
        for (row, z) in rows {
            for i in 0..n {
                rhs[i] += row[i] * z;
                for j in 0..n {
                    normal[i][j] += row[i] * row[j];
                }
            }
        }
    }
    let z = solve(normal, rhs)?;
    let h = if n == 4 {
        [z[0], -z[1], z[2], z[1], z[0], z[3], 0., 0., 1.]
    } else {
        [z[0], z[1], z[2], z[3], z[4], z[5], z[6], z[7], 1.]
    };
    let g = h[6] / scale;
    let hh = h[7] / scale;
    let w = 1. - g * a[0] - hh * a[1];
    Some([
        h[0] + b[0] * g,
        h[1] + b[0] * hh,
        scale * h[2] - h[0] * a[0] - h[1] * a[1] + b[0] * w,
        h[3] + b[1] * g,
        h[4] + b[1] * hh,
        scale * h[5] - h[3] * a[0] - h[4] * a[1] + b[1] * w,
        g,
        hh,
        w,
    ])
}
fn robust(points: &[([f64; 2], [f64; 2])], model: TrackingModel) -> Option<([f64; 9], usize, f64)> {
    let count = if model == TrackingModel::Similarity {
        2
    } else {
        4
    };
    if points.len() < count + 2 {
        return None;
    }
    let mut best = Vec::new();
    let mut random = 0x9e3779b97f4a7c15u64;
    for _ in 0..128 {
        let mut indices = Vec::new();
        while indices.len() < count {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            let i = (random as usize) % points.len();
            if !indices.contains(&i) {
                indices.push(i);
            }
        }
        let subset = indices.iter().map(|i| points[*i]).collect::<Vec<_>>();
        if let Some(h) = fit(&subset, model) {
            let inliers = points
                .iter()
                .filter(|(p, q)| {
                    project(h, *p).is_some_and(|r| (r[0] - q[0]).hypot(r[1] - q[1]) < 1.5)
                })
                .copied()
                .collect::<Vec<_>>();
            if inliers.len() > best.len() {
                best = inliers;
            }
        }
    }
    if best.len() < count + 2 {
        return None;
    }
    let h = fit(&best, model)?;
    let square_error = best.iter().try_fold(0., |sum, (p, q)| {
        let r = project(h, *p)?;
        Some(sum + (r[0] - q[0]).powi(2) + (r[1] - q[1]).powi(2))
    })?;
    let rms = (square_error / best.len() as f64).sqrt();
    Some((h, best.len(), rms))
}
fn region_score(seed: &Gray, image: &Gray, region: &TrackingRegion, corners: [[f64; 2]; 4]) -> f64 {
    let Ok(source) = ProjectiveMap::new(region.corners) else {
        return -1.;
    };
    let Ok(current) = ProjectiveMap::new(corners) else {
        return -1.;
    };
    let (mut sa, mut sb, mut aa, mut bb, mut ab, mut n) = (0., 0., 0., 0., 0., 0.);
    for j in 1..24 {
        for i in 1..32 {
            let uv = Point::new(i as f64 / 32., j as f64 / 24.);
            let (Ok(p), Ok(q)) = (source.project(uv), current.project(uv)) else {
                continue;
            };
            let Some((a, b)) = pixel(seed, [p.x, p.y]).zip(pixel(image, [q.x, q.y])) else {
                continue;
            };
            sa += a;
            sb += b;
            aa += a * a;
            bb += b * b;
            ab += a * b;
            n += 1.;
        }
    }
    let norm = ((aa - sa * sa / n) * (bb - sb * sb / n)).max(0.).sqrt();
    if n < 100. || norm < 1e-6 {
        -1.
    } else {
        ((ab - sa * sb / n) / norm).clamp(-1., 1.)
    }
}
pub fn analyze(
    doc: &Document,
    o: &RegionOptions,
    cancel: &AtomicBool,
    mut progress: impl FnMut(String),
) -> Result<TrackingDraft> {
    let a = &o.analysis;
    let started = std::time::Instant::now();
    ensure!(!cancel.load(Ordering::Relaxed), "Tracking cancelled");
    let v = doc
        .tracking
        .videos
        .get(&a.video)
        .context("Choose a reference")?;
    ensure!(
        a.start < a.end
            && a.end - a.start <= 240
            && (a.start..a.end).contains(&a.seed_frame)
            && (4..=16).contains(&a.radius)
            && (2..=64).contains(&a.search),
        "Analyze 1–240 frames with a seed inside the range"
    );
    ensure!(
        o.size
            .iter()
            .all(|s| s.is_finite() && *s >= 32. && *s <= 1024.),
        "Choose a region at least 32 pixels across"
    );
    let [cx, cy] = a.seed;
    let [w, h] = o.size;
    let rect = [cx - w / 2., cy - h / 2., cx + w / 2., cy + h / 2.];
    ensure!(
        rect.iter().all(|v| v.is_finite())
            && rect[0] >= 20.
            && rect[1] >= 20.
            && rect[2] < (v.width as f64 - 20.)
            && rect[3] < (v.height as f64 - 20.),
        "Keep the region at least 20 pixels inside the reference"
    );
    let region = TrackingRegion {
        version: 1,
        model: o.model,
        corners: [
            [rect[0], rect[1]],
            [rect[2], rect[1]],
            [rect[2], rect[3]],
            [rect[0], rect[3]],
        ],
    };
    let image_at = |frame| -> Result<Vec<Gray>> {
        let index = v
            .frame_at(&doc.animation.shot, FrameTime::frame(frame))
            .context("Analysis range extends outside reference")?;
        Ok(pyramid(gray(&doc.assets[&v.frames[index]].bytes)?))
    };
    for frame in a.start..a.end {
        ensure!(
            v.frame_at(&doc.animation.shot, FrameTime::frame(frame))
                .is_some(),
            "Analysis range extends outside reference"
        );
    }
    let seed = image_at(a.seed_frame)?;
    let features = features(&seed[0], rect);
    ensure!(
        features.len() >= 12,
        "Region needs more textured details; enlarge it or choose a different region"
    );
    let cost = (a.end - a.start) as u64 * features.len() as u64 * 3 * 18 * 81 * 2;
    ensure!(
        cost <= 150_000_000,
        "Region tracking exceeds its work budget; shorten the analysis range"
    );
    let mut samples = std::collections::BTreeMap::new();
    samples.insert(
        a.seed_frame,
        TrackingSample {
            frame: a.seed_frame,
            position: a.seed,
            score: 1.,
            review: Review::Pending,
            corrected: false,
            transform: Some(TrackingTransform {
                corners: region.corners,
                signal: TrackingSignal::Tracked,
                features: features.len() as u16,
                inliers: features.len() as u16,
                residual: 0.,
            }),
        },
    );
    for forward in [false, true] {
        let frames: Vec<_> = if forward {
            (a.seed_frame + 1..a.end).collect()
        } else {
            (a.start..a.seed_frame).rev().collect()
        };
        let mut previous = seed.clone();
        let mut last_corners = region.corners;
        let mut positions = features.clone();
        for frame in frames {
            ensure!(!cancel.load(Ordering::Relaxed), "Tracking cancelled");
            ensure!(
                started.elapsed() < std::time::Duration::from_secs(120),
                "Region analysis exceeded 120 seconds; shorten the range"
            );
            let current = image_at(frame)?;
            let mut matches = Vec::new();
            for (i, p) in positions.iter().enumerate() {
                ensure!(!cancel.load(Ordering::Relaxed), "Tracking cancelled");
                let Some(q) = align(&previous, &current, *p, *p, a.search as f64) else {
                    continue;
                };
                let Some(back) = align(&current, &previous, q, *p, a.search as f64) else {
                    continue;
                };
                if (back[0] - p[0]).hypot(back[1] - p[1]) < 1.25
                    && ncc(&previous[0], &current[0], *p, q, 4).is_some_and(|s| s > 0.65)
                {
                    matches.push((features[i], q));
                }
            }
            let mut corners = last_corners;
            let mut inliers = 0;
            let mut residual = 0.;
            let mut score = -1.;
            let mut signal = TrackingSignal::Occluded;
            if let Some((model, n, rms)) = robust(&matches, o.model) {
                let mapped = region.corners.map(|p| project(model, p));
                if mapped.iter().all(Option::is_some) {
                    let candidate = mapped.map(Option::unwrap);
                    if ProjectiveMap::new(candidate).is_ok()
                        && candidate.iter().all(|p| {
                            p[0] >= 0.
                                && p[1] >= 0.
                                && p[0] < v.width as f64
                                && p[1] < v.height as f64
                        })
                    {
                        score = region_score(&seed[0], &current[0], &region, candidate);
                        inliers = n;
                        residual = rms;
                        if n >= 8 && n * 2 >= features.len() && score >= 0.72 {
                            signal = TrackingSignal::Tracked;
                            corners = candidate;
                        } else if n >= 6 && score >= 0.45 {
                            signal = TrackingSignal::Uncertain;
                            corners = candidate;
                        }
                    }
                }
            }
            // Only reliable solves advance templates; a short occlusion can recover from the last good image.
            if signal == TrackingSignal::Tracked {
                let src = ProjectiveMap::new(region.corners)?;
                let dst = ProjectiveMap::new(corners)?;
                positions = features
                    .iter()
                    .map(|p| -> Result<[f64; 2]> {
                        let p = dst.project(src.unproject(Point::new(p[0], p[1]))?)?;
                        Ok([p.x, p.y])
                    })
                    .collect::<Result<_>>()?;
                previous = current;
                last_corners = corners;
            }
            let p = ProjectiveMap::new(corners)?.project(Point::new(0.5, 0.5))?;
            samples.insert(
                frame,
                TrackingSample {
                    frame,
                    position: [p.x, p.y],
                    score,
                    review: Review::Pending,
                    corrected: false,
                    transform: Some(TrackingTransform {
                        corners,
                        signal,
                        features: features.len() as u16,
                        inliers: inliers as u16,
                        residual,
                    }),
                },
            );
            progress(format!(
                "Region tracking {}/{} · {:?}",
                samples.len(),
                a.end - a.start,
                signal
            ));
        }
    }
    Ok(TrackingDraft {
        id: 0,
        video: v.id,
        name: match o.model {
            TrackingModel::Similarity => "Position / rotation / scale",
            TrackingModel::Planar => "Planar surface",
        }
        .into(),
        signature: v.signature(&doc.animation.shot),
        seed_frame: a.seed_frame,
        seed: a.seed,
        radius: a.radius,
        search: a.search,
        samples: samples.into_values().collect(),
        target: None,
        preserve_offset: true,
        offset: [0., 0.],
        region: Some(region),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tracking_fixture as fixture;
    fn options(video: Id, model: TrackingModel) -> RegionOptions {
        RegionOptions {
            analysis: AnalyzeOptions {
                video,
                start: 0,
                end: 36,
                seed_frame: 0,
                seed: fixture::CENTER,
                radius: 8,
                search: 24,
            },
            model,
            size: fixture::SIZE,
        }
    }
    #[test]
    fn similarity_measures_rotation_and_scale_against_known_footage() {
        let (d, video) = fixture::document(false, false).unwrap();
        let before = d.clone();
        let draft = analyze(
            &d,
            &options(video, TrackingModel::Similarity),
            &AtomicBool::new(false),
            |_| {},
        )
        .unwrap();
        let mut maximum = 0_f64;
        for s in &draft.samples {
            let t = s.transform.as_ref().unwrap();
            let truth = fixture::corners(s.frame, false);
            let error = t
                .corners
                .iter()
                .zip(truth)
                .map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]))
                .fold(0_f64, f64::max);
            maximum = maximum.max(error);
            assert_eq!(
                t.signal,
                TrackingSignal::Tracked,
                "frame {} score {} err {}",
                s.frame,
                s.score,
                error
            );
            assert_eq!(s.review, Review::Pending);
        }
        eprintln!("similarity max corner error {maximum}");
        assert!(maximum < 1.5);
        assert_eq!(d, before);
    }
    #[test]
    fn planar_measures_projective_corners_and_flags_occlusion_then_recovers() {
        let (d, video) = fixture::document(true, true).unwrap();
        let draft = analyze(
            &d,
            &options(video, TrackingModel::Planar),
            &AtomicBool::new(false),
            |_| {},
        )
        .unwrap();
        let mut maximum = 0_f64;
        for s in &draft.samples {
            let t = s.transform.as_ref().unwrap();
            if (16..19).contains(&s.frame) {
                assert_ne!(t.signal, TrackingSignal::Tracked);
                assert!(!draft.can_accept(s));
                continue;
            }
            let truth = fixture::corners(s.frame, true);
            let error = t
                .corners
                .iter()
                .zip(truth)
                .map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]))
                .fold(0_f64, f64::max);
            maximum = maximum.max(error);
            assert_eq!(
                t.signal,
                TrackingSignal::Tracked,
                "frame {} score {} err {}",
                s.frame,
                s.score,
                error
            );
        }
        eprintln!("planar max corner error {maximum}");
        assert!(maximum < 2.);
    }
    #[test]
    fn robust_solve_rejects_outliers_and_degenerate_points() {
        for model in [TrackingModel::Similarity, TrackingModel::Planar] {
            let mut points = (0..24)
                .map(|i| {
                    let p = [(i % 6) as f64 * 20., (i / 6) as f64 * 18.];
                    (
                        p,
                        [p[0] * 1.1 - p[1] * 0.2 + 20., p[0] * 0.2 + p[1] * 1.1 + 15.],
                    )
                })
                .collect::<Vec<_>>();
            for (i, (_, p)) in points.iter_mut().enumerate().take(5) {
                *p = [i as f64 * 7., 200.];
            }
            let (h, n, rms) = robust(&points, model).unwrap();
            assert_eq!(n, 19);
            assert!(rms < 1e-6);
            let p = project(h, [30., 20.]).unwrap();
            assert!((p[0] - 49.).abs() < 1e-6 && (p[1] - 43.).abs() < 1e-6);
            assert!(fit(&[([1., 1.], [2., 2.]); 4], model).is_none());
        }
    }
    #[test]
    fn cancellation_and_invalid_region_leave_source_unchanged() {
        let (d, video) = fixture::document(false, false).unwrap();
        let before = d.clone();
        let mut o = options(video, TrackingModel::Planar);
        assert!(analyze(&d, &o, &AtomicBool::new(true), |_| {}).is_err());
        o.size = [f64::NAN, 40.];
        assert!(analyze(&d, &o, &AtomicBool::new(false), |_| {}).is_err());
        o.size = fixture::SIZE;
        o.analysis.seed = [5., 5.];
        assert!(analyze(&d, &o, &AtomicBool::new(false), |_| {}).is_err());
        assert_eq!(d, before);
    }
    #[test]
    fn a_middle_seed_tracks_both_directions_in_its_own_source_rectangle() {
        let (d, video) = fixture::document(true, false).unwrap();
        let seed_map = ProjectiveMap::new(fixture::corners(18, true)).unwrap();
        let center = seed_map.project(Point::new(0.5, 0.5)).unwrap();
        let mut o = options(video, TrackingModel::Planar);
        o.analysis.seed_frame = 18;
        o.analysis.seed = [center.x, center.y];
        o.size = [70., 44.];
        let draft = analyze(&d, &o, &AtomicBool::new(false), |_| {}).unwrap();
        let source = draft.region.as_ref().unwrap().corners;
        let mut maximum = 0_f64;
        for s in &draft.samples {
            let map = ProjectiveMap::new(fixture::corners(s.frame, true)).unwrap();
            assert_eq!(
                s.transform.as_ref().unwrap().signal,
                TrackingSignal::Tracked,
                "frame {}",
                s.frame
            );
            for (actual, original) in s.transform.as_ref().unwrap().corners.iter().zip(source) {
                let expected = map
                    .project(seed_map.unproject(point(original)).unwrap())
                    .unwrap();
                maximum = maximum.max((point(*actual) - expected).hypot());
            }
        }
        assert!(maximum < 2., "Middle-seed corner error {maximum}");
    }
}
