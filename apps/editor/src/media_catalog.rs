//! Read-only media presentation. Import preparation never edits the destination.
use anyhow::{Result, ensure};
use scene_core::kurbo::{Affine, Rect, Shape};
use scene_core::*;

pub const STARTERS: [(&str, &str); 2] = [
    (
        "Spark",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="160"><path d="M80 12L97 58L146 63L108 96L120 146L80 119L36 145L49 95L12 62L62 57Z" fill="#ffac64" stroke="#295b54" stroke-width="4"/></svg>"##,
    ),
    (
        "Speech bubble",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="220" height="140"><path d="M25 15H190Q210 15 210 35V90Q210 110 190 110H85L50 135L55 110H25Q10 110 10 90V35Q10 15 25 15Z" fill="#a4d8d0" stroke="#295b54" stroke-width="4"/></svg>"##,
    ),
];

pub fn size(bytes: usize) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024. * 1024.))
    } else if bytes >= 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.)
    } else {
        format!("{bytes} B")
    }
}

#[derive(Clone)]
pub struct Peaks {
    pub info: WavInfo,
    pub values: Vec<f32>,
}
impl Peaks {
    pub fn new(bytes: &[u8]) -> Result<Self> {
        let info = wav_info(bytes)?;
        let count = (info.frames as usize).min(16384);
        let mut values = vec![0_f32; count];
        for frame in 0..info.frames {
            let bucket = (frame as u128 * count as u128 / info.frames as u128) as usize;
            for channel in 0..info.channels as usize {
                values[bucket] =
                    values[bucket].max(info.sample(bytes, frame, channel).abs() as f32);
            }
        }
        Ok(Self { info, values })
    }
    pub fn range_peak(&self, start: f64, end: f64) -> f32 {
        if end <= 0. || start >= self.info.frames as f64 || end <= start {
            return 0.;
        }
        let count = self.values.len() as f64;
        let a = (start.max(0.) / self.info.frames as f64 * count).floor() as usize;
        let b =
            (end.min(self.info.frames as f64) / self.info.frames as f64 * count).ceil() as usize;
        self.values[a.min(self.values.len())..b.min(self.values.len())]
            .iter()
            .copied()
            .fold(0., f32::max)
    }
    pub fn at_timeline(&self, clip: &AudioClip, shot: &Shot, start: f64, end: f64) -> f32 {
        let scale = self.info.rate as f64 / shot.fps();
        let a = clip.source_in as f64 + (start - clip.start as f64) * scale;
        let b = clip.source_in as f64 + (end - clip.start as f64) * scale;
        if b <= clip.source_in as f64 || a >= clip.source_out as f64 {
            return 0.;
        }
        self.range_peak(a.max(clip.source_in as f64), b.min(clip.source_out as f64))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct AudioView {
    pub start: f64,
    pub end: f64,
}
impl AudioView {
    pub fn shot(shot: &Shot) -> Self {
        Self {
            start: shot.start as f64,
            end: shot.end as f64,
        }
    }
    pub fn clip(clip: &AudioClip, peaks: &Peaks, shot: &Shot) -> Self {
        let end = clip.start as f64
            + (clip.source_out - clip.source_in) as f64 / peaks.info.rate as f64 * shot.fps();
        Self {
            start: clip.start as f64,
            end: end.ceil().max(clip.start as f64 + 1.).min(MAX_FRAME as f64),
        }
    }
    pub fn seek(self, fraction: f64, shot: &Shot) -> u32 {
        (self.start + fraction.clamp(0., 1.) * (self.end - self.start - 1.).max(0.))
            .round()
            .clamp(shot.start as f64, (shot.end - 1) as f64) as u32
    }
    pub fn overlaps(self, shot: &Shot) -> bool {
        self.start < shot.end as f64 && self.end > shot.start as f64
    }
}

pub fn artwork_summary(doc: &Document) -> String {
    let (mut vectors, mut images, mut groups, mut rasters) = (0, 0, 0, 0);
    doc.root.visit(0, &mut |n, _| match n.content {
        Content::Path { .. } => vectors += 1,
        Content::Image { .. } => images += 1,
        Content::Raster { .. } => rasters += 1,
        Content::Group { .. } => groups += usize::from(n.id != doc.root.id),
    });
    format!(
        "{} × {} px · {vectors} vectors · {images} images · {rasters} paint layers · {groups} groups",
        doc.width, doc.height
    )
}

pub fn thumbnail(doc: &Document) -> Result<eframe::egui::ColorImage> {
    let operations = crate::render::evaluate(doc, Pose::default(), true)?;
    let mut bounds: Option<Rect> = None;
    for operation in &operations {
        let b = match operation {
            crate::render::Op::Fill {
                path, transform, ..
            } => Some((*transform * path).bounding_box()),
            crate::render::Op::Stroke {
                path,
                transform,
                stroke,
                ..
            } => Some(
                (*transform * path)
                    .bounding_box()
                    .inflate(stroke.width, stroke.width),
            ),
            _ => None,
        };
        if let Some(b) = b {
            bounds = Some(bounds.map_or(b, |old| old.union(b)));
        }
    }
    let b = bounds
        .filter(|b| b.width() > 1e-8 && b.height() > 1e-8)
        .unwrap_or(Rect::new(0., 0., doc.width as f64, doc.height as f64));
    ensure!(
        [b.x0, b.y0, b.x1, b.y1].iter().all(|v| v.is_finite()),
        "Thumbnail bounds are invalid"
    );
    let scale = (232. / b.width()).min(168. / b.height());
    let center = b.center();
    let view = Affine::translate((128., 96.))
        * Affine::scale(scale)
        * Affine::translate((-center.x, -center.y));
    let pixmap = crate::render::cpu(&operations, 256, 192, view)?;
    Ok(eframe::egui::ColorImage::from_rgba_premultiplied(
        [256, 192],
        pixmap.data_as_u8_slice(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn peaks_preserve_short_transients_stereo_and_trim_mapping() {
        let mut samples = vec![0; 16000];
        samples[1] = i16::MIN;
        samples[12000] = 16384;
        let bytes = pcm16_wav(&samples, 8000, 2).unwrap();
        let peaks = Peaks::new(&bytes).unwrap();
        assert_eq!(peaks.range_peak(0., 10.), 1.);
        assert_eq!(peaks.range_peak(5999., 6002.), 0.5);
        let clip = AudioClip {
            id: 1,
            name: "Test".into(),
            asset: String::new(),
            start: 12,
            source_in: 4000,
            source_out: 8000,
            gain: 0.,
            muted: true,
        };
        let shot = Shot {
            start: 0,
            end: 72,
            fps_num: 24,
            fps_den: 1,
        };
        assert_eq!(peaks.at_timeline(&clip, &shot, 0., 12.), 0.);
        assert!(peaks.at_timeline(&clip, &shot, 17., 19.) >= 0.5);
        assert_eq!(
            AudioView::clip(&clip, &peaks, &shot),
            AudioView {
                start: 12.,
                end: 24.
            }
        );
        assert_eq!(
            AudioView {
                start: 100.,
                end: 110.
            }
            .seek(1., &shot),
            71
        );
    }
    #[test]
    fn artwork_preview_is_cropped_and_never_edits_source() {
        let doc = crate::import::parse(STARTERS[0].1, "Spark").unwrap();
        let before = doc.clone();
        let image = thumbnail(&doc).unwrap();
        assert_eq!(image.size, [256, 192]);
        assert!(image.pixels.iter().any(|p| p.a() > 0));
        assert_eq!(doc, before);
    }
}
