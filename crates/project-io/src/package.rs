use anyhow::{Context, Result, ensure};
use scene_core::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{File, OpenOptions},
    io::{Read, Seek, Write},
    path::{Path, PathBuf},
};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

const MANIFEST_LIMIT: u64 = 16 * 1024 * 1024;
const PACKAGE_LIMIT: u64 = 160 * 1024 * 1024;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecoveryMetadata {
    pub session_id: String,
    pub original_path: Option<PathBuf>,
    pub revision: u64,
    pub created_unix_ms: u64,
}
#[derive(Clone, Serialize, Deserialize)]
struct Blob {
    path: String,
    sha256: String,
    length: u64,
}
#[derive(Serialize, Deserialize)]
struct Manifest {
    format: String,
    format_version: u32,
    document: Document,
    source: Option<Blob>,
    assets: BTreeMap<String, Blob>,
    #[serde(default)]
    audio: BTreeMap<String, Blob>,
    #[serde(default)]
    originals: BTreeMap<String, Blob>,
    #[serde(default)]
    raster: BTreeMap<NodeId, BTreeMap<u32, Blob>>,
    recovery: Option<RecoveryMetadata>,
}
pub struct LoadedProject {
    pub document: Document,
    pub migrated: bool,
    pub recovery: Option<RecoveryMetadata>,
}

pub fn save(path: &Path, doc: &Document) -> Result<()> {
    save_with_recovery(path, doc, None)
}
pub fn fingerprint(path: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 65536];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hash.finalize()))
}
pub(crate) fn save_with_recovery(
    path: &Path,
    doc: &Document,
    recovery: Option<RecoveryMetadata>,
) -> Result<()> {
    ensure!(
        doc.assets.len()
            + doc.media.audio.len()
            + doc.media.originals.len()
            + 1
            + usize::from(!doc.source_svg.is_empty())
            <= 10_000,
        "Project has too many packaged assets"
    );
    doc.validate()?;
    atomic_write(path, |file| write_archive(file, doc, recovery))
}

pub(crate) fn atomic_write(path: &Path, write: impl FnOnce(&mut File) -> Result<()>) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    ensure!(parent.is_dir(), "Save destination folder does not exist");
    let basename = path
        .file_name()
        .context("Project file has no name")?
        .to_string_lossy();
    let temp = parent.join(format!(".{basename}.{}.tmp", uuid::Uuid::new_v4()));
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    let cleanup = Cleanup(temp.clone());
    let mut file = OpenOptions::new()
        .write(true)
        .read(true)
        .create_new(true)
        .open(&temp)?;
    write(&mut file)?;
    file.flush()?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&temp, path)
        .with_context(|| format!("Could not replace {}", path.display()))?;
    drop(cleanup);
    // Persist the directory entry as well as the file contents on the tested macOS filesystem.
    File::open(parent)?.sync_all()?;
    Ok(())
}

