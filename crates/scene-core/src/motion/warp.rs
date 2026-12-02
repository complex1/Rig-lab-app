use super::*;
use kurbo::{BezPath, PathEl, Point, Vec2};
#[derive(Clone, Debug, PartialEq)]
pub struct ArcCurve {
    curve: [[f64; 2]; 4],
    lengths: Vec<f64>,
    pub length: f64,
}
impl ArcCurve {
    pub fn new(curve: [[f64; 2]; 4]) -> Result<Self> {
        ensure!(
            curve
                .iter()
                .flatten()
                .all(|v| v.is_finite() && v.abs() <= 1e6),
            "Invalid cubic control points"
        );
        let mut lengths = vec![0.];
        let mut last = point(curve[0]);
        let mut length = 0.;
        for i in 1..=128 {
            let p = cubic(&curve, i as f64 / 128.);
            length += (p - last).hypot();
            lengths.push(length);
            last = p;
        }
        ensure!(
            length > 0.01 && length.is_finite(),
            "Curve deformer has a collapsed centerline"
        );
        Ok(Self {
            curve,
            lengths,
            length,
        })
    }
    pub fn sample(&self, fraction: f64) -> (Point, Vec2) {
        let d = fraction.clamp(0., 1.) * self.length;
        let i = self.lengths.partition_point(|v| *v < d).clamp(1, 128);
        let a = self.lengths[i - 1];
        let b = self.lengths[i];
        let t = ((i - 1) as f64 + (d - a) / (b - a).max(1e-12)) / 128.;
        let mut p = cubic(&self.curve, t);
        let u = 1. - t;
        let v = (point(self.curve[1]) - point(self.curve[0])) * (3. * u * u)
            + (point(self.curve[2]) - point(self.curve[1])) * (6. * u * t)
            + (point(self.curve[3]) - point(self.curve[2])) * (3. * t * t);
        let tangent = if v.hypot() > 1e-9 {
            v / v.hypot()
        } else {
            let delta =
                cubic(&self.curve, (t + 0.001).min(1.)) - cubic(&self.curve, (t - 0.001).max(0.));
            if delta.hypot() > 1e-9 {
                delta / delta.hypot()
            } else {
                Vec2::new(1., 0.)
            }
        };
        p += tangent * ((fraction - fraction.clamp(0., 1.)) * self.length);
        (p, tangent)
    }
}
fn cubic(c: &[[f64; 2]; 4], t: f64) -> Point {
    let u = 1. - t;
    (point(c[0]).to_vec2() * u.powi(3)
        + point(c[1]).to_vec2() * (3. * u * u * t)
        + point(c[2]).to_vec2() * (3. * u * t * t)
        + point(c[3]).to_vec2() * t.powi(3))
    .to_point()
}
pub fn curve_sample(curve: &[[f64; 2]; 4], fraction: f64) -> Result<(Point, Vec2, f64)> {
    let arc = ArcCurve::new(*curve)?;
    let (p, v) = arc.sample(fraction);
    Ok((p, v, arc.length))
}
#[derive(Clone, Debug, PartialEq)]
pub struct CurveMap {
    pub source: Curver,
    arc: ArcCurve,
}
impl CurveMap {
    pub fn new(source: Curver) -> Result<Self> {
        let arc = ArcCurve::new(source.curve)?;
        Ok(Self { source, arc })
    }
    pub fn warp(&self, p: Point) -> Point {
        let a = point(self.source.rest[0]);
        let axis = point(self.source.rest[1]) - a;
        let length = axis.hypot();
        let direction = axis / length;
        let along = (p - a).dot(direction);
        let side = (p - a).dot(Vec2::new(-direction.y, direction.x));
        let fraction = if self.source.stretch {
            along / length
        } else {
            along / self.arc.length
        };
        let (q, tangent) = self.arc.sample(fraction);
        q + Vec2::new(-tangent.y, tangent.x) * (side * self.source.width)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectiveMap {
    pub corners: [[f64; 2]; 4],
    h: [f64; 9],
    inverse: [f64; 9],
}
impl ProjectiveMap {
    pub fn new(c: [[f64; 2]; 4]) -> Result<Self> {
        ensure!(
            c.iter().flatten().all(|v| v.is_finite() && v.abs() <= 1e6),
            "Invalid perspective corners"
        );
        for i in 0..4 {
            let a = point(c[(i + 1) % 4]) - point(c[i]);
            let b = point(c[(i + 2) % 4]) - point(c[(i + 1) % 4]);
            ensure!(
                a.cross(b) > 1e-4,
                "Perspective quad must be convex and keep its corner order"
            );
        }
        let [[x0, y0], [x1, y1], [x2, y2], [x3, y3]] = c;
        let (dx1, dx2, dx3) = (x1 - x2, x3 - x2, x0 - x1 + x2 - x3);
        let (dy1, dy2, dy3) = (y1 - y2, y3 - y2, y0 - y1 + y2 - y3);
        let (g, h) = if dx3.abs() + dy3.abs() < 1e-12 {
            (0., 0.)
        } else {
            let den = dx1 * dy2 - dx2 * dy1;
            ensure!(den.abs() > 1e-10, "Singular perspective quad");
            ((dx3 * dy2 - dx2 * dy3) / den, (dx1 * dy3 - dx3 * dy1) / den)
        };
        let h = [
            x1 - x0 + g * x1,
            x3 - x0 + h * x3,
            x0,
            y1 - y0 + g * y1,
            y3 - y0 + h * y3,
            y0,
            g,
            h,
            1.,
        ];
        let [a, b, c, d, e, f, g, h2, i] = h;
        let inverse = [
            e * i - f * h2,
            c * h2 - b * i,
            b * f - c * e,
            f * g - d * i,
            a * i - c * g,
            c * d - a * f,
            d * h2 - e * g,
            b * g - a * h2,
            a * e - b * d,
        ];
        let determinant = a * inverse[0] + b * inverse[3] + c * inverse[6];
        ensure!(determinant.abs() > 1e-10, "Singular perspective mapping");
        let inverse = inverse.map(|v| v / determinant);
        let map = Self {
            corners: [[x0, y0], [x1, y1], [x2, y2], [x3, y3]],
            h,
            inverse,
        };
        for p in [[0., 0.], [1., 0.], [1., 1.], [0., 1.]] {
            ensure!(
                map.h[6] * p[0] + map.h[7] * p[1] + 1. > 1e-8,
                "Perspective pole crosses its footprint"
            );
        }
        Ok(map)
    }
    pub fn project(&self, p: Point) -> Result<Point> {
        apply(self.h, p)
    }
    pub fn unproject(&self, p: Point) -> Result<Point> {
        apply(self.inverse, p)
    }
}
fn apply(m: [f64; 9], p: Point) -> Result<Point> {
    let w = m[6] * p.x + m[7] * p.y + m[8];
    ensure!(w.abs() > 1e-10, "Perspective sample is at infinity");
    let p = Point::new(
        (m[0] * p.x + m[1] * p.y + m[2]) / w,
        (m[3] * p.x + m[4] * p.y + m[5]) / w,
    );
    ensure!(
        p.x.is_finite() && p.y.is_finite(),
        "Invalid perspective sample"
    );
    Ok(p)
}
#[derive(Clone, Debug, PartialEq)]
pub struct QuadMap {
    pub source: QuadWarp,
    pub map: ProjectiveMap,
}
impl QuadMap {
    pub fn new(source: QuadWarp) -> Result<Self> {
        let map = ProjectiveMap::new(source.corners)?;
        Ok(Self { source, map })
    }
    pub fn warp(&self, p: Point) -> Result<Point> {
        let [x0, y0, x1, y1] = self.source.rect;
        let u = (p.x - x0) / (x1 - x0);
        let v = (p.y - y0) / (y1 - y0);
        if !(-1e-8..=1. + 1e-8).contains(&u) || !(-1e-8..=1. + 1e-8).contains(&v) {
            return Ok(p);
        }
        self.map.project(Point::new(u, v))
    }
}
pub fn flatten_contours(path: &BezPath) -> Vec<Vec<[f64; 2]>> {
    let mut contours = Vec::new();
    let mut contour = Vec::new();
    kurbo::flatten(path.iter(), 0.15, |e| match e {
        PathEl::MoveTo(p) => {
            if !contour.is_empty() {
                contours.push(std::mem::take(&mut contour));
            }
            contour.push([p.x, p.y]);
        }
        PathEl::LineTo(p) => contour.push([p.x, p.y]),
        PathEl::ClosePath if contour.len() >= 3 => {
            contours.push(std::mem::take(&mut contour));
        }
        _ => {}
    });
    if !contour.is_empty() {
        contours.push(contour);
    }
    contours
}
pub fn polyline_sample(path: &BezPath, progress: f64) -> Result<(Point, Vec2)> {
    let mut edges = Vec::new();
    let (mut current, mut first) = (Point::ZERO, Point::ZERO);
    let mut length = 0.;
    kurbo::flatten(path.iter(), 0.15, |e| match e {
        PathEl::MoveTo(p) => {
            current = p;
            first = p;
        }
        PathEl::LineTo(p) => {
            let d = (p - current).hypot();
            if d > 1e-10 {
                edges.push((length, d, current, p));
                length += d;
            }
            current = p;
        }
        PathEl::ClosePath => {
            let d = (first - current).hypot();
            if d > 1e-10 {
                edges.push((length, d, current, first));
                length += d;
            }
            current = first;
        }
        _ => {}
    });
    ensure!(length > 0.01, "Path follower needs a nonempty path");
    let distance = progress.clamp(0., 1.) * length;
    let (a, n, p, q) = edges
        .iter()
        .find(|(a, n, _, _)| distance <= a + n)
        .copied()
        .unwrap_or(*edges.last().unwrap());
    Ok((p.lerp(q, ((distance - a) / n).clamp(0., 1.)), (q - p) / n))
}
