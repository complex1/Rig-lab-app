//! Local delivery metadata. Records never contain resumable document snapshots.
use crate::{
    media_jobs::{self, OutputKind, SnapshotJob},
    sequence::ExportOptions,
};
use anyhow::{Context, Result, ensure};
use scene_core::{Document, ImageFormat};
use serde::{Deserialize, Serialize};
use std::{
    fs::{File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(u64::MAX as u128) as u64
}
/// Gregorian UTC display without adding a runtime date dependency.
pub fn timestamp(ms: u64) -> String {
    let seconds = ms / 1000;
    let z = (seconds / 86400) as i64 + 719468;
    let era = z / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    )
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Images,
    Mp4,
    Frame,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
    Skipped,
    Interrupted,
}
impl State {
    pub fn active(self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::Running => "Rendering",
            Self::Completed => "Completed",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
            Self::Skipped => "Skipped",
            Self::Interrupted => "Interrupted",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub version: u8,
    pub id: String,
    pub session: String,
    pub batch: Option<String>,
    pub project: String,
    pub project_id: String,
    pub source: Option<PathBuf>,
    pub revision: u64,
    pub unsaved: bool,
    pub captured: u64,
    pub started: Option<u64>,
    pub finished: Option<u64>,
    pub kind: Kind,
    pub options: ExportOptions,
    pub fps: [u32; 2],
    pub setup: bool,
    pub audio: bool,
    pub output: PathBuf,
    pub state: State,
    pub completed: u32,
    pub message: String,
}
impl Record {
    pub fn capture(
        doc: &Document,
        mut options: ExportOptions,
        kind: Kind,
        source: Option<PathBuf>,
        revision: u64,
        unsaved: bool,
    ) -> Self {
        if kind == Kind::Mp4 {
            options.opaque = true;
            options.color = Default::default();
        }
        Self {
            version: 1,
            id: uuid::Uuid::new_v4().to_string(),
            session: String::new(),
            batch: None,
            project: doc.name.clone(),
            project_id: doc.document_id.clone(),
            source,
            revision,
            unsaved,
            captured: now(),
            started: None,
            finished: None,
            kind,
            options,
            fps: [doc.animation.shot.fps_num, doc.animation.shot.fps_den],
            setup: false,
            audio: kind == Kind::Mp4 && !doc.media.clips.is_empty(),
            output: PathBuf::new(),
            state: State::Queued,
            completed: 0,
            message: "Frozen snapshot · waiting to render".into(),
        }
    }
    pub fn total(&self) -> u32 {
        self.options.end.saturating_sub(self.options.start)
    }
    pub fn duration(&self) -> f64 {
        self.total() as f64 * self.fps[1] as f64 / self.fps[0].max(1) as f64
    }
    pub fn format(&self) -> &'static str {
        if self.kind == Kind::Mp4 {
            "MP4 · H.264"
        } else {
            self.options.color.format.label()
        }
    }
    pub fn profile(&self) -> &'static str {
        if self.kind == Kind::Mp4 {
            "sRGB / BT.709"
        } else {
            self.options.color.profile.label()
        }
    }
    pub fn start(&mut self) {
        self.state = State::Running;
        self.started = Some(now());
        self.message = "Starting renderer".into();
    }
    pub fn finish(&mut self, result: &Result<()>, cancelled: bool) {
        self.finished = Some(now());
        self.state = if result.is_ok() {
            State::Completed
        } else if cancelled {
            State::Cancelled
        } else {
            State::Failed
        };
        self.message = match result {
            Ok(()) => {
                self.completed = self.total();
                "Output written · ready to review".into()
            }
            Err(e) => format!("{e:#}"),
        };
    }
    pub fn primary(&self) -> PathBuf {
        match self.kind {
            Kind::Frame => self.output.clone(),
            Kind::Mp4 => self.output.join("movie.mp4"),
            Kind::Images => self.output.join(format!(
                "frame_{:06}.{}",
                self.options.start,
                self.options.color.format.extension()
            )),
        }
    }
    pub fn manifest(&self) -> Option<PathBuf> {
        match self.kind {
            Kind::Frame => None,
            Kind::Mp4 => Some(self.output.join("video.json")),
            Kind::Images => Some(self.output.join("sequence.json")),
        }
    }
    pub fn folder(&self) -> PathBuf {
        if self.kind == Kind::Frame {
            self.output.parent().unwrap_or(Path::new(".")).into()
        } else {
            self.output.clone()
        }
    }
}
#[derive(Clone)]
pub struct Queued {
    pub record: Record,
    pub snapshot: SnapshotJob,
}