fn write_archive<W: Write + Seek>(
    writer: W,
    doc: &Document,
    recovery: Option<RecoveryMetadata>,
) -> Result<()> {
    let mut manifest = Manifest {
        format: "rig-lab-project".into(),
        format_version: 2,
        document: doc.clone(),
        source: None,
        assets: BTreeMap::new(),
        audio: BTreeMap::new(),
        originals: BTreeMap::new(),
        raster: BTreeMap::new(),
        recovery,
    };
    let mut archive = ZipWriter::new(writer);
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .unix_permissions(0o600);
    if !doc.source_svg.is_empty() {
        let hash = asset_hash(doc.source_svg.as_bytes());
        let path = format!("sources/{hash}.svg");
        archive.start_file(&path, options)?;
        archive.write_all(doc.source_svg.as_bytes())?;
        manifest.source = Some(Blob {
            path,
            sha256: hash,
            length: doc.source_svg.len() as u64,
        });
    }
    manifest.document.source_svg.clear();
    for (id, asset) in &doc.assets {
        let path = format!("assets/{id}.png");
        archive.start_file(&path, options)?;
        archive.write_all(&asset.bytes)?;
        manifest.assets.insert(
            id.clone(),
            Blob {
                path,
                sha256: id.clone(),
                length: asset.bytes.len() as u64,
            },
        );
        manifest.document.assets.get_mut(id).unwrap().bytes.clear();
    }
    for (id, asset) in &doc.media.audio {
        let path = format!("audio/{id}.wav");
        archive.start_file(&path, options)?;
        archive.write_all(&asset.bytes)?;
        manifest.audio.insert(
            id.clone(),
            Blob {
                path,
                sha256: id.clone(),
                length: asset.bytes.len() as u64,
            },
        );
        manifest
            .document
            .media
            .audio
            .get_mut(id)
            .unwrap()
            .bytes
            .clear();
    }
    for (id, asset) in &doc.media.originals {
        let path = format!("originals/{id}.bin");
        archive.start_file(&path, options)?;
        archive.write_all(&asset.bytes)?;
        manifest.originals.insert(
            id.clone(),
            Blob {
                path,
                sha256: id.clone(),
                length: asset.bytes.len() as u64,
            },
        );
        manifest
            .document
            .media
            .originals
            .get_mut(id)
            .unwrap()
            .bytes
            .clear();
    }
    let mut surfaces = Vec::new();
    doc.root.visit(0, &mut |n, _| {
        if let Content::Raster { surface } = &n.content {
            surfaces.push((n.id, surface.tiles.clone()));
        }
    });
    let mut written = BTreeSet::new();
    let mut raster_payload = 0usize;
    for (node, tiles) in surfaces {
        let mut blobs = BTreeMap::new();
        for (key, tile) in tiles {
            let hash = asset_hash(&tile);
            let path = format!("raster/{hash}.rgba");
            if written.insert(hash.clone()) {
                archive.start_file(&path, options)?;
                archive.write_all(&tile)?;
                raster_payload += tile.len();
            }
            blobs.insert(
                key,
                Blob {
                    path,
                    sha256: hash,
                    length: tile.len() as u64,
                },
            );
        }
        manifest.raster.insert(node, blobs);
        if let Content::Raster { surface } =
            &mut manifest.document.root.find_mut(node).unwrap().content
        {
            for tile in surface.tiles.values_mut() {
                *tile = std::sync::Arc::new(Vec::new());
            }
        }
    }
    ensure!(
        written.len()
            + doc.assets.len()
            + doc.media.audio.len()
            + doc.media.originals.len()
            + 1
            + usize::from(!doc.source_svg.is_empty())
            <= 10_000,
        "Project has too many packaged image/audio/raster assets"
    );
    let bytes = serde_json::to_vec(&manifest)?;
    ensure!(
        bytes.len() as u64 <= MANIFEST_LIMIT,
        "Project manifest exceeds 16 MB"
    );
    let payload = doc.source_svg.len()
        + doc.assets.values().map(|a| a.bytes.len()).sum::<usize>()
        + doc
            .media
            .audio
            .values()
            .map(|a| a.bytes.len())
            .sum::<usize>()
        + doc
            .media
            .originals
            .values()
            .map(|a| a.bytes.len())
            .sum::<usize>()
        + bytes.len()
        + raster_payload;
    ensure!(
        payload as u64 <= PACKAGE_LIMIT - 4 * 1024 * 1024,
        "Combined project payload exceeds 156 MB"
    );
    archive.start_file("manifest.json", options)?;
    archive.write_all(&bytes)?;
    archive.finish()?;
    Ok(())
}

fn read_entry<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    name: &str,
    limit: u64,
) -> Result<Vec<u8>> {
    let file = archive
        .by_name(name)
        .with_context(|| format!("Project is missing {name}"))?;
    ensure!(
        file.size() <= limit,
        "Project entry {name} exceeds its size limit"
    );
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= limit,
        "Project entry exceeds its decompression limit"
    );
    Ok(bytes)
}

fn verify_blob<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    blob: &Blob,
    limit: u64,
) -> Result<Vec<u8>> {
    ensure!(blob.length <= limit, "Asset exceeds the project limit");
    let bytes = read_entry(archive, &blob.path, limit)?;
    ensure!(
        bytes.len() as u64 == blob.length && asset_hash(&bytes) == blob.sha256,
        "Checksum mismatch for {}",
        blob.path
    );
    Ok(bytes)
}

