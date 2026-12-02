//! Cancellable, local Rhubarb adapter. Recognition yields visemes, never authored edits.
use anyhow::{Context, Result, ensure};
use scene_core::*;
use std::{
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Recognizer {
    #[default]
    Phonetic,
    English,
}
impl Recognizer {
    pub fn label(self) -> &'static str {
        match self {
            Self::Phonetic => "Phonetic · language independent",
            Self::English => "English · PocketSphinx",
        }
    }
}
pub fn tool_path() -> PathBuf {
    if let Some(p) = std::env::var_os("RIG_LAB_RHUBARB") {
        return p.into();
    }
    let root = std::env::var_os("MOHO_TOOLCHAIN_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join(".local/share/moho-toolchain")
        });
    for p in [
        root.join("rhubarb/1.14.0/rhubarb"),
        PathBuf::from("/opt/homebrew/bin/rhubarb"),
        PathBuf::from("/usr/local/bin/rhubarb"),
    ] {
        if p.is_file() {
            return p;
        }
    }
    PathBuf::from("rhubarb")
}
#[derive(serde::Deserialize)]
struct Output {
    #[serde(rename = "mouthCues")]
    cues: Vec<VisemeSpan>,
}
pub fn parse(bytes: &[u8], duration: f64) -> Result<Vec<VisemeSpan>> {
    ensure!(
        bytes.len() <= 8 * 1024 * 1024,
        "Lip-sync JSON exceeds 8 MiB"
    );
    let output: Output = serde_json::from_slice(bytes)?;
    ensure!(
        !output.cues.is_empty() && output.cues.len() <= 100000,
        "Lip-sync output has no cues or too many cues"
    );
    let mut end = 0.;
    for q in &output.cues {
        ensure!(
            q.start.is_finite()
                && q.end.is_finite()
                && q.start >= end - 1e-7
                && q.start >= 0.
                && q.end > q.start
                && q.end <= duration + 0.02,
            "Recognizer spans are invalid or exceed the trimmed recording"
        );
        end = q.end;
    }
    Ok(output.cues)
}
pub fn analyze(
    wav: &[u8],
    recognizer: Recognizer,
    dialog: &str,
    cancel: &AtomicBool,
) -> Result<Vec<VisemeSpan>> {
    analyze_with(&tool_path(), wav, recognizer, dialog, cancel)
}
pub fn analyze_with(
    tool: &std::path::Path,
    wav: &[u8],
    recognizer: Recognizer,
    dialog: &str,
    cancel: &AtomicBool,
) -> Result<Vec<VisemeSpan>> {
    let info = wav_info(wav)?;
    ensure!(dialog.len() <= 64000, "Dialog text exceeds 64 KiB");
    ensure!(
        !cancel.load(Ordering::Relaxed),
        "Lip-sync analysis cancelled"
    );
    let temp = crate::audio_import::Temp::new("speech")?;
    let input = temp.0.join("trim.wav");
    let output = temp.0.join("cues.json");
    let log = temp.0.join("analysis.log");
    std::fs::write(&input, wav)?;
    let mut cmd = Command::new(tool);
    cmd.args([
        "-f",
        "json",
        "-r",
        if recognizer == Recognizer::English {
            "pocketSphinx"
        } else {
            "phonetic"
        },
        "--extendedShapes",
        "GHX",
        "--machineReadable",
        "--threads",
        "2",
        "-o",
    ])
    .arg(&output);
    if !dialog.trim().is_empty() {
        let path = temp.0.join("dialog.txt");
        std::fs::write(&path, dialog)?;
        cmd.arg("--dialogFile").arg(path);
    }
    let mut child=crate::audio_import::Process(cmd.arg(input).stdin(Stdio::null()).stdout(Stdio::null()).stderr(std::fs::File::create(&log)?).spawn().context("Install Rhubarb Lip Sync or set RIG_LAB_RHUBARB; analyze locally without uploading audio")?);
    let result = crate::audio_import::wait(
        &mut child,
        cancel,
        Duration::from_secs(300),
        &[(&output, 8 * 1024 * 1024), (&log, 4 * 1024 * 1024)],
    );
    if let Err(e) = result {
        return Err(e.context(
            std::fs::read_to_string(log)
                .unwrap_or_default()
                .chars()
                .take(2000)
                .collect::<String>(),
        ));
    }
    parse(
        &std::fs::read(output)?,
        info.frames as f64 / info.rate as f64,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recognizer_json_keeps_visemes_and_rejects_bad_order_shape_and_time() {
        let spans=parse(br#"{"mouthCues":[{"start":0,"end":0.2,"value":"A"},{"start":0.2,"end":1,"value":"X"}]}"#,1.).unwrap();
        assert_eq!(spans[1].shape, Viseme::X);
        for b in [br#"{"mouthCues":[{"start":0,"end":2,"value":"A"}]}"#.as_slice(),br#"{"mouthCues":[{"start":0,"end":1,"value":"Q"}]}"#.as_slice(),br#"{"mouthCues":[{"start":0,"end":0.7,"value":"A"},{"start":0.5,"end":1,"value":"X"}]}"#.as_slice()] {assert!(parse(b,1.).is_err());}
    }
    #[test]
    fn pre_cancelled_recognition_never_launches_a_tool_or_changes_audio() {
        let wav = pcm16_wav(&[0; 100], 8000, 1).unwrap();
        let before = wav.clone();
        assert!(analyze(&wav, Recognizer::Phonetic, "", &AtomicBool::new(true)).is_err());
        assert_eq!(wav, before);
    }
}