pub fn history_directory() -> PathBuf {
    std::env::var_os("RIG_LAB_DELIVERY_HISTORY")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            project_io::default_recovery_directory()
                .parent()
                .unwrap()
                .join("Delivery")
        })
}
pub struct Store {
    pub directory: PathBuf,
    pub session: String,
    lease: File,
}
impl Store {
    pub fn open(directory: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(&directory).context("Could not create delivery history")?;
        let session = uuid::Uuid::new_v4().to_string();
        let lease = OpenOptions::new()
            .create_new(true)
            .read(true)
            .write(true)
            .open(directory.join(format!("session-{session}.lock")))?;
        lease.try_lock().context("Could not own delivery session")?;
        Ok(Self {
            directory,
            session,
            lease,
        })
    }
    pub fn save(&self, record: &Record) -> Result<()> {
        ensure!(
            record.session == self.session,
            "Cannot write another delivery session's record"
        );
        ensure!(
            uuid::Uuid::parse_str(&record.id).is_ok(),
            "Invalid delivery record identity"
        );
        let path = self.directory.join(format!("job-{}.json", record.id));
        let temp = self
            .directory
            .join(format!(".{}-{}.tmp", record.id, uuid::Uuid::new_v4()));
        let result = (|| -> Result<()> {
            let mut f = OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&temp)?;
            f.write_all(&serde_json::to_vec_pretty(record)?)?;
            f.sync_all()?;
            drop(f);
            std::fs::rename(&temp, &path)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(temp);
        }
        result
    }
    pub fn load(&self) -> Result<(Vec<Record>, Vec<String>)> {
        let mut records = Vec::new();
        let mut warnings = Vec::new();
        let mut count = 0;
        for e in std::fs::read_dir(&self.directory)? {
            let p = e?.path();
            if !p.file_name().is_some_and(|n| {
                n.to_string_lossy().starts_with("job-") && n.to_string_lossy().ends_with(".json")
            }) {
                continue;
            }
            count += 1;
            ensure!(count <= 10000, "History exceeds 10,000 records");
            let parsed = (|| -> Result<Record> {
                ensure!(
                    std::fs::metadata(&p)?.len() <= 256 * 1024,
                    "Record exceeds 256 KB"
                );
                let r: Record = serde_json::from_slice(&std::fs::read(&p)?)?;
                ensure!(r.version == 1, "Unsupported history version {}", r.version);
                ensure!(
                    uuid::Uuid::parse_str(&r.id).is_ok()
                        && uuid::Uuid::parse_str(&r.session).is_ok(),
                    "Invalid record identity"
                );
                r.options.validate()?;
                ensure!(
                    r.fps[0] > 0 && r.fps[1] > 0 && r.output.is_absolute(),
                    "Invalid record settings"
                );
                Ok(r)
            })();
            match parsed {
                Ok(mut r) => {
                    if r.state.active() && !self.session_active(&r.session)? {
                        r.state = State::Interrupted;
                        r.message="Previous render session ended before a result was recorded. Check its output; this record cannot resume a snapshot.".into();
                    }
                    records.push(r);
                }
                Err(e) => warnings.push(format!(
                    "{}: {e:#}",
                    p.file_name().unwrap_or_default().to_string_lossy()
                )),
            }
        }
        records.sort_by(|a, b| b.captured.cmp(&a.captured).then_with(|| b.id.cmp(&a.id)));
        records.truncate(200);
        Ok((records, warnings))
    }
    fn session_active(&self, session: &str) -> Result<bool> {
        if session == self.session {
            return Ok(true);
        }
        let file = match OpenOptions::new()
            .read(true)
            .write(true)
            .open(self.directory.join(format!("session-{session}.lock")))
        {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e.into()),
        };
        Ok(file.try_lock().is_err())
    }
}
impl Drop for Store {
    fn drop(&mut self) {
        let _ = self.lease.unlock();
        let _ = std::fs::remove_file(
            self.directory
                .join(format!("session-{}.lock", self.session)),
        );
    }
}