pub fn load(path: &Path) -> Result<LoadedProject> {
    ensure!(
        std::fs::metadata(path)?.len() <= PACKAGE_LIMIT,
        "Project file exceeds 160 MB"
    );
    let mut file = File::open(path)?;
    let mut signature = [0u8; 2];
    let read = file.read(&mut signature)?;
    std::io::Seek::rewind(&mut file)?;
    if read < 2 || signature != *b"PK" {
        let mut bytes = Vec::new();
        file.take(MANIFEST_LIMIT + 1).read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() as u64 <= MANIFEST_LIMIT,
            "JSON project exceeds 16 MB"
        );
        let (document, migrated) = crate::legacy::migrate_json(&bytes)?;
        return Ok(LoadedProject {
            document,
            migrated,
            recovery: None,
        });
    }
    let mut archive = ZipArchive::new(file).context("Project archive is corrupt or incomplete")?;
    ensure!(archive.len() <= 10_000, "Project contains too many entries");
    let mut names = BTreeSet::new();
    let mut total = 0u64;
    for index in 0..archive.len() {
        let entry = archive.by_index(index)?;
        ensure!(
            names.insert(entry.name()?.into_owned()),
            "Duplicate project archive entry"
        );
        total = total
            .checked_add(entry.size())
            .context("Project size overflow")?;
        ensure!(
            total <= PACKAGE_LIMIT,
            "Project decompressed size exceeds 160 MB"
        );
    }
    let mut manifest: Manifest =
        serde_json::from_slice(&read_entry(&mut archive, "manifest.json", MANIFEST_LIMIT)?)
            .context("Project manifest is invalid")?;
    ensure!(
        manifest.format == "rig-lab-project" && manifest.format_version == 2,
        "Unsupported package version; the original file has not been changed"
    );
    ensure!(
        manifest.document.source_svg.is_empty()
            && manifest
                .document
                .assets
                .values()
                .all(|asset| asset.bytes.is_empty()),
        "Manifest must refer to packaged assets"
    );
    ensure!(
        manifest
            .document
            .media
            .audio
            .values()
            .all(|a| a.bytes.is_empty()),
        "Manifest must refer to packaged audio"
    );
    let mut expected = BTreeSet::from(["manifest.json".to_string()]);
    if let Some(source) = &manifest.source {
        ensure!(
            source.path == format!("sources/{}.svg", source.sha256)
                && source.sha256.len() == 64
                && source.sha256.bytes().all(|b| b.is_ascii_hexdigit()),
            "Invalid source asset reference"
        );
        expected.insert(source.path.clone());
        manifest.document.source_svg =
            String::from_utf8(verify_blob(&mut archive, source, 8 * 1024 * 1024)?)?;
    }
    ensure!(
        manifest.assets.len() == manifest.document.assets.len(),
        "Asset inventory does not match the scene"
    );
    for (id, blob) in &manifest.assets {
        ensure!(
            id == &blob.sha256
                && id.len() == 64
                && id.bytes().all(|b| b.is_ascii_hexdigit())
                && blob.path == format!("assets/{id}.png"),
            "Invalid image asset reference"
        );
        expected.insert(blob.path.clone());
        manifest
            .document
            .assets
            .get_mut(id)
            .context("Missing asset record")?
            .bytes = verify_blob(&mut archive, blob, 32 * 1024 * 1024)?;
    }
    ensure!(
        manifest.audio.len() == manifest.document.media.audio.len(),
        "Audio inventory mismatch"
    );
    for (id, blob) in &manifest.audio {
        ensure!(
            id == &blob.sha256
                && id.len() == 64
                && id.bytes().all(|b| b.is_ascii_hexdigit())
                && blob.path == format!("audio/{id}.wav"),
            "Invalid audio path"
        );
        expected.insert(blob.path.clone());
        manifest
            .document
            .media
            .audio
            .get_mut(id)
            .context("Missing audio record")?
            .bytes = verify_blob(&mut archive, blob, 64 * 1024 * 1024)?;
    }
    ensure!(
        manifest.originals.len() == manifest.document.media.originals.len(),
        "Original media inventory mismatch"
    );
    for (id, blob) in &manifest.originals {
        ensure!(
            id == &blob.sha256
                && id.len() == 64
                && id.bytes().all(|b| b.is_ascii_hexdigit())
                && blob.path == format!("originals/{id}.bin"),
            "Invalid original media path"
        );
        expected.insert(blob.path.clone());
        manifest
            .document
            .media
            .originals
            .get_mut(id)
            .context("Missing original media record")?
            .bytes = verify_blob(&mut archive, blob, 128 * 1024 * 1024)?;
    }
    let mut raster_nodes = BTreeSet::new();
    manifest.document.root.visit(0, &mut |n, _| {
        if matches!(n.content, Content::Raster { .. }) {
            raster_nodes.insert(n.id);
        }
    });
    ensure!(
        raster_nodes.iter().eq(manifest.raster.keys()),
        "Raster layer inventory mismatch"
    );
    let mut tiles = BTreeMap::<String, std::sync::Arc<Vec<u8>>>::new();
    for (node, blobs) in &manifest.raster {
        let Content::Raster { surface } = &mut manifest
            .document
            .root
            .find_mut(*node)
            .context("Missing raster layer")?
            .content
        else {
            anyhow::bail!("Raster record does not refer to a paint layer");
        };
        ensure!(
            surface.tiles.keys().eq(blobs.keys()) && surface.tiles.values().all(|t| t.is_empty()),
            "Raster tile inventory mismatch or inline payload"
        );
        for (key, blob) in blobs {
            ensure!(
                blob.sha256.len() == 64
                    && blob
                        .sha256
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                    && blob.path == format!("raster/{}.rgba", blob.sha256)
                    && blob.length == RASTER_TILE_BYTES as u64,
                "Invalid raster tile reference"
            );
            expected.insert(blob.path.clone());
            let tile = if let Some(tile) = tiles.get(&blob.sha256) {
                tile.clone()
            } else {
                let tile =
                    std::sync::Arc::new(verify_blob(&mut archive, blob, RASTER_TILE_BYTES as u64)?);
                tiles.insert(blob.sha256.clone(), tile.clone());
                tile
            };
            surface.tiles.insert(*key, tile);
        }
    }
    ensure!(
        expected == names,
        "Project archive contains unexpected or unsafe entries"
    );
    if let Some(recovery) = &manifest.recovery {
        uuid::Uuid::parse_str(&recovery.session_id).context("Invalid recovery session")?;
    }
    let migrated = crate::legacy::upgrade_document(&mut manifest.document)?;
    manifest.document.validate()?;
    Ok(LoadedProject {
        document: manifest.document,
        migrated,
        recovery: manifest.recovery,
    })
}
