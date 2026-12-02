//! Native validation of every downloadable academy project, including migrated studies.
use anyhow::{Result, ensure};
use scene_core::{FrameTime, asset_hash};
use serde_json::json;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};
fn files(dir: &Path, result: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            files(&path, result)?
        } else if path.extension().is_some_and(|e| e == "riglab") {
            result.push(path)
        }
    }
    Ok(())
}
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().expect("academy dist directory"));
    let out = PathBuf::from(args.next().expect("validation report"));
    let mut paths = Vec::new();
    files(&dir.join("assets/projects"), &mut paths)?;
    files(&dir.join("assets/studies"), &mut paths)?;
    paths.sort();
    ensure!(paths.len() >= 73, "Missing native project downloads");
    let mut results = Vec::new();
    for path in paths {
        let before = std::fs::read(&path)?;
        let loaded = project_io::load(&path)?;
        let d = loaded.document;
        d.validate()?;
        let mut frames = BTreeSet::from([d.animation.shot.start, d.animation.shot.end - 1]);
        for track in d.animation.tracks.values() {
            for key in &track.keys {
                frames.insert(key.frame);
            }
        }
        for f in &frames {
            d.evaluate_frame(FrameTime::frame(*f))?;
        }
        ensure!(
            std::fs::read(&path)? == before,
            "Validation changed an input"
        );
        results.push(json!({"src":path.strip_prefix(&dir)?.to_string_lossy(),"sha256":asset_hash(&before),"name":d.name,"loadedSchema":d.version,"evaluatedFrames":frames.len(),"passed":true}));
    }
    std::fs::write(
        out,
        serde_json::to_vec_pretty(
            &json!({"version":env!("CARGO_PKG_VERSION"),"passed":true,"projects":results.len(),"method":"Native project_io::load, Document::validate and evaluate_frame at all saved key times plus shot endpoints; inputs remain byte-identical.","results":results}),
        )?,
    )?;
    println!("All native academy downloads loaded, validated and evaluated.");
    Ok(())
}