/// The existing image/video renderers own cleanup; this layer records every requested outcome.
pub fn render_batch(
    jobs: &mut [Queued],
    destination: &Path,
    cancel: &AtomicBool,
    mut update: impl FnMut(Record),
) -> Result<()> {
    ensure!(
        !jobs.is_empty() && jobs.len() <= 32,
        "Queue needs 1–32 jobs"
    );
    for j in jobs.iter() {
        j.snapshot.document.validate()?;
        j.snapshot.options.validate()?;
        ensure!(
            j.snapshot.kind != OutputKind::Mp4
                || (j.snapshot.options.width.is_multiple_of(2)
                    && j.snapshot.options.height.is_multiple_of(2)),
            "MP4 needs even pixel dimensions"
        );
    }
    std::fs::create_dir(destination).context("Batch destination must be a new folder")?;
    for job in jobs.iter_mut() {
        if cancel.load(Ordering::Relaxed) {
            job.record.state = State::Skipped;
            job.record.finished = Some(now());
            job.record.message = "Not started because the queue was cancelled".into();
            update(job.record.clone());
            continue;
        }
        job.record.start();
        update(job.record.clone());
        let output = job.record.output.clone();
        let result = match job.snapshot.kind {
            OutputKind::Png => crate::sequence::export(
                &job.snapshot.document,
                &output,
                &job.snapshot.options,
                cancel,
                |d, t| {
                    job.record.completed = d;
                    job.record.message = format!("Rendering {d} / {t} frames");
                    update(job.record.clone());
                },
            )
            .map(|_| ()),
            OutputKind::Mp4 => media_jobs::video(
                &job.snapshot.document,
                &output,
                &job.snapshot.options,
                cancel,
                |s| {
                    if let Some(done) = s
                        .strip_prefix("Rendering ")
                        .and_then(|v| v.split_once('/'))
                        .and_then(|(d, _)| d.parse::<u32>().ok())
                    {
                        job.record.completed = done;
                    }
                    job.record.message = s;
                    update(job.record.clone());
                },
            ),
        };
        job.record.finish(&result, cancel.load(Ordering::Relaxed));
        update(job.record.clone());
    }
    let report = serde_json::json!({"format":"rig-lab-batch","directory":destination,"requested":jobs.len(),"cancelled":cancel.load(Ordering::Relaxed),"jobs":jobs.iter().enumerate().map(|(i,j)|serde_json::json!({"job":i+1,"name":j.record.project,"folder":j.record.output,"kind":j.snapshot.kind,"success":j.record.state==State::Completed,"error":if j.record.state==State::Completed{None}else{Some(&j.record.message)},"delivery":j.record})).collect::<Vec<_>>()});
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(destination.join("batch.json"))?;
    file.write_all(&serde_json::to_vec_pretty(&report)?)?;
    file.sync_all()?;
    Ok(())
}

