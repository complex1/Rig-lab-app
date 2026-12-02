//! Local audio normalization. Source bytes and the exact decoded PCM travel together.
use anyhow::{Context, Result, ensure};
use scene_core::*;
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
#[derive(Clone)]
pub struct DecodedAudio {
    pub name: String,
    pub bytes: Vec<u8>,
    pub original: Asset,
    pub format: String,
    pub adapter: String,
}
pub fn supported(path: &Path) -> bool {
    path.extension().is_some_and(|e| {
        [
            "wav", "wave", "aif", "aiff", "mp3", "m4a", "aac", "flac", "ogg", "opus", "caf",
        ]
        .iter()
        .any(|x| e.eq_ignore_ascii_case(x))
    })
}
pub(crate) struct Temp(pub PathBuf);
impl Temp {
    pub fn new(label: &str) -> Result<Self> {
        let p = std::env::temp_dir().join(format!("rig-lab-{label}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&p)?;
        Ok(Self(p))
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
pub(crate) struct Process(pub std::process::Child);
impl Drop for Process {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}
pub(crate) fn wait(
    child: &mut Process,
    cancel: &AtomicBool,
    deadline: Duration,
    outputs: &[(&Path, u64)],
) -> Result<()> {
    let start = Instant::now();
    loop {
        ensure!(!cancel.load(Ordering::Relaxed), "Media task cancelled");
        ensure!(
            start.elapsed() < deadline,
            "Media task exceeded its time limit"
        );
        for (file, limit) in outputs {
            if let Ok(m) = std::fs::metadata(file) {
                ensure!(
                    m.len() <= *limit,
                    "Media task output exceeds its size budget"
                );
            }
        }
        if let Some(status) = child.0.try_wait()? {
            ensure!(
                status.success(),
                "Media tool failed ({status}); check the source format and tool installation"
            );
            for (file, limit) in outputs {
                if let Ok(m) = std::fs::metadata(file) {
                    ensure!(
                        m.len() <= *limit,
                        "Completed media output exceeds its size budget"
                    );
                }
            }
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}
pub fn decode(path: &Path, cancel: &AtomicBool) -> Result<DecodedAudio> {
    ensure!(
        supported(path),
        "Choose WAV, AIFF, MP3, AAC/M4A, FLAC, Ogg/Opus or CAF audio"
    );
    ensure!(!cancel.load(Ordering::Relaxed), "Audio import cancelled");
    let meta = std::fs::metadata(path).context("Choose a local audio file")?;
    ensure!(
        meta.is_file() && meta.len() > 0 && meta.len() <= 64 * 1024 * 1024,
        "Audio input must be a local file up to 64 MiB"
    );
    use std::io::Read;
    let mut original = Vec::new();
    std::fs::File::open(path)?
        .take(64 * 1024 * 1024 + 1)
        .read_to_end(&mut original)?;
    ensure!(
        original.len() <= 64 * 1024 * 1024,
        "Audio source grew beyond 64 MiB"
    );
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let format = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_uppercase();
    let (bytes, adapter) = if wav_info(&original).is_ok() {
        (original.clone(), "Native PCM16 · unchanged samples".into())
    } else {
        let temp = Temp::new("audio-decode")?;
        let input = temp
            .0
            .join(format!("input.{}", format.to_ascii_lowercase()));
        std::fs::write(&input, &original)?;
        let output = temp.0.join("decoded.wav");
        let log = temp.0.join("decoder.log");
        let mut child=Process(Command::new(crate::media_jobs::ffmpeg_path()).args(["-nostdin","-hide_banner","-loglevel","error","-protocol_whitelist","file,pipe","-i"]).arg(input).args(["-map","0:a:0","-vn","-sn","-dn","-t","600.001","-ac","2","-ar","48000","-c:a","pcm_s16le","-fflags","+bitexact","-flags:a","+bitexact","-n"]).arg(&output).stdin(Stdio::null()).stdout(Stdio::null()).stderr(std::fs::File::create(&log)?).spawn().context("Audio conversion needs a local FFmpeg installation (the same tool used for video export)")?);
        let checked = wait(
            &mut child,
            cancel,
            Duration::from_secs(120),
            &[(&output, 64 * 1024 * 1024), (&log, 1024 * 1024)],
        );
        if let Err(e) = checked {
            return Err(e.context(
                std::fs::read_to_string(&log)
                    .unwrap_or_default()
                    .chars()
                    .take(2000)
                    .collect::<String>(),
            ));
        }
        (
            std::fs::read(output)?,
            "FFmpeg · normalized to 48 kHz stereo PCM16".into(),
        )
    };
    ensure!(!cancel.load(Ordering::Relaxed), "Audio import cancelled");
    ensure!(
        bytes.len() <= 64 * 1024 * 1024,
        "Decoded audio exceeds 64 MiB; shorten the source"
    );
    wav_info(&bytes)
        .context("Audio must decode to at most ten minutes; longer sources are refused")?;
    Ok(DecodedAudio {
        name: name.clone(),
        bytes,
        original: Asset {
            name,
            bytes: original,
        },
        format,
        adapter,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_pcm_import_keeps_source_samples_and_bytes_and_pre_cancel_does_no_work() {
        let temp = Temp::new("audio-unit").unwrap();
        let p = temp.0.join("sound.wav");
        let bytes = pcm16_wav(&[0, 100, -200, 32767], 8000, 1).unwrap();
        std::fs::write(&p, &bytes).unwrap();
        let decoded = decode(&p, &AtomicBool::new(false)).unwrap();
        assert_eq!(decoded.bytes, bytes);
        assert_eq!(decoded.original.bytes, bytes);
        assert_eq!(wav_info(&decoded.bytes).unwrap().frames, 4);
        assert!(decode(&p, &AtomicBool::new(true)).is_err());
        assert_eq!(std::fs::read(&p).unwrap(), bytes);
    }
    #[test]
    fn tool_output_budget_and_cancel_stop_before_accepting_a_partial_file() {
        let temp = Temp::new("media-budget").unwrap();
        let p = temp.0.join("oversize");
        std::fs::write(&p, [0; 32]).unwrap();
        let mut child = Process(Command::new("/bin/sleep").arg("30").spawn().unwrap());
        assert!(
            wait(
                &mut child,
                &AtomicBool::new(false),
                Duration::from_secs(1),
                &[(&p, 16)]
            )
            .is_err()
        );
        assert!(
            wait(
                &mut child,
                &AtomicBool::new(true),
                Duration::from_secs(1),
                &[]
            )
            .is_err()
        );
        drop(child);
    }
}
