use crate::sequence;
use anyhow::{Context, Result, ensure};
use scene_core::*;
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum OutputKind {
    Png,
    Mp4,
}
pub fn ffmpeg_path() -> PathBuf {
    if let Some(p) = std::env::var_os("RIG_LAB_FFMPEG") {
        return p.into();
    }
    for p in [
        "/opt/homebrew/bin/ffmpeg",
        "/usr/local/bin/ffmpeg",
        "/usr/bin/ffmpeg",
    ] {
        if Path::new(p).is_file() {
            return p.into();
        }
    }
    PathBuf::from("ffmpeg")
}
struct Cleanup {
    root: PathBuf,
    files: Vec<PathBuf>,
    dirs: Vec<PathBuf>,
    complete: bool,
}
impl Drop for Cleanup {
    fn drop(&mut self) {
        if !self.complete {
            for f in &self.files {
                let _ = std::fs::remove_file(f);
            }
            for d in self.dirs.iter().rev() {
                let _ = std::fs::remove_dir(d);
            }
            let _ = std::fs::remove_dir(&self.root);
        }
    }
}
fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?;
    let result = (|| -> Result<()> {
        f.write_all(bytes)?;
        f.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        drop(f);
        let _ = std::fs::remove_file(path);
    }
    result
}
struct RunningEncoder(std::process::Child);
impl std::ops::Deref for RunningEncoder {
    type Target = std::process::Child;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl std::ops::DerefMut for RunningEncoder {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl Drop for RunningEncoder {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}
pub fn video(
    doc: &Document,
    destination: &Path,
    options: &sequence::ExportOptions,
    cancel: &AtomicBool,
    mut progress: impl FnMut(String),
) -> Result<()> {
    ensure!(
        options.width.is_multiple_of(2) && options.height.is_multiple_of(2),
        "MP4 needs even pixel dimensions"
    );
    options.validate()?;
    doc.validate()?;
    ensure!(!cancel.load(Ordering::Relaxed), "Export cancelled");
    let encoder = ffmpeg_path();
    ensure!(
        Command::new(&encoder)
            .arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .context("Install FFmpeg or set RIG_LAB_FFMPEG to its executable")?
            .success(),
        "FFmpeg is unavailable"
    );
    std::fs::create_dir(destination).context("Video destination must be a new folder")?;
    let mut cleanup = Cleanup {
        root: destination.into(),
        files: Vec::new(),
        dirs: Vec::new(),
        complete: false,
    };
    let frames = destination.join("frames");
    let mut image_options = options.clone();
    image_options.opaque = true;
    image_options.color = ColorOutput::default();
    sequence::export(doc, &frames, &image_options, cancel, |done, total| {
        progress(format!("Rendering {done}/{total}"))
    })?;
    cleanup.dirs.push(frames.clone());
    for frame in options.start..options.end {
        cleanup
            .files
            .push(frames.join(format!("frame_{frame:06}.png")));
    }
    cleanup.files.push(frames.join("sequence.json"));
    let partial = destination.join(format!("movie-{}.partial.mp4", uuid::Uuid::new_v4()));
    let log = destination.join("encoder.log");
    let log_file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&log)?;
    cleanup.files.push(log.clone());
    cleanup.files.push(partial.clone());
    let mut cmd = Command::new(&encoder);
    cmd.args([
        "-nostdin",
        "-hide_banner",
        "-loglevel",
        "error",
        "-n",
        "-framerate",
        &format!(
            "{}/{}",
            doc.animation.shot.fps_num, doc.animation.shot.fps_den
        ),
        "-start_number",
        &options.start.to_string(),
        "-i",
    ])
    .arg(frames.join("frame_%06d.png"));
    if !doc.media.clips.is_empty() {
        let audio = destination.join("mix.wav");
        let wav = doc
            .media
            .mix(&doc.animation.shot, options.start, options.end)?;
        write_new(&audio, &wav)?;
        cleanup.files.push(audio.clone());
        cmd.arg("-i")
            .arg(audio)
            .args(["-c:a", "aac", "-b:a", "192k"]);
    } else {
        cmd.arg("-an");
    }
    let duration = (options.end - options.start) as f64 * doc.animation.shot.fps_den as f64
        / doc.animation.shot.fps_num as f64;
    cmd.args([
        "-c:v",
        "libx264",
        "-preset",
        "veryfast",
        "-crf",
        "18",
        "-vf",
        "scale=in_range=pc:out_range=tv:out_color_matrix=bt709,setparams=color_primaries=bt709:color_trc=iec61966-2-1:colorspace=bt709:range=limited",
        "-color_primaries",
        "bt709",
        "-color_trc",
        "iec61966-2-1",
        "-colorspace",
        "bt709",
        "-color_range",
        "tv",
        "-pix_fmt",
        "yuv420p",
        "-frames:v",
        &(options.end - options.start).to_string(),
        "-t",
        &format!("{duration:.12}"),
        "-movflags",
        "+faststart",
    ])
    .arg(&partial)
    .stdout(Stdio::null())
    .stderr(Stdio::from(log_file));
    progress("Encoding MP4".into());
    let mut child = RunningEncoder(cmd.spawn().context("Could not start FFmpeg")?);
    let status = loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            anyhow::bail!("Video export cancelled");
        }
        if let Some(status) = child.try_wait()? {
            break status;
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    if !status.success() {
        let details = std::fs::read_to_string(&log).unwrap_or_default();
        anyhow::bail!(
            "FFmpeg failed: {}",
            details.chars().take(2000).collect::<String>()
        );
    }
    ensure!(!cancel.load(Ordering::Relaxed), "Export cancelled");
    let movie = destination.join("movie.mp4");
    std::fs::hard_link(&partial, &movie)
        .context("Video destination already exists or cannot be finalized")?;
    cleanup.files.push(movie);
    std::fs::remove_file(&partial)?;
    let metadata = serde_json::json!({"format":"rig-lab-video","project":doc.document_id,"frame_range":[options.start,options.end],"frames":options.end-options.start,"fps":[doc.animation.shot.fps_num,doc.animation.shot.fps_den],"size":[options.width,options.height],"video_codec":"H.264","audio_codec":if doc.media.clips.is_empty(){"none"}else{"AAC"},"background":"white","color_primaries":"BT.709","transfer":"sRGB","matrix":"BT.709","range":"limited","lossy":true,"ffmpeg":encoder});
    let path = destination.join("video.json");
    write_new(&path, &serde_json::to_vec_pretty(&metadata)?)?;
    cleanup.files.push(path);
    cleanup.complete = true;
    Ok(())
}
#[derive(Clone)]
pub struct SnapshotJob {
    pub name: String,
    pub document: Document,
    pub options: sequence::ExportOptions,
    pub kind: OutputKind,
}
pub fn batch(
    jobs: &[SnapshotJob],
    destination: &Path,
    cancel: &AtomicBool,
    mut progress: impl FnMut(String),
) -> Result<serde_json::Value> {
    ensure!(
        !jobs.is_empty() && jobs.len() <= 32,
        "Queue needs 1–32 jobs"
    );
    for j in jobs {
        j.document.validate()?;
        j.options.validate()?;
    }
    ensure!(!cancel.load(Ordering::Relaxed), "Queue cancelled");
    std::fs::create_dir(destination).context("Batch destination must be new")?;
    let mut results = Vec::new();
    for (i, j) in jobs.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let folder = destination.join(format!("job-{:03}", i + 1));
        let label = format!("Job {}/{} · {}", i + 1, jobs.len(), j.name);
        progress(label.clone());
        let result = match j.kind {
            OutputKind::Png => {
                sequence::export(&j.document, &folder, &j.options, cancel, |d, t| {
                    progress(format!("{label} · {d}/{t}"))
                })
                .map(|_| ())
            }
            OutputKind::Mp4 => video(&j.document, &folder, &j.options, cancel, |s| {
                progress(format!("{label} · {s}"))
            }),
        };
        results.push(serde_json::json!({"job":i+1,"name":j.name,"folder":folder,"kind":j.kind,"success":result.is_ok(),"error":result.err().map(|e|format!("{e:#}"))}));
    }
    let report = serde_json::json!({"format":"rig-lab-batch","directory":destination,"requested":jobs.len(),"cancelled":cancel.load(Ordering::Relaxed),"jobs":results});
    write_new(
        &destination.join("batch.json"),
        &serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(report)
}
#[derive(Serialize, Deserialize)]
pub struct BatchFile {
    pub jobs: Vec<BatchInput>,
}
#[derive(Serialize, Deserialize)]
pub struct BatchInput {
    pub project: PathBuf,
    pub kind: OutputKind,
    pub range: Option<[u32; 2]>,
    pub size: Option<[u16; 2]>,
    #[serde(default)]
    pub gpu: bool,
    #[serde(default)]
    pub color: Option<ColorOutput>,
}
pub fn load_batch(path: &Path) -> Result<Vec<SnapshotJob>> {
    ensure!(
        std::fs::metadata(path)?.len() <= 1024 * 1024,
        "Batch file exceeds 1 MB"
    );
    let input: BatchFile = serde_json::from_slice(&std::fs::read(path)?)?;
    ensure!(
        !input.jobs.is_empty() && input.jobs.len() <= 32,
        "Batch needs 1–32 jobs"
    );
    input
        .jobs
        .into_iter()
        .map(|j| {
            let project = if j.project.is_absolute() {
                j.project
            } else {
                path.parent().unwrap_or(Path::new(".")).join(j.project)
            };
            let document = project_io::load(&project)?.document;
            let mut options = sequence::ExportOptions::for_document(&document);
            if let Some([a, b]) = j.range {
                options.start = a;
                options.end = b;
            }
            if let Some([w, h]) = j.size {
                options.width = w;
                options.height = h;
            }
            options.gpu = j.gpu;
            if let Some(color) = j.color {
                options.color = color;
            }
            options.validate()?;
            Ok(SnapshotJob {
                name: document.name.clone(),
                document,
                options,
                kind: j.kind,
            })
        })
        .collect()
}
pub fn library_directory() -> PathBuf {
    std::env::var_os("RIG_LAB_LIBRARY")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            project_io::default_recovery_directory()
                .parent()
                .unwrap()
                .join("Library")
        })
}
pub fn save_library(doc: &Document, node: Id) -> Result<PathBuf> {
    let d = doc.artwork_fragment(node)?;
    let dir = library_directory();
    std::fs::create_dir_all(&dir)?;
    let name: String = d
        .name
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-')
        .take(48)
        .collect();
    let path = dir.join(format!(
        "{}-{}.riglab",
        if name.is_empty() { "Artwork" } else { &name },
        &uuid::Uuid::new_v4().to_string()[..8]
    ));
    ensure!(!path.exists(), "Library entry exists");
    project_io::save(&path, &d)?;
    Ok(path)
}
pub fn library_entries() -> Result<Vec<PathBuf>> {
    let dir = library_directory();
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_file() && p.extension().is_some_and(|e| e == "riglab") {
            out.push(p);
        }
        ensure!(out.len() <= 500, "Library exceeds 500 entries");
    }
    out.sort();
    Ok(out)
}
pub fn open_media(path: &Path) -> Result<Document> {
    ensure!(
        std::fs::metadata(path)?.len()
            <= if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("psd"))
            {
                128 * 1024 * 1024
            } else {
                32 * 1024 * 1024
            },
        "Artwork file exceeds its import limit"
    );
    let bytes = std::fs::read(path)?;
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("psd"))
    {
        let mut document = crate::psd::parse(&bytes, &name)?;
        let filename = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        for asset in document.media.originals.values_mut() {
            asset.name = filename.clone();
        }
        Ok(document)
    } else {
        let (w, h) = png_size(&bytes)?;
        let (bytes, diagnostic) = crate::color_io::normalize_png(&bytes)?;
        let mut d = Document::new(&name, w, h)?;
        let hash = d.add_png(&name, bytes)?;
        d.diagnostics.push(diagnostic);
        let id = d.ids.allocate()?;
        d.root.children_mut()?.push(Node {
            id,
            source_id: String::new(),
            name: name.to_string(),
            visible: true,
            locked: false,
            transform: IDENTITY,
            content: Content::Image {
                asset: hash,
                width: w,
                height: h,
            },
        });
        d.validate()?;
        Ok(d)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn batch_json_applies_image_overrides_and_keeps_independent_project_snapshots() {
        let temp = Temp::new();
        let mut doc = Document::new("Color jobs", 32, 24).unwrap();
        doc.color_output = ColorOutput {
            profile: OutputProfile::DisplayP3,
            format: ImageFormat::Exr32,
        };
        let project = temp.0.join("project.riglab");
        project_io::save(&project, &doc).unwrap();
        let path = temp.0.join("batch.json");
        std::fs::write(&path,br#"{"jobs":[{"project":"project.riglab","kind":"Png"},{"project":"project.riglab","kind":"Png","color":{"profile":"Srgb","format":"Png16"}}]}"#).unwrap();
        let jobs = load_batch(&path).unwrap();
        assert_eq!(jobs[0].options.color, doc.color_output);
        assert_eq!(
            jobs[1].options.color,
            ColorOutput {
                profile: OutputProfile::Srgb,
                format: ImageFormat::Png16
            }
        );
        doc.color_output = ColorOutput::default();
        project_io::save(&project, &doc).unwrap();
        assert_eq!(
            jobs[0].document.color_output.profile,
            OutputProfile::DisplayP3
        );
        std::fs::write(&path,br#"{"jobs":[{"project":"project.riglab","kind":"Png","color":{"profile":"HDR","format":"Png16"}}]}"#).unwrap();
        assert!(load_batch(&path).is_err());
    }
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let p =
                std::env::temp_dir().join(format!("rig-lab-media-test-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir(&p).unwrap();
            Self(p)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn job() -> SnapshotJob {
        let d = Document::new("Queue", 32, 24).unwrap();
        let mut options = sequence::ExportOptions::for_document(&d);
        options.end = 1;
        SnapshotJob {
            name: "First".into(),
            document: d,
            options,
            kind: OutputKind::Png,
        }
    }
    #[test]
    fn cancellation_retains_completed_jobs_and_reports_skipped_work() {
        let temp = Temp::new();
        let dest = temp.0.join("batch");
        let flag = AtomicBool::new(false);
        let report = batch(&[job(), job()], &dest, &flag, |s| {
            if s.starts_with("Job 2/") {
                flag.store(true, Ordering::Relaxed);
            }
        })
        .unwrap();
        assert_eq!(report["cancelled"], true);
        assert!(dest.join("batch.json").is_file());
        assert!(!dest.join("job-002").exists());
        assert!(dest.join("job-001/sequence.json").is_file());
        assert_eq!(report["jobs"][0]["success"], true);
    }
    #[test]
    fn queue_preflight_rejects_invalid_ranges_without_creating_outputs() {
        let temp = Temp::new();
        let mut bad = job();
        bad.options.end = 0;
        let dest = temp.0.join("invalid");
        assert!(batch(&[job(), bad], &dest, &AtomicBool::new(false), |_| {}).is_err());
        assert!(!dest.exists());
    }
    #[test]
    fn video_rejects_odd_sizes_before_starting_encoder_or_writing_output() {
        let temp = Temp::new();
        let mut j = job();
        j.options.width = 31;
        let dest = temp.0.join("odd");
        assert!(
            video(
                &j.document,
                &dest,
                &j.options,
                &AtomicBool::new(false),
                |_| {}
            )
            .is_err()
        );
        assert!(!dest.exists());
    }
}
