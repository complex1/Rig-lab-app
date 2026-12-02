//! Incremental four-connected bucket fill, sampled from frozen source pixels.
use crate::*;
use anyhow::{Result, ensure};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::Arc,
};
pub struct RasterFlood {
    pub base: RasterSurface,
    pub surface: RasterSurface,
    pub scanned: usize,
    pub changed: usize,
    visited: Vec<u8>,
    queue: VecDeque<u32>,
    seed: [u8; 4],
    color: [u8; 4],
    tolerance: u8,
    dirty: BTreeSet<u32>,
    rect: Option<[u16; 4]>,
}

impl RasterFlood {
    pub fn begin(
        surface: &RasterSurface,
        x: u16,
        y: u16,
        color: [f32; 4],
        tolerance: u8,
    ) -> Result<Self> {
        surface.validate()?;
        ensure!(
            x < surface.width && y < surface.height,
            "Click inside the raster canvas"
        );
        ensure!(
            color
                .iter()
                .all(|v| v.is_finite() && (0. ..=1.).contains(v)),
            "Invalid bucket color"
        );
        let mut rgba = color.map(|v| (v * 255.).round() as u8);
        if rgba[3] == 0 {
            rgba = [0; 4];
        }
        let seed = surface.pixel(x, y);
        let mut queue = VecDeque::new();
        let mut visited = vec![0; surface.width as usize * surface.height as usize];
        if seed != rgba || tolerance > 0 {
            let i = y as u32 * surface.width as u32 + x as u32;
            queue.push_back(i);
            visited[i as usize] = 1;
        }
        Ok(Self {
            base: surface.clone(),
            surface: surface.clone(),
            scanned: 0,
            changed: 0,
            visited,
            queue,
            seed,
            color: rgba,
            tolerance,
            dirty: BTreeSet::new(),
            rect: None,
        })
    }
    pub fn done(&self) -> bool {
        self.queue.is_empty()
    }
    /// Work is capped per call; the UI can cancel/discard the whole draft between calls.
    pub fn step(&mut self, budget: usize) {
        let w = self.base.width as usize;
        let h = self.base.height as usize;
        let cols = self.base.columns();
        for _ in 0..budget.min(65536) {
            let Some(i) = self.queue.pop_front() else {
                break;
            };
            let i = i as usize;
            self.scanned += 1;
            let x = i % w;
            let y = i / w;
            let old = self.base.pixel(x as u16, y as u16);
            if old
                .iter()
                .zip(self.seed)
                .any(|(a, b)| a.abs_diff(b) > self.tolerance)
            {
                continue;
            }
            if old != self.color {
                let key = (y / RASTER_TILE * cols + x / RASTER_TILE) as u32;
                let t = self
                    .surface
                    .tiles
                    .entry(key)
                    .or_insert_with(|| Arc::new(vec![0; RASTER_TILE_BYTES]));
                let j = (y % RASTER_TILE * RASTER_TILE + x % RASTER_TILE) * 4;
                Arc::make_mut(t)[j..j + 4].copy_from_slice(&self.color);
                self.dirty.insert(key);
                self.changed += 1;
                let r = self
                    .rect
                    .get_or_insert([x as u16, y as u16, x as u16 + 1, y as u16 + 1]);
                r[0] = r[0].min(x as u16);
                r[1] = r[1].min(y as u16);
                r[2] = r[2].max(x as u16 + 1);
                r[3] = r[3].max(y as u16 + 1);
            }
            for (valid, n) in [
                (x > 0, i.wrapping_sub(1)),
                (x + 1 < w, i + 1),
                (y > 0, i.wrapping_sub(w)),
                (y + 1 < h, i + w),
            ] {
                if valid && self.visited[n] == 0 {
                    self.visited[n] = 1;
                    self.queue.push_back(n as u32);
                }
            }
        }
    }
    pub fn change(&self) -> Result<RasterChange> {
        ensure!(
            self.done(),
            "Wait for bucket fill to finish scanning, or cancel"
        );
        let mut before = BTreeMap::new();
        let mut after = BTreeMap::new();
        for key in &self.dirty {
            let a = self.base.tiles.get(key).cloned();
            let b = self
                .surface
                .tiles
                .get(key)
                .filter(|t| t.iter().any(|v| *v != 0))
                .cloned();
            if a != b {
                before.insert(*key, a);
                after.insert(*key, b);
            }
        }
        Ok(RasterChange {
            width: self.base.width,
            height: self.base.height,
            before,
            after,
            dirty_rect: self.rect,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flood_is_incremental_four_connected_and_produces_sparse_atomic_changes() {
        let mut surface = RasterSurface::new(128, 64).unwrap();
        let mut tile = vec![0; RASTER_TILE_BYTES];
        for y in 0..64 {
            tile[(y * 64 + 32) * 4..(y * 64 + 32) * 4 + 4].copy_from_slice(&[0, 0, 0, 255]);
        }
        surface.tiles.insert(0, Arc::new(tile));
        let original = surface.clone();
        let mut flood = RasterFlood::begin(&surface, 10, 10, [1., 0., 0., 1.], 0).unwrap();
        flood.step(10);
        assert!(!flood.done());
        assert!(flood.change().is_err());
        assert_eq!(surface, original);
        while !flood.done() {
            flood.step(256);
        }
        assert_eq!(flood.changed, 32 * 64);
        assert_eq!(flood.surface.pixel(31, 20), [255, 0, 0, 255]);
        assert_eq!(flood.surface.pixel(33, 20), [0; 4]);
        assert_eq!(flood.change().unwrap().after.len(), 1);
        let mut no_op = RasterFlood::begin(&surface, 10, 10, [0.; 4], 0).unwrap();
        no_op.step(65536);
        assert!(no_op.done());
        assert!(no_op.change().unwrap().after.is_empty());
    }
    #[test]
    fn tolerance_reads_frozen_source_even_when_replacement_matches_seed() {
        let mut s = RasterSurface::new(3, 1).unwrap();
        let mut tile = vec![0; RASTER_TILE_BYTES];
        tile[..12].copy_from_slice(&[100, 0, 0, 255, 105, 0, 0, 255, 150, 0, 0, 255]);
        s.tiles.insert(0, Arc::new(tile));
        let mut f = RasterFlood::begin(&s, 0, 0, [100. / 255., 0., 0., 1.], 10).unwrap();
        f.step(100);
        assert!(f.done());
        assert_eq!(f.surface.pixel(1, 0), [100, 0, 0, 255]);
        assert_eq!(f.surface.pixel(2, 0), [150, 0, 0, 255]);
        assert!(RasterFlood::begin(&s, 3, 0, [1.; 4], 0).is_err());
    }
}
