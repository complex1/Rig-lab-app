//! A take is a temporary, bounded capture. Only an explicit insert authors a clip.
use crate::audio_import::{DecodedAudio, Process, Temp};
use anyhow::{Context, Result, ensure};
use std::{
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Status {
    pub phase: String,
    #[serde(default)]
    pub elapsed: f64,
    #[serde(default)]
    pub peak_db: f64,
    #[serde(default)]
    pub error: Option<String>,
}
pub fn helper_path() -> PathBuf {
    if let Some(p) = std::env::var_os("RIG_LAB_RECORDER") {
        return p.into();
    }
    let current = std::env::current_exe().unwrap_or_default();
    let bundled = current.with_file_name("rig-lab-recorder");
    if bundled.is_file() {
        bundled
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/native/rig-lab-recorder")
    }
}
pub struct Recorder {
    process: Process,
    temp: Temp,
    started: Instant,
    limit: u32,
}
pub struct Take {
    pub player: Option<Process>,
    pub temp: Temp,
    pub audio: DecodedAudio,
}
impl Recorder {
    pub fn start(limit: u32) -> Result<Self> {
        Self::start_with(&helper_path(), limit)
    }
    pub(crate) fn start_with(helper: &std::path::Path, limit: u32) -> Result<Self> {
        ensure!(
            cfg!(target_os = "macos"),
            "Microphone recording is currently available on macOS"
        );
        ensure!((1..=120).contains(&limit), "Choose 1–120 seconds");
        let temp = Temp::new("recording")?;
        let process=Process(Command::new(helper).arg(&temp.0).arg(limit.to_string()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().context("Build the native recorder with scripts/build-recorder or use the packaged editor")?);
        Ok(Self {
            process,
            temp,
            started: Instant::now(),
            limit,
        })
    }
    pub fn status(&mut self) -> Result<(Status, bool)> {
        ensure!(
            self.started.elapsed() < Duration::from_secs(self.limit as u64 + 120),
            "Recording timed out while waiting for permission/input"
        );
        let status = self.temp.0.join("status.json");
        let s = if status.exists() {
            ensure!(
                std::fs::metadata(&status)?.len() <= 8192,
                "Recorder status is oversized"
            );
            serde_json::from_slice::<Status>(&std::fs::read(status)?)?
        } else {
            Status {
                phase: "starting".into(),
                elapsed: 0.,
                peak_db: -160.,
                error: None,
            }
        };
        ensure!(
            s.elapsed.is_finite() && s.peak_db.is_finite(),
            "Invalid recorder meters"
        );
        ensure!(
            std::fs::metadata(self.temp.0.join("take.wav"))
                .map_or(true, |m| m.len() <= 12 * 1024 * 1024),
            "Recorded take exceeds 12 MiB"
        );
        let exit = self.process.0.try_wait()?;
        if s.phase == "error" {
            anyhow::bail!(s.error.unwrap_or_else(|| "Recorder failed".into()));
        }
        if let Some(exit) = exit {
            ensure!(
                exit.success(),
                "Microphone recorder failed; check input and permission"
            );
            ensure!(
                s.phase == "stopped",
                "Recorder stopped without a complete take"
            );
        }
        Ok((s, exit.is_some()))
    }
    pub fn stop(&mut self) -> Result<()> {
        std::fs::write(self.temp.0.join("control"), b"stop")?;
        Ok(())
    }
    pub fn finish(self) -> Result<Take> {
        let mut audio =
            crate::audio_import::decode(&self.temp.0.join("take.wav"), &Default::default())?;
        audio.name = "Voice take.wav".into();
        audio.original.name = audio.name.clone();
        audio.adapter = "macOS microphone · 48 kHz mono PCM16".into();
        Ok(Take {
            player: None,
            temp: self.temp,
            audio,
        })
    }
}
impl Take {
    pub fn audition(&mut self) -> Result<()> {
        self.player = None;
        self.player = Some(Process(
            Command::new("/usr/bin/afplay")
                .arg(self.temp.0.join("take.wav"))
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?,
        ));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn simulated() -> Recorder {
        Recorder {
            process: Process(Command::new("/bin/sleep").arg("30").spawn().unwrap()),
            temp: Temp::new("record-unit").unwrap(),
            started: Instant::now(),
            limit: 30,
        }
    }
    #[test]
    fn stop_signals_the_owned_session_and_drop_retires_process_and_files() {
        let mut r = simulated();
        let folder = r.temp.0.clone();
        assert_eq!(r.status().unwrap().0.phase, "starting");
        r.stop().unwrap();
        assert_eq!(std::fs::read(folder.join("control")).unwrap(), b"stop");
        drop(r);
        assert!(!folder.exists());
    }
    #[test]
    fn oversized_or_error_status_is_rejected_without_touching_a_device() {
        let mut r = simulated();
        std::fs::write(
            r.temp.0.join("status.json"),
            br#"{"phase":"error","error":"Permission denied"}"#,
        )
        .unwrap();
        assert!(
            r.status()
                .unwrap_err()
                .to_string()
                .contains("Permission denied")
        );
        std::fs::write(r.temp.0.join("status.json"), vec![0; 8193]).unwrap();
        assert!(r.status().is_err());
    }
}
