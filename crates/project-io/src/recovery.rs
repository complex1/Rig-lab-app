use crate::{RecoveryMetadata, load};
use anyhow::{Context, Result, ensure};
use scene_core::Document;
use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub struct RecoveryStore {
    writer: RecoveryWriter,
    lease: File,
    lease_path: PathBuf,
}
#[derive(Clone)]
pub struct RecoveryWriter {
    directory: PathBuf,
    session: String,
}
#[derive(Clone)]
pub struct RecoveryCandidate {
    pub path: PathBuf,
    pub name: String,
    pub document_id: String,
    pub metadata: RecoveryMetadata,
    pub used_previous: bool,
}
#[derive(Default)]
pub struct RecoveryScan {
    pub candidates: Vec<RecoveryCandidate>,
    pub problems: Vec<String>,
}

impl RecoveryStore {
    pub fn new(directory: &Path) -> Result<Self> {
        std::fs::create_dir_all(directory)?;
        let session = uuid::Uuid::new_v4().to_string();
        let lease_path = directory.join(format!("{session}.active"));
        let lease = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&lease_path)?;
        lease.try_lock()?;
        Ok(Self {
            writer: RecoveryWriter {
                directory: directory.to_path_buf(),
                session,
            },
            lease,
            lease_path,
        })
    }
    pub fn writer(&self) -> RecoveryWriter {
        self.writer.clone()
    }
    pub fn checkpoint(
        &self,
        document: &Document,
        original: Option<PathBuf>,
        revision: u64,
    ) -> Result<()> {
        self.writer.checkpoint(document, original, revision)
    }
    pub fn clear(&self, document_id: &str) -> Result<()> {
        self.writer.clear(document_id)
    }
    pub fn scan(&self) -> Result<RecoveryScan> {
        let mut scan = RecoveryScan::default();
        let mut slots: BTreeMap<(String, String), RecoveryCandidate> = BTreeMap::new();
        for entry in std::fs::read_dir(&self.writer.directory)? {
            let path = entry?.path();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if !name.ends_with(".autosave.riglab") && !name.ends_with(".previous.riglab") {
                continue;
            }
            let loaded = match load(&path) {
                Ok(project) => project,
                Err(error) => {
                    scan.problems
                        .push(format!("Kept unreadable recovery file {name}: {error:#}"));
                    continue;
                }
            };
            let Some(metadata) = loaded.recovery else {
                scan.problems
                    .push(format!("Recovery metadata missing in {name}"));
                continue;
            };
            let expected = self
                .writer
                .paths_for(&loaded.document.document_id, &metadata.session_id)?;
            if path != expected.0 && path != expected.1 {
                scan.problems
                    .push(format!("Recovery filename mismatch: {name}"));
                continue;
            }
            if metadata.session_id == self.writer.session {
                continue;
            }
            match self.session_active(&metadata.session_id) {
                Ok(true) => continue,
                Ok(false) => {}
                Err(error) => {
                    scan.problems
                        .push(format!("Could not inspect recovery session: {error:#}"));
                    continue;
                }
            }
            let key = (
                loaded.document.document_id.clone(),
                metadata.session_id.clone(),
            );
            let candidate = RecoveryCandidate {
                used_previous: path == expected.1,
                path,
                name: loaded.document.name,
                document_id: loaded.document.document_id,
                metadata,
            };
            if slots.get(&key).is_none_or(|old| {
                candidate.metadata.revision > old.metadata.revision
                    || candidate.metadata.revision == old.metadata.revision
                        && !candidate.used_previous
            }) {
                slots.insert(key, candidate);
            }
        }
        scan.candidates = slots.into_values().collect();
        scan.candidates
            .sort_by_key(|candidate| std::cmp::Reverse(candidate.metadata.created_unix_ms));
        Ok(scan)
    }
    fn session_active(&self, session: &str) -> Result<bool> {
        let path = self.writer.directory.join(format!("{session}.active"));
        if !path.exists() {
            return Ok(false);
        }
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        Ok(file.try_lock().is_err())
    }
    pub fn discard(&self, candidate: &RecoveryCandidate) -> Result<()> {
        ensure!(
            !self.session_active(&candidate.metadata.session_id)?,
            "This recovery belongs to an active editor window"
        );
        let (current, previous) = self
            .writer
            .paths_for(&candidate.document_id, &candidate.metadata.session_id)?;
        remove_if_present(&current)?;
        remove_if_present(&previous)?;
        Ok(())
    }
}
impl Drop for RecoveryStore {
    fn drop(&mut self) {
        let _ = self.lease.unlock();
        let _ = std::fs::remove_file(&self.lease_path);
    }
}
impl RecoveryWriter {
    fn paths_for(&self, document_id: &str, session: &str) -> Result<(PathBuf, PathBuf)> {
        uuid::Uuid::parse_str(document_id)?;
        uuid::Uuid::parse_str(session)?;
        let stem = format!("{document_id}-{session}");
        Ok((
            self.directory.join(format!("{stem}.autosave.riglab")),
            self.directory.join(format!("{stem}.previous.riglab")),
        ))
    }
    pub fn checkpoint(
        &self,
        document: &Document,
        original: Option<PathBuf>,
        revision: u64,
    ) -> Result<()> {
        let (current, previous) = self.paths_for(&document.document_id, &self.session)?;
        if current.exists() && load(&current).is_ok() {
            let bytes = std::fs::read(&current)?;
            crate::package::atomic_write(&previous, |file| {
                use std::io::Write;
                file.write_all(&bytes)?;
                Ok(())
            })?;
        }
        let created_unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)?
            .as_millis()
            .try_into()
            .context("Timestamp overflow")?;
        crate::package::save_with_recovery(
            &current,
            document,
            Some(RecoveryMetadata {
                session_id: self.session.clone(),
                original_path: original,
                revision,
                created_unix_ms,
            }),
        )
    }
    pub fn clear(&self, document_id: &str) -> Result<()> {
        let (current, previous) = self.paths_for(document_id, &self.session)?;
        remove_if_present(&current)?;
        remove_if_present(&previous)?;
        Ok(())
    }
}
fn remove_if_present(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

pub fn default_recovery_directory() -> PathBuf {
    let base = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    if cfg!(target_os = "macos") {
        base.join("Library/Application Support/Rig Lab/Recovery")
    } else {
        base.join(".local/share/rig-lab/recovery")
    }
}
