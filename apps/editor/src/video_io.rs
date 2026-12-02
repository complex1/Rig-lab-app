use anyhow::{Context, Result, ensure};
use scene_core::*;
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
#[derive(Clone, Debug)]
pub struct ImportVideoOptions {
    pub source_in: f64,
    pub seconds: f64,
    pub fps_num: u32,
    pub fps_den: u32,
    pub max_width: u16,
    pub max_height: u16,
}
impl ImportVideoOptions {
    pub fn for_document(doc: &Document) -> Self {
        let (num, den) = if doc.animation.shot.fps_num > 60 * doc.animation.shot.fps_den {
            (60, 1)
        } else {
            (doc.animation.shot.fps_num, doc.animation.shot.fps_den)
        };
        Self {
            source_in: 0.,
            seconds: 5_f64.min(240. * den as f64 / num as f64),
            fps_num: num,
            fps_den: den,
            max_width: 960,
            max_height: 720,
        }
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.source_in.is_finite()
                && (0. ..=86400.).contains(&self.source_in)
                && self.seconds.is_finite()
                && (0.05..=10.).contains(&self.seconds),
            "Choose 0.05–10 seconds of local footage"
        );
        ensure!(
            self.fps_num > 0
                && self.fps_den > 0
                && self.fps_den <= 1000000
                && self.fps_num as u64 >= self.fps_den as u64
                && self.fps_num as u64 <= 60 * self.fps_den as u64,
            "Decode rate must be 1–60 fps"
        );
        ensure!(
            self.seconds * self.fps_num as f64 / self.fps_den as f64 <= 240. + 1e-6,
            "Shorten the import to at most 240 frames"
        );
        ensure!(
            (32..=1280).contains(&self.max_width) && (32..=720).contains(&self.max_height),
            "Reference size supports 32–1280 by 32–720 pixels"
        );
        Ok(())
    }
}
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
struct Child(std::process::Child);
impl Drop for Child {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}
pub fn decode(
    path: &Path,
    options: &ImportVideoOptions,
    cancel: &AtomicBool,
    mut progress: impl FnMut(String),
) -> Result<DecodedVideo> {
    options.validate()?;
    ensure!(!cancel.load(Ordering::Relaxed), "Video import cancelled");
    let meta = std::fs::metadata(path).context("Choose a local video file")?;
    ensure!(
        meta.is_file() && meta.len() <= 512 * 1024 * 1024,
        "Video input must be a local file up to 512 MB"
    );
    let path = path.canonicalize()?;
    let temp = Temp(std::env::temp_dir().join(format!("rig-lab-video-{}", uuid::Uuid::new_v4())));
    std::fs::create_dir(&temp.0)?;
    let filter = format!(
        "fps={}/{},scale=w='min({},iw)':h='min({},ih)':force_original_aspect_ratio=decrease:force_divisible_by=2:reset_sar=1",
        options.fps_num, options.fps_den, options.max_width, options.max_height
    );
    let mut child = Child(
        Command::new(crate::media_jobs::ffmpeg_path())
            .args([
                "-nostdin",
                "-hide_banner",
                "-loglevel",
                "error",
                "-protocol_whitelist",
                "file,pipe",
                "-ss",
            ])
            .arg(format!("{:.9}", options.source_in))
            .arg("-i")
            .arg(&path)
            .args(["-t"])
            .arg(format!("{:.9}", options.seconds))
            .args(["-map", "0:v:0", "-an", "-sn", "-dn", "-vf"])
            .arg(filter)
            .args([
                "-frames:v",
                "241",
                "-start_number",
                "0",
                "-compression_level",
                "3",
                "-pix_fmt",
                "rgba",
            ])
            .arg(temp.0.join("frame_%06d.png"))
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .context("Install FFmpeg or set RIG_LAB_FFMPEG")?,
    );
    let mut stderr = child.0.stderr.take().unwrap();
    let drain = std::thread::spawn(move || {
        let mut retained = Vec::new();
        let mut b = [0u8; 4096];
        while let Ok(n) = stderr.read(&mut b) {
            if n == 0 {
                break;
            }
            if retained.len() < 65536 {
                retained.extend_from_slice(&b[..n.min(65536 - retained.len())]);
            }
        }
        String::from_utf8_lossy(&retained).into_owned()
    });
    let begin = Instant::now();
    let mut last = 0;
    loop {
        ensure!(!cancel.load(Ordering::Relaxed), "Video import cancelled");
        ensure!(
            begin.elapsed() < Duration::from_secs(60),
            "Video decoding exceeded 60 seconds"
        );
        let entries = std::fs::read_dir(&temp.0)?.collect::<std::io::Result<Vec<_>>>()?;
        let mut size = 0;
        for e in &entries {
            size += e.metadata()?.len();
        }
        ensure!(
            size <= 64 * 1024 * 1024,
            "Decoded reference exceeds 64 MB; reduce duration or size"
        );
        if entries.len() != last {
            last = entries.len();
            progress(format!("Decoding {last} frames"));
        }
        if let Some(status) = child.0.try_wait()? {
            let errors = drain.join().unwrap_or_default();
            ensure!(status.success(), "Video decoding failed: {errors}");
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut paths = std::fs::read_dir(&temp.0)?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    paths.sort();
    ensure!(
        !paths.is_empty() && paths.len() <= VIDEO_FRAME_LIMIT,
        "Reference needs 1–240 decoded frames; choose another range"
    );
    let mut frames = Vec::new();
    let mut dimensions = None;
    let mut total = 0;
    for p in paths {
        ensure!(!cancel.load(Ordering::Relaxed), "Video import cancelled");
        let bytes = std::fs::read(p)?;
        total += bytes.len();
        ensure!(total <= 64 * 1024 * 1024, "Video frames exceed 64 MB");
        let size = png_size(&bytes)?;
        if let Some(d) = dimensions {
            ensure!(d == size, "Video dimensions changed");
        } else {
            dimensions = Some(size);
        }
        frames.push(bytes);
    }
    let (width, height) = dimensions.unwrap();
    Ok(DecodedVideo {
        name: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        width,
        height,
        fps_num: options.fps_num,
        fps_den: options.fps_den,
        frames,
    })
}
#[derive(Clone, Debug)]
pub struct AnalyzeOptions {
    pub video: Id,
    pub start: u32,
    pub end: u32,
    pub seed_frame: u32,
    pub seed: [f64; 2],
    pub radius: u8,
    pub search: u8,
}
#[derive(Clone)]
pub(crate) struct Gray {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) pixels: Vec<f64>,
}
pub(crate) fn gray(bytes: &[u8]) -> Result<Gray> {
    let p = vello_cpu::Pixmap::from_png(std::io::Cursor::new(bytes))?;
    let pixels = p
        .data_as_u8_slice()
        .chunks_exact(4)
        .map(|c| (c[0] as f64 * 77. + c[1] as f64 * 150. + c[2] as f64 * 29.) / 256.)
        .collect();
    Ok(Gray {
        width: p.width() as usize,
        height: p.height() as usize,
        pixels,
    })
}
fn template(image: &Gray, x: i32, y: i32, r: i32) -> Result<Vec<f64>> {
    ensure!(
        x - r >= 0 && y - r >= 0 && x + r < image.width as i32 && y + r < image.height as i32,
        "Move the seed patch away from the image edge"
    );
    let mut t = Vec::new();
    for dy in -r..=r {
        for dx in -r..=r {
            t.push(image.pixels[(y + dy) as usize * image.width + (x + dx) as usize]);
        }
    }
    let mean = t.iter().sum::<f64>() / t.len() as f64;
    for v in &mut t {
        *v -= mean;
    }
    let norm = t.iter().map(|v| v * v).sum::<f64>().sqrt();
    ensure!(
        norm / (t.len() as f64).sqrt() >= 6.,
        "Seed patch has too little contrast; choose a textured detail"
    );
    for v in &mut t {
        *v /= norm;
    }
    Ok(t)
}
fn locate(
    image: &Gray,
    t: &[f64],
    center: [f64; 2],
    radius: i32,
    search: i32,
    cancel: &AtomicBool,
) -> Result<([f64; 2], f64)> {
    let x = center[0].round() as i32;
    let y = center[1].round() as i32;
    let (minx, maxx) = (
        (x - search).max(radius),
        (x + search).min(image.width as i32 - 1 - radius),
    );
    let (miny, maxy) = (
        (y - search).max(radius),
        (y + search).min(image.height as i32 - 1 - radius),
    );
    let mut best = (center, -1_f64);
    for cy in miny..=maxy {
        ensure!(!cancel.load(Ordering::Relaxed), "Tracking cancelled");
        for cx in minx..=maxx {
            let (mut sum, mut square, mut dot, mut k) = (0., 0., 0., 0);
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    let p = image.pixels[(cy + dy) as usize * image.width + (cx + dx) as usize];
                    sum += p;
                    square += p * p;
                    dot += p * t[k];
                    k += 1;
                }
            }
            let norm = (square - sum * sum / t.len() as f64).max(0.).sqrt();
            let score = if norm > 1e-8 {
                (dot / norm).clamp(-1., 1.)
            } else {
                -1.
            };
            let distance = (cx as f64 - center[0]).powi(2) + (cy as f64 - center[1]).powi(2);
            let old = (best.0[0] - center[0]).powi(2) + (best.0[1] - center[1]).powi(2);
            if score > best.1 + 1e-10 || ((score - best.1).abs() <= 1e-10 && distance < old) {
                best = ([cx as f64, cy as f64], score);
            }
        }
    }
    Ok(best)
}
pub fn analyze(
    doc: &Document,
    options: &AnalyzeOptions,
    cancel: &AtomicBool,
    mut progress: impl FnMut(String),
) -> Result<TrackingDraft> {
    ensure!(!cancel.load(Ordering::Relaxed), "Tracking cancelled");
    let v = doc
        .tracking
        .videos
        .get(&options.video)
        .context("Choose a video reference")?;
    ensure!(
        options.start < options.end
            && options.end - options.start <= 240
            && options.seed_frame >= options.start
            && options.seed_frame < options.end
            && (4..=16).contains(&options.radius)
            && (2..=64).contains(&options.search),
        "Analyze 1–240 frames with a seed inside the range"
    );
    let cost = (options.end - options.start) as u64
        * (2 * options.search as u64 + 1).pow(2)
        * (2 * options.radius as u64 + 1).pow(2);
    ensure!(
        cost <= 250_000_000,
        "Tracking search exceeds its work budget; reduce radius, search, or range"
    );
    let asset_at = |frame| -> Result<&[u8]> {
        let index = v
            .frame_at(&doc.animation.shot, FrameTime::frame(frame))
            .context("Tracking range extends outside the reference")?;
        Ok(&doc.assets[&v.frames[index]].bytes)
    };
    for frame in options.start..options.end {
        asset_at(frame)?;
    }
    let seed = [options.seed[0].round(), options.seed[1].round()];
    let image = gray(asset_at(options.seed_frame)?)?;
    let t = template(
        &image,
        seed[0] as i32,
        seed[1] as i32,
        options.radius as i32,
    )?;
    let mut samples = std::collections::BTreeMap::new();
    samples.insert(
        options.seed_frame,
        TrackingSample {
            frame: options.seed_frame,
            position: seed,
            score: 1.,
            review: Review::Pending,
            corrected: false,
            transform: None,
        },
    );
    for direction in [false, true] {
        let frames: Vec<_> = if direction {
            (options.seed_frame + 1..options.end).collect()
        } else {
            (options.start..options.seed_frame).rev().collect()
        };
        let mut center = seed;
        for frame in frames {
            let image = gray(asset_at(frame)?)?;
            let (p, score) = locate(
                &image,
                &t,
                center,
                options.radius as i32,
                options.search as i32,
                cancel,
            )?;
            if score >= 0.65 {
                center = p;
            }
            samples.insert(
                frame,
                TrackingSample {
                    frame,
                    position: p,
                    score,
                    review: Review::Pending,
                    corrected: false,
                    transform: None,
                },
            );
            progress(format!(
                "Tracking {}/{}",
                samples.len(),
                options.end - options.start
            ));
        }
    }
    Ok(TrackingDraft {
        region: None,
        id: 0,
        video: v.id,
        name: "Patch position track".into(),
        signature: v.signature(&doc.animation.shot),
        seed_frame: options.seed_frame,
        seed,
        radius: options.radius,
        search: options.search,
        samples: samples.into_values().collect(),
        target: None,
        preserve_offset: true,
        offset: [0., 0.],
    })
}
pub fn write_csv(path: &Path, draft: &TrackingDraft) -> Result<()> {
    let mut f = std::fs::File::create(path)?;
    if let Some(region) = &draft.region {
        writeln!(
            f,
            "frame,x,y,score,review,corrected,model,version,signal,features,inliers,residual,x0,y0,x1,y1,x2,y2,x3,y3"
        )?;
        for s in &draft.samples {
            let t = s.transform.as_ref().context("Transform sample missing")?;
            write!(
                f,
                "{},{:.6},{:.6},{:.6},{:?},{},{:?},{},{:?},{},{},{:.6}",
                s.frame,
                s.position[0],
                s.position[1],
                s.score,
                s.review,
                s.corrected,
                region.model,
                region.version,
                t.signal,
                t.features,
                t.inliers,
                t.residual
            )?;
            for p in t.corners {
                write!(f, ",{:.6},{:.6}", p[0], p[1])?;
            }
            writeln!(f)?;
        }
        return Ok(());
    }
    writeln!(f, "frame,x,y,score,review,corrected")?;
    for s in &draft.samples {
        writeln!(
            f,
            "{},{:.6},{:.6},{:.6},{:?},{}",
            s.frame, s.position[0], s.position[1], s.score, s.review, s.corrected
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn image(cx: i32, cy: i32, occluded: bool) -> Vec<u8> {
        let mut p = vello_cpu::Pixmap::new(96, 64);
        for y in 0..64_i32 {
            for x in 0..96_i32 {
                let mut c = 110_u8;
                if !occluded && (x - cx).abs() <= 8 && (y - cy).abs() <= 8 {
                    let a = (x - cx + 8) as u32;
                    let b = (y - cy + 8) as u32;
                    c = (((a * 173 + b * 67 + a * b * 31 + 19) % 251) + 2) as u8;
                }
                p.data_as_u8_slice_mut()[((y * 96 + x) * 4) as usize..][..4]
                    .copy_from_slice(&[c, c, c, 255]);
            }
        }
        p.into_png().unwrap()
    }
    fn doc(occlusion: bool) -> (Document, Id) {
        let mut d = Document::new("Patch test", 96, 64).unwrap();
        let mut h = History::default();
        let parent = d.root.id;
        let frames = (0..9)
            .map(|n| image(25 + n * 2, 30, occlusion && n == 4))
            .collect();
        h.execute(
            &mut d,
            "Import",
            TrackingEdit::Import {
                parent,
                start: 3,
                video: DecodedVideo {
                    name: "Pattern".into(),
                    width: 96,
                    height: 64,
                    fps_num: 24,
                    fps_den: 1,
                    frames,
                },
            }
            .into(),
        )
        .unwrap();
        let id = *d.tracking.videos.keys().next().unwrap();
        (d, id)
    }
    #[test]
    fn fixed_template_tracks_both_directions_with_pending_review_and_no_source_mutation() {
        let (d, video) = doc(false);
        let original = d.clone();
        let options = AnalyzeOptions {
            video,
            start: 3,
            end: 12,
            seed_frame: 7,
            seed: [33., 30.],
            radius: 8,
            search: 8,
        };
        let t = analyze(&d, &options, &AtomicBool::new(false), |_| {}).unwrap();
        assert_eq!(t.samples.len(), 9);
        for s in t.samples {
            assert_eq!(s.review, Review::Pending);
            assert!(s.score > 0.999);
            assert_eq!(s.position, [25. + (s.frame - 3) as f64 * 2., 30.]);
        }
        assert_eq!(d, original);
    }
    #[test]
    fn occluded_frame_has_low_score_and_does_not_prevent_recovery() {
        let (d, video) = doc(true);
        let t = analyze(
            &d,
            &AnalyzeOptions {
                video,
                start: 3,
                end: 12,
                seed_frame: 3,
                seed: [25., 30.],
                radius: 8,
                search: 16,
            },
            &AtomicBool::new(false),
            |_| {},
        )
        .unwrap();
        assert!(t.samples[4].score < 0.6);
        for s in t.samples.iter().filter(|s| s.frame != 7) {
            assert!(s.score > 0.99);
            assert_eq!(s.position, [25. + (s.frame - 3) as f64 * 2., 30.]);
        }
    }
    #[test]
    fn flat_seed_excessive_search_and_cancellation_fail_before_authored_changes() {
        let (d, video) = doc(true);
        let before = d.clone();
        let mut o = AnalyzeOptions {
            video,
            start: 3,
            end: 12,
            seed_frame: 7,
            seed: [33., 30.],
            radius: 8,
            search: 8,
        };
        assert!(analyze(&d, &o, &AtomicBool::new(false), |_| {}).is_err());
        o.seed_frame = 3;
        o.end = 243;
        o.search = 64;
        o.radius = 16;
        assert!(analyze(&d, &o, &AtomicBool::new(false), |_| {}).is_err());
        assert!(analyze(&d, &o, &AtomicBool::new(true), |_| {}).is_err());
        assert_eq!(d, before);
        let options = ImportVideoOptions::for_document(&d);
        assert!(
            decode(
                Path::new("not-a-video.mp4"),
                &options,
                &AtomicBool::new(true),
                |_| {}
            )
            .is_err()
        );
    }
    #[test]
    fn import_limits_cover_rates_ranges_and_decoded_size() {
        let d = Document::new("Limits", 96, 64).unwrap();
        let mut o = ImportVideoOptions::for_document(&d);
        o.fps_den = 0;
        assert!(o.validate().is_err());
        o = ImportVideoOptions::for_document(&d);
        o.seconds = 10.;
        o.fps_num = 60;
        assert!(o.validate().is_err());
        o.seconds = 1.;
        o.max_width = 4096;
        assert!(o.validate().is_err());
    }
}
