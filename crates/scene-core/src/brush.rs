//! A bounded pressure stroke expands to ordinary, consistently wound filled contours.
use crate::{Curve, CurveCommand, point};
use anyhow::{Result, ensure};
#[derive(Clone, Copy, Debug)]
pub struct InkSample {
    pub position: [f64; 2],
    pub pressure: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InkStyle {
    pub diameter: f64,
    pub minimum: f64,
    pub response: f64,
    pub taper_start: f64,
    pub taper_end: f64,
    pub smoothing: f64,
}
impl Default for InkStyle {
    fn default() -> Self {
        Self {
            diameter: 12.,
            minimum: 0.1,
            response: 1.,
            taper_start: 0.,
            taper_end: 0.,
            smoothing: 0.35,
        }
    }
}
impl InkStyle {
    pub fn validate(self) -> Result<()> {
        ensure!(
            self.diameter.is_finite() && (0.1..=200.).contains(&self.diameter),
            "Brush diameter must be 0.1–200 px"
        );
        ensure!(
            self.minimum.is_finite() && (0.01..=1.).contains(&self.minimum),
            "Minimum pressure width must be 1–100%"
        );
        ensure!(
            self.response.is_finite() && (0.25..=4.).contains(&self.response),
            "Pressure response must be 0.25–4"
        );
        ensure!(
            [self.taper_start, self.taper_end, self.smoothing]
                .into_iter()
                .all(|v| v.is_finite() && (0. ..=1.).contains(&v)),
            "Taper and smoothing must be 0–100%"
        );
        Ok(())
    }
    pub fn radius(self, pressure: f64, distance: f64, total: f64) -> f64 {
        let smooth = |v: f64| {
            let t = v.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let start = if self.taper_start > 0. && total > 0. {
            smooth(distance / (total * self.taper_start))
        } else {
            1.
        };
        let end = if self.taper_end > 0. && total > 0. {
            smooth((total - distance) / (total * self.taper_end))
        } else {
            1.
        };
        self.diameter
            * 0.5
            * (self.minimum + (1. - self.minimum) * pressure.powf(self.response))
            * (start * end).max(0.01)
    }
}
fn circle(out: &mut Vec<CurveCommand>, p: [f64; 2], r: f64) {
    let [x, y] = p;
    let k = r * 0.5522847498307936;
    out.extend([
        CurveCommand::Move([x + r, y]),
        CurveCommand::Cubic([x + r, y + k], [x + k, y + r], [x, y + r]),
        CurveCommand::Cubic([x - k, y + r], [x - r, y + k], [x - r, y]),
        CurveCommand::Cubic([x - r, y - k], [x - k, y - r], [x, y - r]),
        CurveCommand::Cubic([x + k, y - r], [x + r, y - k], [x + r, y]),
        CurveCommand::Close,
    ]);
}
pub fn ink_curve(samples: &[InkSample], style: InkStyle) -> Result<Curve> {
    style.validate()?;
    ensure!(
        !samples.is_empty() && samples.len() <= 1024,
        "A brush stroke needs 1–1024 samples"
    );
    ensure!(
        samples.iter().all(
            |s| s.position.iter().all(|v| v.is_finite() && v.abs() <= 1e7)
                && s.pressure.is_finite()
                && (0. ..=1.).contains(&s.pressure)
        ),
        "Invalid brush position or pressure"
    );
    let mut filtered = samples.to_vec();
    for i in 1..samples.len().saturating_sub(1) {
        for axis in 0..2 {
            filtered[i].position[axis] = samples[i].position[axis] * (1. - style.smoothing)
                + (samples[i - 1].position[axis]
                    + 2. * samples[i].position[axis]
                    + samples[i + 1].position[axis])
                    * 0.25
                    * style.smoothing;
        }
    }
    let mut lengths = vec![0.];
    for pair in filtered.windows(2) {
        lengths.push(
            lengths.last().unwrap() + (point(pair[1].position) - point(pair[0].position)).hypot(),
        );
    }
    let total = *lengths.last().unwrap();
    let radii = filtered
        .iter()
        .zip(&lengths)
        .map(|(s, d)| style.radius(s.pressure, *d, total))
        .collect::<Vec<_>>();
    let mut out = Vec::with_capacity(filtered.len() * 11);
    for (i, s) in filtered.iter().enumerate() {
        circle(&mut out, s.position, radii[i]);
        if i == 0 {
            continue;
        }
        let a = point(filtered[i - 1].position);
        let b = point(s.position);
        let v = b - a;
        let len = v.hypot();
        if len < 1e-8 {
            continue;
        }
        let normal = crate::kurbo::Vec2::new(-v.y / len, v.x / len);
        let p = [
            a + normal * radii[i - 1],
            a - normal * radii[i - 1],
            b - normal * radii[i],
            b + normal * radii[i],
        ];
        out.push(CurveCommand::Move([p[0].x, p[0].y]));
        out.extend(p[1..].iter().map(|p| CurveCommand::Line([p.x, p.y])));
        out.push(CurveCommand::Close);
    }
    Ok(Curve(out))
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::kurbo::Shape;
    #[test]
    fn pressure_taper_and_round_caps_have_measurable_geometry() {
        let samples = [
            InkSample {
                position: [0., 0.],
                pressure: 1.,
            },
            InkSample {
                position: [50., 0.],
                pressure: 0.25,
            },
            InkSample {
                position: [100., 0.],
                pressure: 1.,
            },
        ];
        let style = InkStyle {
            diameter: 20.,
            minimum: 0.01,
            smoothing: 0.,
            ..Default::default()
        };
        let curve = ink_curve(&samples, style).unwrap();
        let p = curve.path();
        assert_eq!(p.winding(point([50., 6.])), 0);
        assert_ne!(p.winding(point([0., 8.])), 0);
        assert!(p.bounding_box().x0 <= -9.99);
        let tapered = InkStyle {
            taper_start: 0.3,
            taper_end: 0.3,
            ..style
        };
        assert!(tapered.radius(1., 0., 100.) < style.radius(1., 0., 100.) * 0.02);
        assert!(tapered.radius(1., 50., 100.) > 9.9);
    }
    #[test]
    fn dots_stationary_pressure_and_invalid_samples_are_bounded() {
        let p = InkSample {
            position: [4., 6.],
            pressure: 0.5,
        };
        ink_curve(&[p], InkStyle::default()).unwrap();
        ink_curve(&[p, InkSample { pressure: 1., ..p }], InkStyle::default()).unwrap();
        assert!(ink_curve(&[], InkStyle::default()).is_err());
        assert!(
            ink_curve(
                &[InkSample {
                    pressure: f64::NAN,
                    ..p
                }],
                InkStyle::default()
            )
            .is_err()
        );
        assert!(
            ink_curve(
                &[p],
                InkStyle {
                    diameter: 0.,
                    ..Default::default()
                }
            )
            .is_err()
        );
        assert!(ink_curve(&vec![p; 1025], InkStyle::default()).is_err());
    }
}
