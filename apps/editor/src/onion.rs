//! Editor-only ghost placement. These values never enter the authored document.
use scene_core::kurbo::Affine;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TracePlacement {
    pub offset: [f64; 2],
    pub rotation: f64,
    pub scale: f64,
    pub pivot: [f64; 2],
}
impl Default for TracePlacement {
    fn default() -> Self {
        Self {
            offset: [0., 0.],
            rotation: 0.,
            scale: 1.,
            pivot: [0., 0.],
        }
    }
}
impl TracePlacement {
    pub fn valid(self) -> bool {
        self.offset
            .iter()
            .chain(&self.pivot)
            .all(|v| v.is_finite() && v.abs() <= 1e6)
            && self.rotation.is_finite()
            && self.rotation.abs() <= 360.
            && self.scale.is_finite()
            && (0.05..=20.).contains(&self.scale)
    }
    pub fn affine(self) -> Affine {
        Affine::translate((
            self.offset[0] + self.pivot[0],
            self.offset[1] + self.pivot[1],
        )) * Affine::rotate(self.rotation.to_radians())
            * Affine::scale(self.scale)
            * Affine::translate((-self.pivot[0], -self.pivot[1]))
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct OnionDisplay {
    pub rest_view: bool,
    pub magnetic: bool,
    pub colors: [[f32; 4]; 2],
    pub placements: [TracePlacement; 2],
}
impl Default for OnionDisplay {
    fn default() -> Self {
        Self {
            rest_view: false,
            magnetic: true,
            colors: [[0.95, 0.32, 0.34, 0.28], [0.25, 0.58, 1., 0.28]],
            placements: [TracePlacement::default(); 2],
        }
    }
}
impl OnionDisplay {
    pub fn fingerprint(&self) -> u64 {
        let mut hash = u64::from(self.magnetic) | (u64::from(self.rest_view) << 1);
        for n in self
            .colors
            .iter()
            .flatten()
            .map(|v| v.to_bits() as u64)
            .chain(
                self.placements
                    .iter()
                    .flat_map(|p| {
                        [
                            p.offset[0],
                            p.offset[1],
                            p.rotation,
                            p.scale,
                            p.pivot[0],
                            p.pivot[1],
                        ]
                    })
                    .map(f64::to_bits),
            )
        {
            hash = (hash ^ n).wrapping_mul(0x100000001b3);
        }
        hash
    }
}
