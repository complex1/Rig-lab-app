//! Sparse straight-alpha RGBA8 tiles. Strokes are transient; only changed tiles enter history.
use crate::InkSample;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

pub const RASTER_TILE: usize = 64;
pub const RASTER_TILE_BYTES: usize = RASTER_TILE * RASTER_TILE * 4;
pub const RASTER_MAX_DIMENSION: u16 = 2048;
pub const RASTER_PROJECT_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RasterSurface {
    pub width: u16,
    pub height: u16,
    pub tiles: BTreeMap<u32, Arc<Vec<u8>>>,
}
impl RasterSurface {
    pub fn new(width: u16, height: u16) -> Result<Self> {
        ensure!(
            width > 0
                && height > 0
                && width <= RASTER_MAX_DIMENSION
                && height <= RASTER_MAX_DIMENSION,
            "Raster layers must be 1–2048 pixels per side"
        );
        Ok(Self {
            width,
            height,
            tiles: BTreeMap::new(),
        })
    }
    pub fn columns(&self) -> usize {
        (self.width as usize).div_ceil(RASTER_TILE)
    }
    pub fn canvas_bytes(&self) -> usize {
        self.width as usize * self.height as usize * 4
    }
    pub fn tile_origin(&self, key: u32) -> (usize, usize) {
        (
            key as usize % self.columns() * RASTER_TILE,
            key as usize / self.columns() * RASTER_TILE,
        )
    }
    pub fn validate(&self) -> Result<()> {
        Self::new(self.width, self.height)?;
        let count = self.columns() * (self.height as usize).div_ceil(RASTER_TILE);
        ensure!(self.tiles.len() <= count, "Too many raster tiles");
        for (key, tile) in &self.tiles {
            ensure!(
                (*key as usize) < count && tile.len() == RASTER_TILE_BYTES,
                "Invalid raster tile dimensions or key"
            );
            ensure!(
                tile.iter().any(|v| *v != 0),
                "Empty raster tiles must be omitted"
            );
            let (ox, oy) = self.tile_origin(*key);
            for (i, pixel) in tile.chunks_exact(4).enumerate() {
                let padding = ox + i % RASTER_TILE >= self.width as usize
                    || oy + i / RASTER_TILE >= self.height as usize;
                ensure!(
                    !(padding || pixel[3] == 0) || pixel == [0, 0, 0, 0],
                    "Raster padding/transparent pixels must be zero"
                );
            }
        }
        Ok(())
    }
    pub fn pixel(&self, x: u16, y: u16) -> [u8; 4] {
        if x >= self.width || y >= self.height {
            return [0; 4];
        }
        let key = (y as usize / RASTER_TILE * self.columns() + x as usize / RASTER_TILE) as u32;
        let i = (y as usize % RASTER_TILE * RASTER_TILE + x as usize % RASTER_TILE) * 4;
        self.tiles
            .get(&key)
            .map_or([0; 4], |t| t[i..i + 4].try_into().unwrap())
    }
    pub fn rgba(&self) -> Vec<u8> {
        let mut rgba = vec![0; self.canvas_bytes()];
        for (key, tile) in &self.tiles {
            let (ox, oy) = self.tile_origin(*key);
            for y in 0..RASTER_TILE.min(self.height as usize - oy) {
                let n = RASTER_TILE.min(self.width as usize - ox) * 4;
                let dest = ((oy + y) * self.width as usize + ox) * 4;
                rgba[dest..dest + n]
                    .copy_from_slice(&tile[y * RASTER_TILE * 4..y * RASTER_TILE * 4 + n]);
            }
        }
        rgba
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum RasterTexture {
    #[default]
    Solid,
    Grain,
    Canvas,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum RasterBlend {
    #[default]
    Normal,
    Multiply,
    Screen,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RasterBrush {
    pub diameter: f64,
    pub minimum: f64,
    pub hardness: f64,
    pub flow: f64,
    pub spacing: f64,
    pub color: [f32; 4],
    pub texture: RasterTexture,
    pub blend: RasterBlend,
    pub erase: bool,
}
impl Default for RasterBrush {
    fn default() -> Self {
        Self {
            diameter: 32.,
            minimum: 0.2,
            hardness: 0.8,
            flow: 1.,
            spacing: 0.2,
            color: [0.13, 0.35, 0.32, 1.],
            texture: RasterTexture::Solid,
            blend: RasterBlend::Normal,
            erase: false,
        }
    }
}
impl RasterBrush {
    pub fn validate(self) -> Result<()> {
        ensure!(
            self.diameter.is_finite() && (1. ..=512.).contains(&self.diameter),
            "Raster diameter must be 1–512 px"
        );
        ensure!(
            [self.minimum, self.hardness, self.flow, self.spacing]
                .iter()
                .all(|v| v.is_finite())
                && (0.05..=1.).contains(&self.minimum)
                && (0. ..=1.).contains(&self.hardness)
                && (0. ..=1.).contains(&self.flow)
                && (0.05..=0.5).contains(&self.spacing),
            "Invalid raster brush settings"
        );
        ensure!(
            self.color
                .iter()
                .all(|v| v.is_finite() && (0. ..=1.).contains(v)),
            "Invalid raster color"
        );
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct RasterChange {
    pub width: u16,
    pub height: u16,
    pub before: BTreeMap<u32, Option<Arc<Vec<u8>>>>,
    pub after: BTreeMap<u32, Option<Arc<Vec<u8>>>>,
    /// Exclusive maximum corner, in layer pixels.
    pub dirty_rect: Option<[u16; 4]>,
}
#[derive(Clone, Debug)]
pub struct RasterStroke {
    pub base: RasterSurface,
    pub surface: RasterSurface,
    pub brush: RasterBrush,
    pub samples: usize,
    pub dabs: usize,
    pub dirty_rect: Option<[u16; 4]>,
    dirty: BTreeSet<u32>,
    last: InkSample,
    last_dab: InkSample,
    carry: f64,
    work: usize,
}
impl RasterStroke {
    pub fn begin(surface: &RasterSurface, brush: RasterBrush, sample: InkSample) -> Result<Self> {
        surface.validate()?;
        brush.validate()?;
        validate_sample(sample)?;
        let mut s = Self {
            base: surface.clone(),
            surface: surface.clone(),
            brush,
            samples: 1,
            dabs: 0,
            dirty_rect: None,
            dirty: BTreeSet::new(),
            last: sample,
            last_dab: sample,
            carry: 0.,
            work: 0,
        };
        s.dab(sample)?;
        Ok(s)
    }
    /// Failure leaves the last valid preview intact, including its tile sharing.
    pub fn push(&mut self, sample: InkSample) -> Result<()> {
        validate_sample(sample)?;
        ensure!(
            self.samples < 1024,
            "Raster stroke sample limit reached (1024); release and start another stroke"
        );
        let mut next = self.clone();
        let a = next.last;
        let dx = sample.position[0] - a.position[0];
        let dy = sample.position[1] - a.position[1];
        let length = dx.hypot(dy);
        let step = (next.brush.diameter * next.brush.minimum * next.brush.spacing).max(0.5);
        ensure!(
            length / step <= 8192.,
            "Raster stroke distance limit reached; release and start another stroke"
        );
        let mut distance = step - next.carry;
        while distance <= length && length > 1e-10 {
            let t = distance / length;
            next.dab(InkSample {
                position: [a.position[0] + dx * t, a.position[1] + dy * t],
                pressure: a.pressure + (sample.pressure - a.pressure) * t,
            })?;
            distance += step;
        }
        next.carry = (next.carry + length) % step;
        next.last = sample;
        next.samples += 1;
        *self = next;
        Ok(())
    }
    pub fn finish_tip(&mut self) -> Result<()> {
        if (self.last.position[0] - self.last_dab.position[0])
            .hypot(self.last.position[1] - self.last_dab.position[1])
            > 0.01
            || (self.last.pressure - self.last_dab.pressure).abs() > 0.01
        {
            self.dab(self.last)?;
        }
        Ok(())
    }
    pub fn change(&self) -> RasterChange {
        let mut before = BTreeMap::new();
        let mut after = BTreeMap::new();
        for key in &self.dirty {
            let old = self.base.tiles.get(key).cloned();
            let new = self
                .surface
                .tiles
                .get(key)
                .filter(|t| t.iter().any(|v| *v != 0))
                .cloned();
            if old != new {
                before.insert(*key, old);
                after.insert(*key, new);
            }
        }
        RasterChange {
            width: self.base.width,
            height: self.base.height,
            before,
            after,
            dirty_rect: self.dirty_rect,
        }
    }
    fn dab(&mut self, sample: InkSample) -> Result<()> {
        ensure!(
            self.dabs < 8192,
            "Raster dab limit reached (8192); release and start another stroke"
        );
        let b = self.brush;
        let radius = b.diameter * 0.5 * (b.minimum + (1. - b.minimum) * sample.pressure);
        let [cx, cy] = sample.position;
        let x0 = (cx - radius - 1.)
            .floor()
            .clamp(0., self.surface.width as f64) as usize;
        let x1 = (cx + radius + 1.)
            .ceil()
            .clamp(0., self.surface.width as f64) as usize;
        let y0 = (cy - radius - 1.)
            .floor()
            .clamp(0., self.surface.height as f64) as usize;
        let y1 = (cy + radius + 1.)
            .ceil()
            .clamp(0., self.surface.height as f64) as usize;
        let cost = (x1 - x0) * (y1 - y0);
        ensure!(
            self.work + cost <= 16 * 1024 * 1024,
            "Raster stroke work limit reached; release and start another stroke"
        );
        self.work += cost;
        self.dabs += 1;
        self.last_dab = sample;
        let columns = self.surface.columns();
        for y in y0..y1 {
            for x in x0..x1 {
                let distance = (x as f64 + 0.5 - cx).hypot(y as f64 + 0.5 - cy);
                let coverage = ((radius - distance + 0.5) / (radius * (1. - b.hardness)).max(1.))
                    .clamp(0., 1.);
                let grain = match b.texture {
                    RasterTexture::Solid => 1.,
                    RasterTexture::Grain => {
                        let mut h = (x as u32).wrapping_mul(374761393)
                            ^ (y as u32).wrapping_mul(668265263)
                            ^ 0x83ab4261;
                        h = (h ^ (h >> 13)).wrapping_mul(1274126177);
                        0.15 + 0.85 * ((h ^ (h >> 16)) & 255) as f64 / 255.
                    }
                    RasterTexture::Canvas => {
                        if x % 6 == 0 || y % 6 == 0 {
                            0.25
                        } else {
                            0.8
                        }
                    }
                };
                let alpha = coverage * grain * b.flow * b.color[3] as f64;
                if alpha <= 0. {
                    continue;
                }
                let old = self.surface.pixel(x as u16, y as u16);
                let new = composite(old, b.color, alpha, b.blend, b.erase);
                if old == new {
                    continue;
                }
                let key = (y / RASTER_TILE * columns + x / RASTER_TILE) as u32;
                let tile = self
                    .surface
                    .tiles
                    .entry(key)
                    .or_insert_with(|| Arc::new(vec![0; RASTER_TILE_BYTES]));
                let i = (y % RASTER_TILE * RASTER_TILE + x % RASTER_TILE) * 4;
                Arc::make_mut(tile)[i..i + 4].copy_from_slice(&new);
                self.dirty.insert(key);
                let r =
                    self.dirty_rect
                        .get_or_insert([x as u16, y as u16, x as u16 + 1, y as u16 + 1]);
                r[0] = r[0].min(x as u16);
                r[1] = r[1].min(y as u16);
                r[2] = r[2].max(x as u16 + 1);
                r[3] = r[3].max(y as u16 + 1);
            }
        }
        Ok(())
    }
}
fn validate_sample(s: InkSample) -> Result<()> {
    ensure!(
        s.position.iter().all(|v| v.is_finite() && v.abs() <= 1e7)
            && s.pressure.is_finite()
            && (0. ..=1.).contains(&s.pressure),
        "Invalid raster position or pressure"
    );
    Ok(())
}
fn composite(old: [u8; 4], color: [f32; 4], sa: f64, blend: RasterBlend, erase: bool) -> [u8; 4] {
    let da = old[3] as f64 / 255.;
    let oa = if erase {
        da * (1. - sa)
    } else {
        sa + da * (1. - sa)
    };
    let alpha = (oa * 255.).round() as u8;
    if alpha == 0 {
        return [0; 4];
    }
    let mut out = [0, 0, 0, alpha];
    for i in 0..3 {
        if erase {
            out[i] = old[i];
            continue;
        }
        let dst = old[i] as f64 / 255.;
        let src = color[i] as f64;
        let mixed = match blend {
            RasterBlend::Normal => src,
            RasterBlend::Multiply => dst * src,
            RasterBlend::Screen => dst + src - dst * src,
        };
        out[i] = (((1. - sa) * da * dst + sa * (1. - da) * src + sa * da * mixed) / oa * 255.)
            .round()
            .clamp(0., 255.) as u8;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(x: f64, y: f64, pressure: f64) -> InkSample {
        InkSample {
            position: [x, y],
            pressure,
        }
    }
    #[test]
    fn sparse_stroke_tracks_dirty_tiles_pressure_and_copy_on_write() {
        let empty = RasterSurface::new(160, 100).unwrap();
        let mut s = RasterStroke::begin(
            &empty,
            RasterBrush {
                diameter: 24.,
                hardness: 1.,
                ..Default::default()
            },
            sample(24., 30., 1.),
        )
        .unwrap();
        s.push(sample(140., 30., 0.1)).unwrap();
        s.finish_tip().unwrap();
        let c = s.change();
        assert_eq!(c.after.len(), 3);
        assert_eq!(empty.tiles.len(), 0);
        assert!(s.surface.pixel(24, 39)[3] > 0);
        assert_eq!(s.surface.pixel(140, 39)[3], 0);
        assert!(c.dirty_rect.unwrap()[2] <= 160);
        s.surface.validate().unwrap();
        let frozen = s.surface.clone();
        s.push(sample(140., 80., 1.)).unwrap();
        assert_eq!(frozen.pixel(140, 70), [0; 4]);
        assert!(s.surface.pixel(140, 70)[3] > 0);
    }
    #[test]
    fn blending_erasing_and_textures_are_deterministic() {
        assert_eq!(
            composite(
                [255, 0, 0, 255],
                [0., 0., 1., 1.],
                0.5,
                RasterBlend::Normal,
                false
            ),
            [128, 0, 128, 255]
        );
        assert_eq!(
            composite(
                [255, 0, 0, 255],
                [0., 0., 1., 1.],
                1.,
                RasterBlend::Multiply,
                false
            ),
            [0, 0, 0, 255]
        );
        assert_eq!(
            composite(
                [255, 0, 0, 255],
                [0., 0., 1., 1.],
                1.,
                RasterBlend::Screen,
                false
            ),
            [255, 0, 255, 255]
        );
        assert_eq!(
            composite([120, 60, 30, 255], [1.; 4], 1., RasterBlend::Normal, true),
            [0; 4]
        );
        let empty = RasterSurface::new(64, 64).unwrap();
        let b = RasterBrush {
            texture: RasterTexture::Grain,
            ..Default::default()
        };
        let a = RasterStroke::begin(&empty, b, sample(30., 30., 1.)).unwrap();
        let z = RasterStroke::begin(&empty, b, sample(30., 30., 1.)).unwrap();
        assert_eq!(a.surface, z.surface);
        assert_ne!(a.surface.pixel(30, 30)[3], a.surface.pixel(31, 30)[3]);
    }
    #[test]
    fn budgets_and_invalid_samples_preserve_last_valid_preview() {
        assert!(RasterSurface::new(2049, 1).is_err());
        let mut s = RasterStroke::begin(
            &RasterSurface::new(70, 70).unwrap(),
            RasterBrush::default(),
            sample(0., 0., 1.),
        )
        .unwrap();
        let before = s.surface.clone();
        assert!(s.push(sample(f64::NAN, 2., 1.)).is_err());
        assert_eq!(s.surface, before);
        assert!(s.push(sample(1e7, 2., 1.)).is_err());
        assert_eq!(s.surface, before);
        s.surface.validate().unwrap();
        for _ in 1..1024 {
            s.push(sample(0., 0., 1.)).unwrap();
        }
        assert!(s.push(sample(2., 2., 1.)).is_err());
    }
}
