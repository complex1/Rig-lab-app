use anyhow::Result;
use scene_core::*;
use std::{
    path::PathBuf,
    process::{Child, Command, Stdio},
};
#[derive(Default)]
pub struct AudioPlayer {
    child: Option<Child>,
    path: Option<PathBuf>,
    state: Option<(String, u64, u32)>,
}
impl AudioPlayer {
    pub fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        if let Some(p) = self.path.take() {
            let _ = std::fs::remove_file(p);
        }
        self.state = None;
    }
    pub fn sync(
        &mut self,
        doc: &Document,
        revision: u64,
        playing: bool,
        frame: u32,
    ) -> Result<bool> {
        if !playing || doc.media.clips.is_empty() {
            self.stop();
            return Ok(false);
        }
        if let Some(child) = &mut self.child
            && let Some(status) = child.try_wait()?
            && !status.success()
        {
            anyhow::bail!("Native audio player failed");
        }
        let restart = self.state.as_ref().is_none_or(|(id, rev, last)| {
            id != &doc.document_id
                || *rev != revision
                || frame < *last
                || frame.saturating_sub(*last) > 24
        });
        if restart {
            self.stop();
            let path =
                std::env::temp_dir().join(format!("rig-lab-audio-{}.wav", uuid::Uuid::new_v4()));
            std::fs::write(
                &path,
                doc.media
                    .mix(&doc.animation.shot, frame, doc.animation.shot.end)?,
            )?;
            self.path = Some(path.clone());
            self.child = Some(
                Command::new("/usr/bin/afplay")
                    .arg(path)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()?,
            );
        }
        self.state = Some((doc.document_id.clone(), revision, frame));
        Ok(restart)
    }
}
impl Drop for AudioPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}