pub struct Review {
    pub primary: PathBuf,
    pub manifest: Option<PathBuf>,
    pub image: Option<eframe::egui::ColorImage>,
    pub message: String,
}
pub fn review(record: &Record) -> Result<Review> {
    ensure!(
        record.state == State::Completed,
        "Only completed output can be reviewed"
    );
    let primary = record.primary();
    ensure!(
        primary.is_file(),
        "Output is missing: {}",
        primary.display()
    );
    if let Some(path) = record.manifest() {
        ensure!(
            std::fs::metadata(&path)
                .with_context(|| format!("Output manifest is missing: {}", path.display()))?
                .len()
                <= 1024 * 1024,
            "Output manifest exceeds 1 MB"
        );
        let m: serde_json::Value = serde_json::from_slice(&std::fs::read(&path)?)?;
        if record.kind == Kind::Images {
            ensure!(
                m["document_id"] == record.project_id
                    && m["frame_count"] == record.total()
                    && m["range"]["in"] == record.options.start
                    && m["range"]["out_exclusive"] == record.options.end
                    && m["width"] == record.options.width
                    && m["height"] == record.options.height
                    && m["color_output"] == serde_json::to_value(record.options.color)?
                    && m["alpha"] == !record.options.opaque
                    && m["fps"]["numerator"] == record.fps[0]
                    && m["fps"]["denominator"] == record.fps[1]
                    && m["renderer"] == if record.options.gpu { "gpu" } else { "cpu" },
                "Sequence manifest does not match this job"
            );
            ensure!(
                record
                    .output
                    .join(format!(
                        "frame_{:06}.{}",
                        record.options.end - 1,
                        record.options.color.format.extension()
                    ))
                    .is_file(),
                "The final frame is missing"
            );
        } else {
            ensure!(
                m["project"] == record.project_id
                    && m["frame_range"]
                        == serde_json::json!([record.options.start, record.options.end])
                    && m["size"]
                        == serde_json::json!([record.options.width, record.options.height])
                    && m["fps"] == serde_json::json!(record.fps)
                    && m["frames"] == record.total()
                    && m["audio_codec"] == if record.audio { "AAC" } else { "none" },
                "Video manifest does not match this job"
            );
        }
    }
    let image = if record.kind != Kind::Mp4 && record.options.color.format != ImageFormat::Exr32 {
        let doc = media_jobs::open_media(&primary)?;
        let options = ExportOptions {
            start: 0,
            end: 1,
            width: 256,
            height: 192,
            opaque: false,
            gpu: false,
            color: Default::default(),
        };
        let ops =
            crate::render::at_frame(&doc, scene_core::FrameTime::frame(doc.animation.shot.start))?;
        let pix = crate::render::cpu(&ops, 256, 192, options.view(&doc))?;
        Some(eframe::egui::ColorImage::from_rgba_premultiplied(
            [256, 192],
            pix.data_as_u8_slice(),
        ))
    } else {
        None
    };
    Ok(Review{primary,manifest:record.manifest(),image,message:if record.kind==Kind::Images{"Manifest, first frame and final frame found. Preview shows the first exported frame; intermediate frames are not checked."}else if record.kind==Kind::Mp4{"Movie and matching manifest found. Open the movie to review picture and sound."}else{"Exported frame found. Preview uses the saved image."}.into()})
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let p = std::env::temp_dir().join(format!("rig-lab-delivery-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir(&p).unwrap();
            Self(p)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn record(store: &Store) -> Record {
        let d = Document::new("Delivery", 32, 24).unwrap();
        let mut r = Record::capture(
            &d,
            ExportOptions::for_document(&d),
            Kind::Images,
            None,
            7,
            true,
        );
        r.session = store.session.clone();
        r.output = store.directory.join("render");
        r
    }
    #[test]
    fn independent_sessions_persist_and_detect_interruption_without_overwriting_records() {
        let t = Temp::new();
        let a = Store::open(t.0.clone()).unwrap();
        let b = Store::open(t.0.clone()).unwrap();
        let mut r = record(&a);
        r.start();
        a.save(&r).unwrap();
        let mut second = record(&b);
        second.finish(&Ok(()), false);
        b.save(&second).unwrap();
        let original = std::fs::read(t.0.join(format!("job-{}.json", r.id))).unwrap();
        assert!(b.save(&r).is_err());
        assert_eq!(
            b.load()
                .unwrap()
                .0
                .iter()
                .find(|x| x.id == r.id)
                .unwrap()
                .state,
            State::Running
        );
        drop(a);
        let loaded = b.load().unwrap().0;
        assert_eq!(
            loaded.iter().find(|x| x.id == r.id).unwrap().state,
            State::Interrupted
        );
        assert_eq!(
            std::fs::read(t.0.join(format!("job-{}.json", r.id))).unwrap(),
            original
        );
        assert!(
            loaded
                .iter()
                .any(|x| x.id == second.id && x.state == State::Completed)
        );
    }
    #[test]
    fn corrupt_or_future_history_is_reported_and_save_failures_keep_existing_records() {
        let t = Temp::new();
        let store = Store::open(t.0.clone()).unwrap();
        let r = record(&store);
        store.save(&r).unwrap();
        std::fs::write(t.0.join("job-corrupt.json"), b"{").unwrap();
        let mut future = r.clone();
        future.id = uuid::Uuid::new_v4().to_string();
        future.version = 2;
        store.save(&future).unwrap();
        let (records, warnings) = store.load().unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(warnings.len(), 2);
        let original = std::fs::read(t.0.join(format!("job-{}.json", r.id))).unwrap();
        let mut invalid = r.clone();
        invalid.id = "../../outside".into();
        assert!(store.save(&invalid).is_err());
        assert_eq!(
            std::fs::read(t.0.join(format!("job-{}.json", r.id))).unwrap(),
            original
        );
    }
    #[test]
    fn history_write_failure_does_not_destroy_previous_metadata() {
        let t = Temp::new();
        let directory = t.0.join("history");
        let store = Store::open(directory.clone()).unwrap();
        let mut r = record(&store);
        store.save(&r).unwrap();
        let moved = t.0.join("offline-history");
        std::fs::rename(&directory, &moved).unwrap();
        std::fs::write(&directory, b"owned blocked directory").unwrap();
        let before = std::fs::read(moved.join(format!("job-{}.json", r.id))).unwrap();
        r.finish(&Ok(()), false);
        assert!(store.save(&r).is_err());
        assert_eq!(
            std::fs::read(moved.join(format!("job-{}.json", r.id))).unwrap(),
            before
        );
    }
    #[test]
    fn summaries_keep_effective_video_settings_and_utc_timestamps() {
        let d = Document::new("Summary", 32, 24).unwrap();
        let mut opts = ExportOptions::for_document(&d);
        opts.color.format = ImageFormat::Exr32;
        opts.end = 12;
        let r = Record::capture(&d, opts, Kind::Mp4, None, 0, false);
        assert_eq!(r.format(), "MP4 · H.264");
        assert_eq!(r.profile(), "sRGB / BT.709");
        assert!(!r.audio);
        assert_eq!(r.duration(), 0.5);
        assert_eq!(timestamp(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(timestamp(1709251200000), "2024-03-01 00:00:00 UTC");
    }
    #[test]
    fn batch_cancellation_records_active_and_skipped_jobs_and_keeps_completed_output() {
        let t = Temp::new();
        let store = Store::open(t.0.join("history")).unwrap();
        let dest = t.0.join("batch");
        let mut jobs = Vec::new();
        for i in 0..3 {
            let d = Document::new("Job", 32, 24).unwrap();
            let mut options = ExportOptions::for_document(&d);
            options.end = 3;
            let mut r = record(&store);
            r.options = options.clone();
            r.project_id = d.document_id.clone();
            r.output = dest.join(format!("job-{}", i));
            jobs.push(Queued {
                record: r,
                snapshot: SnapshotJob {
                    name: d.name.clone(),
                    document: d,
                    options,
                    kind: OutputKind::Png,
                },
            });
        }
        let flag = AtomicBool::new(false);
        let second = jobs[1].record.id.clone();
        render_batch(&mut jobs, &dest, &flag, |r| {
            if r.id == second && r.completed == 1 {
                flag.store(true, Ordering::Relaxed);
            }
        })
        .unwrap();
        assert_eq!(
            jobs.iter().map(|j| j.record.state).collect::<Vec<_>>(),
            vec![State::Completed, State::Cancelled, State::Skipped]
        );
        assert!(jobs[0].record.primary().is_file());
        assert!(!jobs[1].record.output.exists());
        assert!(!jobs[2].record.output.exists());
        assert!(review(&jobs[0].record).unwrap().image.is_some());
        std::fs::remove_file(jobs[0].record.primary()).unwrap();
        assert!(review(&jobs[0].record).is_err());
    }
}
