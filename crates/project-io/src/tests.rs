use crate::*;
use anyhow::Result;
use scene_core::*;
use std::{
    fs::File,
    io::{Read, Write},
    path::PathBuf,
};

#[test]
fn frame_by_frame_timing_and_independent_text_raster_cells_roundtrip_and_recover() {
    let temp = Temp::new();
    let mut d = Document::new("Sheet storage", 128, 96).unwrap();
    let root = d.root.id;
    let mut h = History::default();
    h.execute(
        &mut d,
        "Drawing",
        ArtEdit::NewDrawing {
            parent: root,
            name: "Actor".into(),
        }
        .into(),
    )
    .unwrap();
    let drawing = *d.artwork.drawings.keys().next().unwrap();
    h.execute(
        &mut d,
        "Cell",
        ArtEdit::NewCell {
            drawing,
            frame: 0,
            copy: None,
        }
        .into(),
    )
    .unwrap();
    let cell = d.artwork.drawings[&drawing]
        .sample(FrameTime::frame(0))
        .unwrap();
    h.execute(
        &mut d,
        "Pixels",
        RasterEdit::New {
            parent: cell,
            name: "Paint".into(),
            width: 64,
            height: 64,
        }
        .into(),
    )
    .unwrap();
    let node = d.root.find(cell).unwrap().children().unwrap()[0].id;
    let Content::Raster { surface } = &d.root.find(node).unwrap().content else {
        panic!()
    };
    let stroke = RasterStroke::begin(
        surface,
        RasterBrush::default(),
        InkSample {
            position: [20., 20.],
            pressure: 1.,
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Paint",
        RasterEdit::Paint {
            node,
            change: stroke.change(),
        }
        .into(),
    )
    .unwrap();
    let curve = DrawingShape::Rectangle {
        from: [5., 5.],
        to: [20., 20.],
    }
    .curve()
    .unwrap();
    let text = PreparedText {
        object: TextObject {
            source: TextSource::default(),
            fonts: vec![TextFont {
                family: "Stored fixture".into(),
                fingerprint: asset_hash(b"font"),
                index: 0,
            }],
            layout_size: [20., 20.],
            glyph_count: 1,
            missing_glyphs: 0,
            warnings: vec![],
            outline_hash: text_curve_hash(&curve),
        },
        curve,
    };
    h.execute(
        &mut d,
        "Text",
        TextEdit::Create {
            parent: cell,
            position: [0., 0.],
            text,
            color: [0., 0., 0., 1.],
        }
        .into(),
    )
    .unwrap();
    h.execute(
        &mut d,
        "Copies",
        ExposureEdit::NewCells {
            drawings: vec![drawing],
            start: 2,
            end: 6,
            step: 2,
            duplicate: true,
        }
        .into(),
    )
    .unwrap();
    assert_eq!(d.artwork.texts.len(), 3);
    let frames: Vec<_> = (0..9)
        .map(|f| d.artwork.drawings[&drawing].sample(FrameTime::frame(f)))
        .collect();
    let path = temp.0.join("sheet.riglab");
    save(&path, &d).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let loaded = load(&path).unwrap();
    assert!(!loaded.migrated);
    assert_eq!(loaded.document, d);
    assert_eq!(
        (0..9)
            .map(|f| loaded.document.artwork.drawings[&drawing].sample(FrameTime::frame(f)))
            .collect::<Vec<_>>(),
        frames
    );
    let dir = temp.0.join("recovery");
    let store = RecoveryStore::new(&dir).unwrap();
    store
        .checkpoint(&d, Some(path.clone()), h.revision())
        .unwrap();
    drop(store);
    let store = RecoveryStore::new(&dir).unwrap();
    let recovered = store.scan().unwrap().candidates.remove(0);
    assert_eq!(load(&recovered.path).unwrap().document, d);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn frozen_schema13_preserves_topology_and_raster_while_adding_empty_text_inventory() {
    let temp = Temp::new();
    let path = temp.0.join("topology.riglab");
    let original = include_bytes!("../../../fixtures/legacy-v13.riglab");
    std::fs::write(&path, original).unwrap();
    let loaded = load(&path).unwrap();
    assert!(loaded.migrated);
    assert_eq!(loaded.document.version, 20);
    assert!(loaded.document.artwork.texts.is_empty());
    assert!(
        loaded
            .document
            .geometries
            .values()
            .any(|g| !g.points.is_empty())
    );
    assert!(
        loaded
            .document
            .root
            .children()
            .unwrap()
            .iter()
            .any(|n| matches!(n.content, Content::Raster { .. }))
    );
    assert_eq!(std::fs::read(path).unwrap(), original);
}

#[test]
fn editable_text_cache_roundtrips_and_recovers_without_local_fonts_or_font_blobs() {
    let temp = Temp::new();
    let mut doc = Document::new("Portable text", 300, 200).unwrap();
    let curve = DrawingShape::Rectangle {
        from: [0., 0.],
        to: [100., 40.],
    }
    .curve()
    .unwrap();
    let text = PreparedText {
        object: TextObject {
            source: TextSource {
                text: "Café · 文".into(),
                family: "Unavailable source font".into(),
                ..Default::default()
            },
            fonts: vec![TextFont {
                family: "Unavailable source font".into(),
                fingerprint: asset_hash(b"not an embedded font"),
                index: 0,
            }],
            layout_size: [100., 60.],
            glyph_count: 8,
            missing_glyphs: 0,
            warnings: Vec::new(),
            outline_hash: text_curve_hash(&curve),
        },
        curve,
    };
    let parent = doc.root.id;
    History::default()
        .execute(
            &mut doc,
            "Text",
            TextEdit::Create {
                parent,
                position: [10., 20.],
                text,
                color: [0., 0., 0., 1.],
            }
            .into(),
        )
        .unwrap();
    let path = temp.0.join("text.riglab");
    save(&path, &doc).unwrap();
    let loaded = load(&path).unwrap();
    assert!(!loaded.migrated);
    assert_eq!(loaded.document, doc);
    let zip = zip::ZipArchive::new(File::open(&path).unwrap()).unwrap();
    assert_eq!(zip.len(), 1);
    let recovery_dir = temp.0.join("recovery");
    let store = RecoveryStore::new(&recovery_dir).unwrap();
    store.checkpoint(&doc, Some(path.clone()), 1).unwrap();
    drop(store);
    let store = RecoveryStore::new(&recovery_dir).unwrap();
    let recovered = store.scan().unwrap().candidates.remove(0);
    assert_eq!(load(&recovered.path).unwrap().document, doc);
    let mut old = doc.clone();
    old.version = 13;
    assert!(legacy::migrate_json(&serde_json::to_vec(&old).unwrap()).is_err());
    doc.artwork.texts.values_mut().next().unwrap().outline_hash = asset_hash(b"tampered");
    assert!(save(&temp.0.join("bad.riglab"), &doc).is_err());
}

fn painted_document() -> Document {
    let mut doc = Document::new("Raster storage", 128, 96).unwrap();
    let mut history = History::default();
    let parent = doc.root.id;
    history
        .execute(
            &mut doc,
            "Paint layer",
            RasterEdit::New {
                parent,
                name: "Paint".into(),
                width: 128,
                height: 96,
            }
            .into(),
        )
        .unwrap();
    let node = doc.root.children().unwrap()[0].id;
    let Content::Raster { surface } = &doc.root.find(node).unwrap().content else {
        panic!()
    };
    let stroke = RasterStroke::begin(
        surface,
        RasterBrush::default(),
        InkSample {
            position: [60., 40.],
            pressure: 0.8,
        },
    )
    .unwrap();
    history
        .execute(
            &mut doc,
            "Paint",
            RasterEdit::Paint {
                node,
                change: stroke.change(),
            }
            .into(),
        )
        .unwrap();
    history
        .execute(
            &mut doc,
            "Copy",
            Edit::DuplicateLayer {
                node,
                linked_geometry: false,
            },
        )
        .unwrap();
    doc
}
#[test]
fn raster_tiles_roundtrip_deduplicate_recover_and_reject_tampering() {
    let temp = Temp::new();
    let path = temp.0.join("paint.riglab");
    let doc = painted_document();
    save(&path, &doc).unwrap();
    let loaded = load(&path).unwrap();
    assert_eq!(loaded.document, doc);
    assert!(!loaded.migrated);
    let mut zip = zip::ZipArchive::new(File::open(&path).unwrap()).unwrap();
    let mut payloads = 0;
    for i in 0..zip.len() {
        if zip
            .by_index(i)
            .unwrap()
            .name()
            .unwrap()
            .starts_with("raster/")
        {
            payloads += 1;
        }
    }
    let Content::Raster { surface } = &doc.root.children().unwrap()[0].content else {
        panic!()
    };
    assert_eq!(payloads, surface.tiles.len());
    drop(zip);
    let recovery = RecoveryStore::new(&temp.0.join("recovery")).unwrap();
    recovery.checkpoint(&doc, Some(path.clone()), 1).unwrap();
    drop(recovery);
    let recovery = RecoveryStore::new(&temp.0.join("recovery")).unwrap();
    let recovered = recovery.scan().unwrap();
    assert_eq!(load(&recovered.candidates[0].path).unwrap().document, doc);
    rewrite(
        &path,
        |name, bytes| {
            if name.ends_with(".rgba") {
                bytes[300] ^= 1;
            }
        },
        None,
    )
    .unwrap();
    assert!(format!("{:#}", load(&path).err().unwrap()).contains("Checksum mismatch"));
}
#[test]
fn raster_inventory_inline_payload_and_oversized_canvases_are_rejected() {
    let temp = Temp::new();
    let path = temp.0.join("paint.riglab");
    let doc = painted_document();
    for kind in 0..3 {
        save(&path, &doc).unwrap();
        rewrite(
            &path,
            |name, bytes| {
                if name == "manifest.json" {
                    let mut value: serde_json::Value = serde_json::from_slice(bytes).unwrap();
                    if kind == 0 {
                        value["raster"] = serde_json::json!({});
                    } else {
                        let raster = &mut value["document"]["root"]["content"]["Group"]["children"]
                            [0]["content"]["Raster"]["surface"];
                        if kind == 1 {
                            let key = raster["tiles"]
                                .as_object()
                                .unwrap()
                                .keys()
                                .next()
                                .unwrap()
                                .clone();
                            raster["tiles"][key] = serde_json::json!([1]);
                        } else {
                            raster["width"] = 2049.into();
                        }
                    }
                    *bytes = serde_json::to_vec(&value).unwrap();
                }
            },
            None,
        )
        .unwrap();
        assert!(
            load(&path).is_err(),
            "Malformed raster inventory case {kind} loaded"
        );
    }
}
#[test]
fn frozen_schema12_migrates_without_touching_source_or_vector_identities() {
    let temp = Temp::new();
    let path = temp.0.join("old.riglab");
    let bytes = include_bytes!("../../../fixtures/legacy-v12.riglab");
    std::fs::write(&path, bytes).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut json = String::new();
    zip.by_name("manifest.json")
        .unwrap()
        .read_to_string(&mut json)
        .unwrap();
    let before: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(before["document"]["version"], 12);
    let loaded = load(&path).unwrap();
    assert!(loaded.migrated);
    assert_eq!(loaded.document.version, 20);
    let old: Document = serde_json::from_value(before["document"].clone()).unwrap();
    assert_eq!(loaded.document.root, old.root);
    assert_eq!(loaded.document.geometries, old.geometries);
    assert_eq!(loaded.document.ids, old.ids);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let new = temp.0.join("new.riglab");
    save(&new, &loaded.document).unwrap();
    assert!(!load(&new).unwrap().migrated);
    let mut wrong = serde_json::to_value(painted_document()).unwrap();
    wrong["version"] = 12.into();
    assert!(legacy::migrate_json(&serde_json::to_vec(&wrong).unwrap()).is_err());
}

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("rig-lab-tests-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn document() -> Document {
    let mut doc = Document::new("Packaged scene", 320, 240).unwrap();
    doc.source_svg =
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"320\" height=\"240\"/>".into();
    let geometry = doc
        .add_geometry(&Curve(vec![
            CurveCommand::Move([1. / 3., 2. / 3.]),
            CurveCommand::Line([20., 20.]),
        ]))
        .unwrap();
    let id = doc.ids.allocate().unwrap();
    doc.root.children_mut().unwrap().push(Node {
        id,
        source_id: "line".into(),
        name: "Line".into(),
        visible: true,
        locked: false,
        transform: IDENTITY,
        content: Content::Path {
            geometry,
            fill: None,
            outline: None,
            even_odd: false,
            stroke_first: false,
            bound: false,
        },
    });
    let png = include_bytes!("../../../fixtures/tile.png").to_vec();
    let hash = doc.add_png("Tile", png.clone()).unwrap();
    assert_eq!(hash, doc.add_png("Same tile", png).unwrap());
    for _ in 0..2 {
        let id = doc.ids.allocate().unwrap();
        doc.root.children_mut().unwrap().push(Node {
            id,
            source_id: String::new(),
            name: "Image".into(),
            visible: true,
            locked: false,
            transform: IDENTITY,
            content: Content::Image {
                asset: hash.clone(),
                width: 8,
                height: 8,
            },
        });
    }
    doc.validate().unwrap();
    doc
}

#[test]
fn package_round_trip_keeps_exact_ids_geometry_source_and_deduplicated_assets() {
    let temp = Temp::new();
    let path = temp.0.join("scene.riglab");
    let doc = document();
    save(&path, &doc).unwrap();
    let loaded = load(&path).unwrap();
    assert!(loaded.document == doc);
    assert!(!loaded.migrated);
    assert_eq!(loaded.document.assets.len(), 1);
    let mut archive = zip::ZipArchive::new(File::open(path).unwrap()).unwrap();
    let mut png_entries = 0;
    for i in 0..archive.len() {
        if archive
            .by_index(i)
            .unwrap()
            .name()
            .unwrap()
            .ends_with(".png")
        {
            png_entries += 1;
        }
    }
    assert_eq!(png_entries, 1);
}

#[test]
fn migration_loads_m0_json_without_modifying_original() {
    let temp = Temp::new();
    let old = temp.0.join("legacy.json");
    let bytes = include_bytes!("../../../fixtures/legacy-v1.riglab.json");
    std::fs::write(&old, bytes).unwrap();
    let loaded = load(&old).unwrap();
    assert!(loaded.migrated);
    assert_eq!(loaded.document.version, 20);
    assert_eq!(loaded.document.root.id, 35);
    assert_eq!(loaded.document.stats().0, 30);
    let current = temp.0.join("migrated.riglab");
    save(&current, &loaded.document).unwrap();
    assert!(load(&current).unwrap().document == loaded.document);
    assert_eq!(std::fs::read(old).unwrap(), bytes);
}

#[test]
fn schema11_migrates_without_source_changes_and_scale_keys_round_trip() {
    let temp = Temp::new();
    let mut d = document();
    d.version = 11;
    let source = temp.0.join("schema11.json");
    let bytes = serde_json::to_vec(&d).unwrap();
    std::fs::write(&source, &bytes).unwrap();
    let loaded = load(&source).unwrap();
    assert!(loaded.migrated);
    assert_eq!(loaded.document.version, 20);
    assert_eq!(std::fs::read(&source).unwrap(), bytes);
    let mut d = loaded.document;
    let id = d.root.children().unwrap()[0].id;
    let mut h = History::default();
    h.execute(
        &mut d,
        "Scale",
        Edit::SetAnimationKey {
            target: Channel::LayerScale(id),
            frame: 24,
            value: AnimValue::Vector([1.5, 0.8]),
            interpolation: Interpolation::Smooth,
        },
    )
    .unwrap();
    let project = temp.0.join("scale.riglab");
    save(&project, &d).unwrap();
    assert_eq!(load(&project).unwrap().document, d);
    let recovery = RecoveryStore::new(&temp.0.join("recovery")).unwrap();
    recovery
        .checkpoint(&d, Some(project), h.revision())
        .unwrap();
    drop(recovery);
    let scanner = RecoveryStore::new(&temp.0.join("recovery")).unwrap();
    let scan = scanner.scan().unwrap();
    assert_eq!(scan.candidates.len(), 1);
    assert_eq!(load(&scan.candidates[0].path).unwrap().document, d);
}

fn rewrite(
    path: &std::path::Path,
    mut edit: impl FnMut(&str, &mut Vec<u8>),
    extra: Option<(&str, &[u8])>,
) -> Result<()> {
    let mut archive = zip::ZipArchive::new(File::open(path)?)?;
    let mut entries = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name()?.into_owned();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        edit(&name, &mut bytes);
        entries.push((name, bytes));
    }
    drop(archive);
    let mut writer = zip::ZipWriter::new(File::create(path)?);
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, bytes) in entries {
        writer.start_file(name, options)?;
        writer.write_all(&bytes)?;
    }
    if let Some((name, bytes)) = extra {
        writer.start_file(name, options)?;
        writer.write_all(bytes)?;
    }
    writer.finish()?;
    Ok(())
}

#[test]
fn modified_asset_is_rejected_even_with_valid_zip_crc() {
    let temp = Temp::new();
    let path = temp.0.join("scene.riglab");
    save(&path, &document()).unwrap();
    rewrite(
        &path,
        |name, bytes| {
            if name.ends_with(".png") {
                bytes[25] ^= 1;
            }
        },
        None,
    )
    .unwrap();
    let error = load(&path).err().unwrap();
    assert!(format!("{error:#}").contains("Checksum mismatch"));
}

#[test]
fn future_versions_and_unsafe_extra_entries_are_rejected() {
    let temp = Temp::new();
    let path = temp.0.join("scene.riglab");
    save(&path, &document()).unwrap();
    rewrite(
        &path,
        |name, bytes| {
            if name == "manifest.json" {
                let mut v: serde_json::Value = serde_json::from_slice(bytes).unwrap();
                v["format_version"] = 99.into();
                *bytes = serde_json::to_vec(&v).unwrap();
            }
        },
        None,
    )
    .unwrap();
    assert!(load(&path).is_err());
    save(&path, &document()).unwrap();
    rewrite(&path, |_, _| {}, Some(("../outside", b"never extracted"))).unwrap();
    assert!(load(&path).is_err());
    assert!(!temp.0.parent().unwrap().join("outside").exists());
}

#[test]
fn interrupted_save_keeps_previous_project_and_cleans_its_temporary_file() {
    let temp = Temp::new();
    let path = temp.0.join("scene.riglab");
    let doc = document();
    save(&path, &doc).unwrap();
    let original = std::fs::read(&path).unwrap();
    let failed = crate::package::atomic_write(&path, |file| {
        file.write_all(b"incomplete new project")?;
        anyhow::bail!("simulated write interruption")
    });
    assert!(failed.is_err());
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert!(load(&path).unwrap().document == doc);
    assert_eq!(std::fs::read_dir(&temp.0).unwrap().count(), 1);
}

#[test]
fn deleting_images_and_undo_restore_the_required_asset() {
    let mut doc = document();
    let before = doc.clone();
    let ids: Vec<_> = doc
        .root
        .children()
        .unwrap()
        .iter()
        .filter(|n| matches!(n.content, Content::Image { .. }))
        .map(|n| n.id)
        .collect();
    let mut history = History::default();
    history
        .execute(
            &mut doc,
            "Delete images",
            Edit::Batch(
                ids.into_iter()
                    .map(|node| Edit::DeleteLayer { node })
                    .collect(),
            ),
        )
        .unwrap();
    assert!(doc.assets.is_empty());
    history.undo(&mut doc).unwrap();
    assert!(doc == before);
    doc.validate().unwrap();
}

#[test]
fn active_sessions_are_not_offered_as_crash_recovery() {
    let temp = Temp::new();
    let active = RecoveryStore::new(&temp.0).unwrap();
    let doc = document();
    active.checkpoint(&doc, None, 1).unwrap();
    let observer = RecoveryStore::new(&temp.0).unwrap();
    assert!(observer.scan().unwrap().candidates.is_empty());
    drop(active);
    assert_eq!(observer.scan().unwrap().candidates.len(), 1);
}

#[test]
fn corrupt_latest_checkpoint_falls_back_to_previous_valid_generation() {
    let temp = Temp::new();
    let store = RecoveryStore::new(&temp.0).unwrap();
    let mut doc = document();
    store.checkpoint(&doc, None, 1).unwrap();
    doc.name = "Latest".into();
    store.checkpoint(&doc, None, 2).unwrap();
    drop(store);
    let observer = RecoveryStore::new(&temp.0).unwrap();
    let latest = observer.scan().unwrap().candidates.remove(0);
    assert_eq!(latest.metadata.revision, 2);
    std::fs::write(&latest.path, b"interrupted autosave").unwrap();
    let scan = observer.scan().unwrap();
    assert_eq!(scan.candidates.len(), 1);
    assert!(scan.candidates[0].used_previous);
    assert_eq!(scan.candidates[0].metadata.revision, 1);
    assert!(!scan.problems.is_empty());
}

#[test]
fn two_windows_do_not_clear_each_others_recovery_and_original_is_untouched() {
    let temp = Temp::new();
    let original = temp.0.join("original.riglab");
    let mut doc = document();
    save(&original, &doc).unwrap();
    let original_bytes = std::fs::read(&original).unwrap();
    let directory = temp.0.join("recovery");
    let a = RecoveryStore::new(&directory).unwrap();
    let b = RecoveryStore::new(&directory).unwrap();
    doc.name = "Recovered edits".into();
    a.checkpoint(&doc, Some(original.clone()), 1).unwrap();
    b.checkpoint(&doc, Some(original.clone()), 2).unwrap();
    a.clear(&doc.document_id).unwrap();
    drop(b);
    let candidates = a.scan().unwrap().candidates;
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].metadata.revision, 2);
    assert_eq!(candidates[0].metadata.original_path, Some(original.clone()));
    assert_eq!(
        load(&candidates[0].path).unwrap().document.name,
        "Recovered edits"
    );
    assert_eq!(std::fs::read(&original).unwrap(), original_bytes);
    a.discard(&candidates[0]).unwrap();
    assert!(a.scan().unwrap().candidates.is_empty());
}

#[test]
fn authored_bones_weights_keys_and_recovery_round_trip() {
    let temp = Temp::new();
    let mut doc = document();
    let mut history = History::default();
    let node = doc.root.children().unwrap()[0].id;
    let bone = doc.ids.next;
    history
        .execute(
            &mut doc,
            "Bone",
            Edit::CreateBone {
                parent: None,
                head: [0., 0.],
                tip: [50., 20.],
                name: "Custom root".into(),
            },
        )
        .unwrap();
    let binding = doc.auto_binding(node, vec![bone]).unwrap();
    history
        .execute(
            &mut doc,
            "Bind",
            Edit::SetSkinBinding {
                node,
                binding: Some(binding),
            },
        )
        .unwrap();
    history
        .execute(
            &mut doc,
            "Pose",
            Edit::SetBonePose(std::collections::BTreeMap::from([(bone, 0.7)])),
        )
        .unwrap();
    let pose = doc.skeleton.pose.clone();
    history
        .execute(
            &mut doc,
            "Key",
            Edit::SetBoneKey {
                frame: 24,
                pose: Some(pose),
            },
        )
        .unwrap();
    let path = temp.0.join("authored.riglab");
    save(&path, &doc).unwrap();
    let loaded = load(&path).unwrap();
    assert!(!loaded.migrated);
    assert_eq!(loaded.document, doc);
    let directory = temp.0.join("recovery");
    let store = RecoveryStore::new(&directory).unwrap();
    store
        .checkpoint(&doc, Some(path), history.revision())
        .unwrap();
    drop(store);
    let reader = RecoveryStore::new(&directory).unwrap();
    let scan = reader.scan().unwrap();
    assert_eq!(scan.candidates.len(), 1);
    assert_eq!(load(&scan.candidates[0].path).unwrap().document, doc);
}
#[test]
fn m1_package_migrates_geometry_and_spatial_weights_without_touching_original() {
    let temp = Temp::new();
    let bytes = include_bytes!("../../../fixtures/legacy-v2.riglab");
    let path = temp.0.join("m1.riglab");
    std::fs::write(&path, bytes).unwrap();
    let loaded = load(&path).unwrap();
    assert!(loaded.migrated);
    let doc = loaded.document;
    assert_eq!(doc.version, 20);
    assert_eq!(doc.skeleton.bones.len(), 2);
    let mut original = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut manifest = String::new();
    original
        .by_name("manifest.json")
        .unwrap()
        .read_to_string(&mut manifest)
        .unwrap();
    let value: serde_json::Value = serde_json::from_str(&manifest).unwrap();
    assert_eq!(
        serde_json::to_value(&doc.geometries).unwrap(),
        value["document"]["geometries"]
    );
    assert_eq!(
        doc.animation.tracks.values().next().unwrap().keys.len(),
        value["document"]["keys"].as_array().unwrap().len()
    );
    let ids: Vec<_> = doc.skeleton.bones.keys().copied().collect();
    let pose = std::collections::BTreeMap::from([(ids[0], 0.4), (ids[1], -1.1)]);
    let matrices = doc.skeleton.skin_matrices(&pose).unwrap();
    for (node, binding) in &doc.skeleton.bindings {
        assert!(matches!(binding, Binding::LegacySpatial { .. }));
        let Content::Path { geometry, .. } = doc.root.find(*node).unwrap().content else {
            panic!()
        };
        let world = doc.world_transform(*node).unwrap();
        let skin = Skin {
            geometry: &doc.geometries[&geometry],
            binding,
            world,
            matrices: &matrices,
        };
        for (id, p) in &skin.geometry.points {
            let old = doc.rig.deform(
                world * point(p.position),
                Pose {
                    shoulder: 0.4,
                    elbow: -1.1,
                },
            );
            assert!((skin.point(*id) - old).hypot() < 1e-8);
        }
    }
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
#[test]
fn dangling_bone_and_point_bindings_in_packages_are_rejected() {
    let temp = Temp::new();
    let mut doc = document();
    let bone = doc.ids.allocate().unwrap();
    doc.skeleton.bones.insert(
        bone,
        Bone {
            id: bone,
            name: "Bone".into(),
            parent: None,
            origin: [0., 0.],
            angle: 0.,
            length: 50.,
            limits: None,
        },
    );
    let node = doc.root.children().unwrap()[0].id;
    let binding = doc.auto_binding(node, vec![bone]).unwrap();
    doc.skeleton.bindings.insert(node, binding);
    let path = temp.0.join("invalid.riglab");
    save(&path, &doc).unwrap();
    rewrite(
        &path,
        |name, data| {
            if name == "manifest.json" {
                let mut value: serde_json::Value = serde_json::from_slice(data).unwrap();
                value["document"]["skeleton"]["bones"] = serde_json::json!({});
                *data = serde_json::to_vec(&value).unwrap();
            }
        },
        None,
    )
    .unwrap();
    assert!(load(&path).is_err());
    if let Binding::Weighted { weights, .. } = doc.skeleton.bindings.get_mut(&node).unwrap() {
        weights.insert(999999, vec![Influence { bone, weight: 1. }]);
    }
    assert!(save(&path, &doc).is_err());
}

#[test]
fn m2_pose_tracks_migrate_to_typed_channels_with_identical_samples() {
    let temp = Temp::new();
    let bytes = include_bytes!("../../../fixtures/legacy-v3.riglab");
    let path = temp.0.join("m2.riglab");
    std::fs::write(&path, bytes).unwrap();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut data = String::new();
    archive
        .by_name("manifest.json")
        .unwrap()
        .read_to_string(&mut data)
        .unwrap();
    let value: serde_json::Value = serde_json::from_str(&data).unwrap();
    let original: Document = serde_json::from_value(value["document"].clone()).unwrap();
    let loaded = load(&path).unwrap();
    assert!(loaded.migrated);
    assert_eq!(loaded.document.version, 20);
    assert!(loaded.document.skeleton.keys.is_empty());
    assert_eq!(loaded.document.geometries, original.geometries);
    for frame in [0, 1, 18, 24, 48, 71, 72, 119] {
        assert_eq!(
            loaded
                .document
                .evaluate_frame(FrameTime::frame(frame))
                .unwrap()
                .pose,
            original.skeleton.sample(frame as f64)
        );
    }
    assert_eq!(std::fs::read(path).unwrap(), bytes);
    let new = temp.0.join("m3.riglab");
    save(&new, &loaded.document).unwrap();
    let reopened = load(&new).unwrap();
    assert!(!reopened.migrated);
    assert_eq!(reopened.document, loaded.document);
}
#[test]
fn typed_animation_channels_and_shot_survive_package_and_recovery() {
    let temp = Temp::new();
    let mut doc = document();
    let node = doc.root.children().unwrap()[0].id;
    let mut history = History::default();
    for (frame, value) in [(0, [0., 0.]), (119, [30., 40.])] {
        history
            .execute(
                &mut doc,
                "Key",
                Edit::SetAnimationKey {
                    target: Channel::LayerPosition(node),
                    frame,
                    value: AnimValue::Vector(value),
                    interpolation: Interpolation::Linear,
                },
            )
            .unwrap();
    }
    history
        .execute(
            &mut doc,
            "Shot",
            Edit::SetShot(Shot {
                start: 0,
                end: 120,
                fps_num: 24000,
                fps_den: 1001,
            }),
        )
        .unwrap();
    let path = temp.0.join("animation.riglab");
    save(&path, &doc).unwrap();
    assert_eq!(load(&path).unwrap().document, doc);
    let folder = temp.0.join("recovery");
    let store = RecoveryStore::new(&folder).unwrap();
    store
        .checkpoint(&doc, Some(path), history.revision())
        .unwrap();
    drop(store);
    let store = RecoveryStore::new(&folder).unwrap();
    let candidates = store.scan().unwrap().candidates;
    assert_eq!(load(&candidates[0].path).unwrap().document, doc);
}

#[test]
fn m3_project_migrates_without_changing_tracks_samples_or_source() {
    let temp = Temp::new();
    let bytes = include_bytes!("../../../fixtures/legacy-v4.riglab");
    let path = temp.0.join("m3.riglab");
    std::fs::write(&path, bytes).unwrap();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut manifest = String::new();
    archive
        .by_name("manifest.json")
        .unwrap()
        .read_to_string(&mut manifest)
        .unwrap();
    let value: serde_json::Value = serde_json::from_str(&manifest).unwrap();
    let old: Document = serde_json::from_value(value["document"].clone()).unwrap();
    let loaded = load(&path).unwrap();
    assert!(loaded.migrated);
    assert_eq!(loaded.document.version, 20);
    assert!(loaded.document.controls.is_empty());
    assert_eq!(loaded.document.animation, old.animation);
    for frame in [0, 37, 60, 90, 119] {
        assert_eq!(
            loaded
                .document
                .evaluate_frame(FrameTime::frame(frame))
                .unwrap(),
            old.evaluate_frame(FrameTime::frame(frame)).unwrap()
        );
    }
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
#[test]
fn action_library_cage_pin_and_curve_keys_round_trip_and_recover() {
    let temp = Temp::new();
    let mut doc = document();
    let mut h = History::default();
    let node = doc.root.children().unwrap()[0].id;
    for (frame, value) in [(0, [0., 0.]), (24, [8., 4.])] {
        h.execute(
            &mut doc,
            "Key",
            Edit::SetAnimationKey {
                target: Channel::LayerPosition(node),
                frame,
                value: AnimValue::Vector(value),
                interpolation: Interpolation::Bezier(CurveEase::default()),
            },
        )
        .unwrap();
    }
    let track = doc
        .animation
        .track(&Channel::LayerPosition(node))
        .unwrap()
        .id;
    h.execute(
        &mut doc,
        "Capture",
        Edit::NewControl(NewControl::Action {
            name: "Move".into(),
            tracks: vec![track],
        }),
    )
    .unwrap();
    let action = *doc.controls.actions.keys().next().unwrap();
    h.execute(
        &mut doc,
        "Place",
        Edit::NewControl(NewControl::Clip { action, start: 0 }),
    )
    .unwrap();
    h.execute(
        &mut doc,
        "Mesh",
        Edit::NewControl(NewControl::Mesh {
            node,
            columns: 3,
            rows: 3,
        }),
    )
    .unwrap();
    h.execute(
        &mut doc,
        "Pin",
        Edit::NewControl(NewControl::Pin {
            name: "Pin".into(),
            node,
            rest: [10., 10.],
            radius: 20.,
        }),
    )
    .unwrap();
    let path = temp.0.join("m4.riglab");
    save(&path, &doc).unwrap();
    assert_eq!(load(&path).unwrap().document, doc);
    let folder = temp.0.join("recovery");
    let store = RecoveryStore::new(&folder).unwrap();
    store.checkpoint(&doc, Some(path), h.revision()).unwrap();
    drop(store);
    let store = RecoveryStore::new(&folder).unwrap();
    let candidates = store.scan().unwrap().candidates;
    assert_eq!(load(&candidates[0].path).unwrap().document, doc);
}
#[test]
fn malformed_mesh_and_missing_action_references_are_rejected_on_load() {
    let temp = Temp::new();
    let mut doc = document();
    let node = doc.root.children().unwrap()[0].id;
    let mut h = History::default();
    h.execute(
        &mut doc,
        "Mesh",
        Edit::NewControl(NewControl::Mesh {
            node,
            columns: 3,
            rows: 3,
        }),
    )
    .unwrap();
    let path = temp.0.join("invalid-mesh.riglab");
    save(&path, &doc).unwrap();
    rewrite(
        &path,
        |name, data| {
            if name == "manifest.json" {
                let mut value: serde_json::Value = serde_json::from_slice(data).unwrap();
                let meshes = value["document"]["controls"]["meshes"]
                    .as_object_mut()
                    .unwrap();
                let mesh = meshes.values_mut().next().unwrap();
                mesh["triangles"][0] = serde_json::json!([999999, 999998, 999997]);
                *data = serde_json::to_vec(&value).unwrap();
            }
        },
        None,
    )
    .unwrap();
    assert!(load(&path).is_err());
    let mut controls = doc.controls.clone();
    let id = doc.ids.allocate().unwrap();
    controls.clips.insert(
        id,
        ActionClip {
            id,
            action: 999999,
            start: 0,
            end: 20,
            repeats: 1,
            weight: 1.,
            blend: ActionBlend::Replace,
            enabled: true,
            priority: 0,
        },
    );
    assert!(
        h.execute(
            &mut doc,
            "Missing action",
            Edit::SetControls(Box::new(controls))
        )
        .is_err()
    );
}

#[test]
fn schema_five_fixture_migrates_without_changing_controls_or_source() {
    let bytes = include_bytes!("../../../fixtures/legacy-v5.riglab");
    let temp = Temp::new();
    let path = temp.0.join("m4.riglab");
    std::fs::write(&path, bytes).unwrap();
    let loaded = load(&path).unwrap();
    assert!(loaded.migrated);
    assert_eq!(loaded.document.version, 20);
    assert_eq!(loaded.document.controls.ik.len(), 1);
    assert_eq!(loaded.document.controls.actions.len(), 1);
    assert!(loaded.document.artwork.drawings.is_empty());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}
#[test]
fn drawings_styles_masks_and_exposure_ids_survive_package_and_recovery() {
    let temp = Temp::new();
    let mut doc = document();
    let mut h = History::default();
    let root = doc.root.id;
    let drawing = doc.ids.next;
    h.execute(
        &mut doc,
        "Drawing",
        ArtEdit::NewDrawing {
            parent: root,
            name: "Animation".into(),
        }
        .into(),
    )
    .unwrap();
    h.execute(
        &mut doc,
        "Cell",
        ArtEdit::NewCell {
            drawing,
            frame: 0,
            copy: None,
        }
        .into(),
    )
    .unwrap();
    let cell = doc.artwork.drawings[&drawing]
        .sample(FrameTime::frame(0))
        .unwrap();
    h.execute(
        &mut doc,
        "Style",
        ArtEdit::NewStyle {
            name: "Ink".into(),
            fill: Some(Paint::Solid([0.4, 0.2, 0.8, 1.])),
            outline: None,
        }
        .into(),
    )
    .unwrap();
    let style = *doc.artwork.styles.keys().next().unwrap();
    h.execute(
        &mut doc,
        "Draw",
        ArtEdit::Draw {
            parent: cell,
            name: "Ellipse".into(),
            shape: DrawingShape::Ellipse {
                from: [20., 30.],
                to: [90., 100.],
            },
            fill: None,
            outline: None,
            style: Some(style),
        }
        .into(),
    )
    .unwrap();
    h.execute(
        &mut doc,
        "Mask shape",
        ArtEdit::Draw {
            parent: cell,
            name: "Mask".into(),
            shape: DrawingShape::Rectangle {
                from: [20., 30.],
                to: [60., 100.],
            },
            fill: Some(Paint::Solid([1., 1., 1., 0.5])),
            outline: None,
            style: None,
        }
        .into(),
    )
    .unwrap();
    let mask = doc
        .root
        .find(cell)
        .unwrap()
        .children()
        .unwrap()
        .last()
        .unwrap()
        .id;
    h.execute(
        &mut doc,
        "Mask",
        ArtEdit::Effect {
            group: cell,
            effect: Some(GroupEffect {
                blend: LayerBlend::Screen,
                mask: Some(AlphaMask {
                    mode: scene_core::MaskMode::Alpha,
                    source: mask,
                    inverted: false,
                }),
            }),
        }
        .into(),
    )
    .unwrap();
    let path = temp.0.join("m5.riglab");
    save(&path, &doc).unwrap();
    let loaded = load(&path).unwrap();
    assert!(!loaded.migrated);
    assert_eq!(loaded.document, doc);
    let recovery = RecoveryStore::new(&temp.0.join("recovery")).unwrap();
    recovery.checkpoint(&doc, None, 5).unwrap();
    drop(recovery);
    let scanner = RecoveryStore::new(&temp.0.join("recovery")).unwrap();
    let saved = scanner.scan().unwrap().candidates.remove(0).path;
    let recovered = load(&saved).unwrap();
    assert_eq!(recovered.document, doc);
}

#[test]
fn schema_six_fixture_upgrades_artwork_without_touching_original() {
    let temp = Temp::new();
    let path = temp.0.join("m5.riglab");
    let bytes = include_bytes!("../../../fixtures/legacy-v6.riglab");
    std::fs::write(&path, bytes).unwrap();
    let p = load(&path).unwrap();
    assert!(p.migrated);
    assert_eq!(p.document.version, 20);
    assert_eq!(p.document.artwork.drawings.len(), 1);
    assert!(p.document.media.clips.is_empty());
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
#[test]
fn audio_is_deduplicated_checksummed_and_recovered_with_clip_ids() {
    let temp = Temp::new();
    let mut d = document();
    let mut h = History::default();
    let bytes = pcm16_wav(&vec![1000; 8000], 8000, 1).unwrap();
    for start in [0, 24] {
        h.execute(
            &mut d,
            "Audio",
            MediaEdit::ImportAudio {
                name: "Reference".into(),
                bytes: bytes.clone(),
                start,
            }
            .into(),
        )
        .unwrap();
    }
    assert_eq!(d.media.audio.len(), 1);
    let path = temp.0.join("audio.riglab");
    save(&path, &d).unwrap();
    assert_eq!(load(&path).unwrap().document, d);
    let mut zip = zip::ZipArchive::new(File::open(&path).unwrap()).unwrap();
    let names: Vec<_> = (0..zip.len())
        .map(|i| zip.by_index(i).unwrap().name().unwrap().into_owned())
        .collect();
    assert_eq!(names.iter().filter(|n| n.starts_with("audio/")).count(), 1);
    drop(zip);
    let dir = temp.0.join("recovery");
    let store = RecoveryStore::new(&dir).unwrap();
    store
        .checkpoint(&d, Some(path.clone()), h.revision())
        .unwrap();
    drop(store);
    let scanner = RecoveryStore::new(&dir).unwrap();
    let c = scanner.scan().unwrap().candidates.remove(0);
    assert_eq!(load(&c.path).unwrap().document, d);
    rewrite(
        &path,
        |name, bytes| {
            if name.starts_with("audio/") {
                let i = bytes.len() - 1;
                bytes[i] ^= 1;
            }
        },
        None,
    )
    .unwrap();
    assert!(load(&path).is_err());
}

#[test]
fn schema_seven_media_fixture_migrates_without_changing_source_or_audio() {
    let temp = Temp::new();
    let path = temp.0.join("m6.riglab");
    let bytes = include_bytes!("../../../fixtures/legacy-v7.riglab");
    std::fs::write(&path, bytes).unwrap();
    let p = load(&path).unwrap();
    assert!(p.migrated);
    assert_eq!(p.document.version, 20);
    assert!(p.document.motion.is_empty());
    assert!(!p.document.media.clips.is_empty());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    p.document.validate().unwrap();
}
#[test]
fn motion_controls_keys_and_seeds_roundtrip_and_recover() {
    let temp = Temp::new();
    let mut d = document();
    let node = d.root.children().unwrap()[0].id;
    let image = d.root.children().unwrap()[1].id;
    let root = d.root.id;
    let mut h = History::default();
    for n in [
        NewMotion::Curver { node },
        NewMotion::Quad { node: image },
        NewMotion::Boil { node },
        NewMotion::Particles { parent: root },
    ] {
        h.execute(&mut d, "Motion", MotionEdit::New(n).into())
            .unwrap();
    }
    let id = *d.motion.curvers.keys().next().unwrap();
    h.execute(
        &mut d,
        "Key",
        Edit::SetAnimationKey {
            target: Channel::CurverPoint { id, index: 2 },
            frame: 5,
            value: AnimValue::Vector([30., 20.]),
            interpolation: Interpolation::Smooth,
        },
    )
    .unwrap();
    let path = temp.0.join("m7.riglab");
    save(&path, &d).unwrap();
    assert_eq!(load(&path).unwrap().document, d);
    let dir = temp.0.join("recovery");
    let store = RecoveryStore::new(&dir).unwrap();
    store.checkpoint(&d, Some(path), h.revision()).unwrap();
    drop(store);
    let store = RecoveryStore::new(&dir).unwrap();
    drop(store);
    let store = RecoveryStore::new(&temp.0.join("recovery")).unwrap();
    let recovered = store.scan().unwrap().candidates.remove(0);
    assert_eq!(load(&recovered.path).unwrap().document, d);
}
#[test]
fn schema_eight_motion_fixture_migrates_to_disabled_camera_without_touching_source() {
    let temp = Temp::new();
    let path = temp.0.join("m7.riglab");
    let bytes = include_bytes!("../../../fixtures/legacy-v8.riglab");
    std::fs::write(&path, bytes).unwrap();
    let p = load(&path).unwrap();
    assert!(p.migrated);
    assert_eq!(p.document.version, 20);
    assert_eq!(p.document.scene, SceneSettings::default());
    assert!(!p.document.motion.is_empty());
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
#[test]
fn scene_camera_depth_keys_roundtrip_recover_and_reject_missing_plane() {
    let temp = Temp::new();
    let mut d = document();
    let mut h = History::default();
    let node = d.root.children().unwrap()[0].id;
    let mut scene = d.scene.clone();
    scene.camera.enabled = true;
    scene.camera.position = [35., 12.];
    scene.camera.zoom = 1.3;
    scene.planes.insert(
        node,
        DepthPlane {
            depth: 500.,
            keep_size: true,
        },
    );
    h.execute(&mut d, "Scene", SceneEdit::Set(Box::new(scene)).into())
        .unwrap();
    h.execute(
        &mut d,
        "Depth key",
        Edit::SetAnimationKey {
            target: Channel::LayerDepth(node),
            frame: 20,
            value: AnimValue::Scalar(1200.),
            interpolation: Interpolation::Smooth,
        },
    )
    .unwrap();
    let raw = temp.0.join("scene.json");
    std::fs::write(&raw, serde_json::to_vec(&d).unwrap()).unwrap();
    let loaded = load(&raw).unwrap();
    assert!(!loaded.migrated);
    assert_eq!(loaded.document, d);
    let path = temp.0.join("scene.riglab");
    save(&path, &d).unwrap();
    assert_eq!(load(&path).unwrap().document, d);
    let dir = temp.0.join("recovery");
    let store = RecoveryStore::new(&dir).unwrap();
    store.checkpoint(&d, Some(path), h.revision()).unwrap();
    drop(store);
    let store = RecoveryStore::new(&dir).unwrap();
    drop(store);
    let store = RecoveryStore::new(&temp.0.join("recovery")).unwrap();
    let recovered = store.scan().unwrap().candidates.remove(0);
    assert_eq!(load(&recovered.path).unwrap().document, d);
    d.scene.planes.clear();
    assert!(save(&temp.0.join("invalid.riglab"), &d).is_err());
}
#[test]
fn schema_nine_camera_migrates_with_empty_video_tracking_without_touching_original() {
    let temp = Temp::new();
    let path = temp.0.join("camera.riglab");
    let bytes = include_bytes!("../../../fixtures/legacy-v9.riglab");
    std::fs::write(&path, bytes).unwrap();
    let p = load(&path).unwrap();
    assert!(p.migrated && p.document.version == 20);
    assert!(p.document.tracking.videos.is_empty() && p.document.tracking.drafts.is_empty());
    assert!(p.document.scene.camera.enabled);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
#[test]
fn all_reference_frames_review_corrections_and_baked_keys_survive_package_and_recovery() {
    let temp = Temp::new();
    let mut d = document();
    let mut h = History::default();
    let parent = d.root.id;
    h.execute(
        &mut d,
        "Reference",
        TrackingEdit::Import {
            parent,
            start: 5,
            video: DecodedVideo {
                name: "Original footage".into(),
                width: 8,
                height: 8,
                fps_num: 24000,
                fps_den: 1001,
                frames: vec![
                    include_bytes!("../../../fixtures/tracking/red.png").to_vec(),
                    include_bytes!("../../../fixtures/tracking/blue.png").to_vec(),
                ],
            },
        }
        .into(),
    )
    .unwrap();
    let video = *d.tracking.videos.keys().next().unwrap();
    let target = d.root.children().unwrap()[0].id;
    let signature = d.tracking.videos[&video].signature(&d.animation.shot);
    h.execute(
        &mut d,
        "Review",
        TrackingEdit::AddDraft(TrackingDraft {
            region: None,
            id: 0,
            video,
            name: "Corrected source point".into(),
            signature,
            seed_frame: 5,
            seed: [3., 3.],
            radius: 4,
            search: 8,
            samples: vec![TrackingSample {
                frame: 5,
                position: [3.25, 3.75],
                score: 0.4,
                review: Review::Accepted,
                corrected: true,
                transform: None,
            }],
            target: Some(target),
            preserve_offset: false,
            offset: [2., 1.],
        })
        .into(),
    )
    .unwrap();
    let draft = *d.tracking.drafts.keys().next().unwrap();
    h.execute(
        &mut d,
        "Bake",
        TrackingEdit::Bake {
            draft,
            start: 5,
            end: 6,
        }
        .into(),
    )
    .unwrap();
    let path = temp.0.join("video.riglab");
    save(&path, &d).unwrap();
    assert_eq!(load(&path).unwrap().document, d);
    let mut zip = zip::ZipArchive::new(File::open(&path).unwrap()).unwrap();
    let blue = &d.tracking.videos[&video].frames[1];
    assert!(zip.by_name(&format!("assets/{blue}.png")).is_ok());
    drop(zip);
    let dir = temp.0.join("recovery");
    let store = RecoveryStore::new(&dir).unwrap();
    store.checkpoint(&d, Some(path), h.revision()).unwrap();
    drop(store);
    let store = RecoveryStore::new(&dir).unwrap();
    drop(store);
    let store = RecoveryStore::new(&temp.0.join("recovery")).unwrap();
    let recovered = store.scan().unwrap().candidates.remove(0);
    assert_eq!(load(&recovered.path).unwrap().document, d);
}

#[test]
fn frozen_schema10_migrates_to_legacy_output_without_changing_tracking_or_source() {
    let temp = Temp::new();
    let path = temp.0.join("old.riglab");
    let bytes = include_bytes!("../../../fixtures/legacy-v10.riglab");
    std::fs::write(&path, bytes).unwrap();
    let p = load(&path).unwrap();
    assert!(p.migrated);
    assert_eq!(p.document.version, 20);
    assert_eq!(p.document.color_output, ColorOutput::default());
    assert!(!p.document.tracking.drafts.is_empty());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let json = serde_json::to_value(&p.document).unwrap();
    let mut future = json.clone();
    future["version"] = 21.into();
    assert!(legacy::migrate_json(&serde_json::to_vec(&future).unwrap()).is_err());
}
#[test]
fn color_output_defaults_persist_with_media_and_recovery() {
    let temp = Temp::new();
    let mut d = document();
    d.color_output = ColorOutput {
        profile: OutputProfile::DisplayP3,
        format: ImageFormat::Exr32,
    };
    let path = temp.0.join("color.riglab");
    save(&path, &d).unwrap();
    assert_eq!(load(&path).unwrap().document, d);
    let store = RecoveryStore::new(&temp.0.join("recovery")).unwrap();
    store.checkpoint(&d, Some(path.clone()), 3).unwrap();
    let scan = store.scan().unwrap();
    // Active own recovery is intentionally excluded from discovery; stored package still has exact defaults.
    assert!(scan.candidates.is_empty());
    drop(store);
    let store = RecoveryStore::new(&temp.0.join("recovery")).unwrap();
    let scan = store.scan().unwrap();
    assert_eq!(scan.candidates.len(), 1);
    assert_eq!(load(&scan.candidates[0].path).unwrap().document, d);
}

#[test]
fn frozen_schema11_keeps_colors_tracking_and_original_bytes() {
    let temp = Temp::new();
    let path = temp.0.join("schema11.riglab");
    let bytes = include_bytes!("../../../fixtures/legacy-v11.riglab");
    std::fs::write(&path, bytes).unwrap();
    let loaded = load(&path).unwrap();
    assert!(loaded.migrated);
    assert_eq!(loaded.document.version, 20);
    assert_eq!(
        loaded.document.color_output,
        ColorOutput {
            profile: OutputProfile::DisplayP3,
            format: ImageFormat::Png16
        }
    );
    assert!(!loaded.document.tracking.videos.is_empty());
    assert!(!loaded.document.tracking.drafts.is_empty());
    assert!(
        loaded
            .document
            .animation
            .tracks
            .values()
            .all(|t| !matches!(t.target, Channel::LayerScale(_)))
    );
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

#[test]
fn frozen_schema14_migrates_text_raster_exposures_without_touching_source() {
    let temp = Temp::new();
    let path = temp.0.join("timing.riglab");
    let bytes = include_bytes!("../../../fixtures/legacy-v14.riglab");
    std::fs::write(&path, bytes).unwrap();
    let old = load(&path).unwrap();
    assert!(old.migrated);
    assert_eq!(old.document.version, 20);
    assert_eq!(old.document.artwork.drawings.len(), 2);
    assert_eq!(old.document.artwork.texts.len(), 2);
    assert!(old.document.controls.meshes.is_empty());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}
#[test]
fn raster_mesh_uv_weights_pose_and_pixels_roundtrip_and_recover() {
    let temp = Temp::new();
    let mut d = Document::new("Mesh storage", 64, 64).unwrap();
    let root = d.root.id;
    let mut h = History::default();
    h.execute(
        &mut d,
        "Paint",
        RasterEdit::New {
            parent: root,
            name: "Pixels".into(),
            width: 64,
            height: 64,
        }
        .into(),
    )
    .unwrap();
    let node = d.root.children().unwrap()[0].id;
    let Content::Raster { surface } = &d.root.find(node).unwrap().content else {
        unreachable!()
    };
    let stroke = RasterStroke::begin(
        surface,
        RasterBrush {
            diameter: 14.,
            color: [0.7, 0.3, 0.1, 0.7],
            ..Default::default()
        },
        InkSample {
            position: [20., 20.],
            pressure: 1.,
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Pixels",
        RasterEdit::Paint {
            node,
            change: stroke.change(),
        }
        .into(),
    )
    .unwrap();
    h.execute(
        &mut d,
        "Bone",
        Edit::CreateBone {
            name: "Driver".into(),
            parent: None,
            head: [0., 0.],
            tip: [64., 0.],
        },
    )
    .unwrap();

    h.execute(
        &mut d,
        "Mesh",
        TextureMeshEdit::Create {
            node,
            columns: 3,
            rows: 3,
        }
        .into(),
    )
    .unwrap();
    let mesh = *d.controls.meshes.keys().next().unwrap();
    let bone = *d.skeleton.bones.keys().next().unwrap();
    h.execute(
        &mut d,
        "Weights",
        TextureMeshEdit::AutoWeights {
            mesh,
            bones: vec![bone],
        }
        .into(),
    )
    .unwrap();
    let vertex = *d.controls.meshes[&mesh]
        .vertices
        .iter()
        .find(|(_, v)| v.rest == [32., 32.])
        .unwrap()
        .0;
    h.execute(
        &mut d,
        "Pose",
        TextureMeshEdit::Pose {
            mesh,
            frame: 12,
            offsets: std::collections::BTreeMap::from([(vertex, [4., -4.])]),
            create: true,
        }
        .into(),
    )
    .unwrap();
    let mut wrong = d.clone();
    wrong.version = 14;
    assert!(legacy::migrate_json(&serde_json::to_vec(&wrong).unwrap()).is_err());
    let path = temp.0.join("mesh.riglab");
    save(&path, &d).unwrap();
    let loaded = load(&path).unwrap();
    assert!(!loaded.migrated);
    assert_eq!(loaded.document, d);
    let bytes = std::fs::read(&path).unwrap();
    let store = RecoveryStore::new(&temp.0.join("recovery")).unwrap();
    store
        .checkpoint(&d, Some(path.clone()), h.revision())
        .unwrap();
    drop(store);
    let store = RecoveryStore::new(&temp.0.join("recovery")).unwrap();
    let recovered = store.scan().unwrap().candidates.remove(0);
    assert_eq!(load(&recovered.path).unwrap().document, d);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn schema15_character_migration_preserves_raster_and_source_bytes() {
    let temp = Temp::new();
    let path = temp.0.join("v15.riglab");
    let bytes = include_bytes!("../../../fixtures/legacy-v15.riglab");
    std::fs::write(&path, bytes).unwrap();
    let loaded = load(&path).unwrap();
    assert!(loaded.migrated);
    assert_eq!(loaded.document.version, 20);
    assert!(loaded.document.characters.rigs.is_empty());
    assert!(
        loaded
            .document
            .controls
            .meshes
            .values()
            .any(|m| m.texture.is_some())
    );
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let current = temp.0.join("current.riglab");
    save(&current, &loaded.document).unwrap();
    let roundtrip = load(&current).unwrap();
    assert!(!roundtrip.migrated);
    assert_eq!(loaded.document, roundtrip.document);
}
#[test]
fn complete_character_sets_actions_and_recovery_roundtrip_without_identity_loss() {
    let temp = Temp::new();
    let mut d = Document::new("Library", 320, 240).unwrap();
    let mut h = History::default();
    let parent = d.root.id;
    h.execute(
        &mut d,
        "Group",
        Edit::NewGroup {
            parent,
            name: "Art".into(),
        },
    )
    .unwrap();
    let set = d.root.children().unwrap()[0].id;
    let geometry = d
        .add_geometry(&Curve(vec![
            CurveCommand::Move([10., 20.]),
            CurveCommand::Line([60., 20.]),
            CurveCommand::Line([60., 50.]),
            CurveCommand::Close,
        ]))
        .unwrap();
    let node = d.ids.allocate().unwrap();
    d.root
        .find_mut(set)
        .unwrap()
        .children_mut()
        .unwrap()
        .push(Node {
            id: node,
            source_id: String::new(),
            name: "Arm".into(),
            visible: true,
            locked: false,
            transform: IDENTITY,
            content: Content::Path {
                geometry,
                fill: Some(Paint::Solid([0.2, 0.6, 0.5, 1.])),
                outline: None,
                even_odd: false,
                stroke_first: false,
                bound: false,
            },
        });
    let bone = d.ids.next;
    h.execute(
        &mut d,
        "Bone",
        Edit::CreateBone {
            parent: None,
            head: [10., 30.],
            tip: [60., 30.],
            name: "Arm".into(),
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Bind",
        Edit::SetSkinBinding {
            node,
            binding: Some(Binding::Rigid(bone)),
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Character",
        CharacterEdit::Register {
            branch: set,
            name: "Actor".into(),
        }
        .into(),
    )
    .unwrap();
    let rig = *d.characters.rigs.keys().next().unwrap();
    h.execute(
        &mut d,
        "Action",
        ActionEdit::New {
            owner: set,
            name: "Wave".into(),
            duration: 24,
        }
        .into(),
    )
    .unwrap();
    h.execute(
        &mut d,
        "Back",
        CharacterEdit::DuplicateSet {
            set,
            name: "Back".into(),
        }
        .into(),
    )
    .unwrap();
    let file = temp.0.join("rig.riglab");
    save(&file, &d).unwrap();
    let loaded = load(&file).unwrap();
    assert!(!loaded.migrated);
    assert_eq!(loaded.document, d);
    let package = d.character_package(rig).unwrap();
    let packed = temp.0.join("library.riglab");
    save(&packed, &package).unwrap();
    assert_eq!(load(&packed).unwrap().document, package);
    let store = RecoveryStore::new(&temp.0.join("Recovery")).unwrap();
    store.checkpoint(&d, Some(file.clone()), 3).unwrap();
    drop(store);
    let store = RecoveryStore::new(&temp.0.join("Recovery")).unwrap();
    let candidates = store.scan().unwrap().candidates;
    assert_eq!(candidates.len(), 1);
    let recovered = load(&candidates[0].path).unwrap();
    assert_eq!(recovered.document, d);
    let mut mislabeled = d.clone();
    mislabeled.version = 15;
    let wrong = temp.0.join("wrong.riglab");
    std::fs::write(&wrong, serde_json::to_vec(&mislabeled).unwrap()).unwrap();
    assert!(load(&wrong).is_err());
}
#[test]
fn schema16_migrates_characters_without_changing_the_original() {
    let temp = Temp::new();
    let path = temp.0.join("characters.riglab");
    let bytes = include_bytes!("../../../fixtures/legacy-v16.riglab");
    std::fs::write(&path, bytes).unwrap();
    let p = load(&path).unwrap();
    assert!(p.migrated);
    assert_eq!(p.document.version, 20);
    assert_eq!(p.document.characters.rigs.len(), 2);
    assert!(p.document.artwork.filters.is_empty());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}
#[test]
fn animated_filter_stacks_and_luminance_masks_roundtrip_and_recover() {
    let temp = Temp::new();
    let mut d = Document::new("Effect storage", 160, 120).unwrap();
    let root = d.root.id;
    let mut h = History::default();
    for name in ["Art", "Matte"] {
        h.execute(
            &mut d,
            "Draw",
            ArtEdit::Draw {
                parent: root,
                name: name.into(),
                shape: DrawingShape::Rectangle {
                    from: [30., 30.],
                    to: [80., 80.],
                },
                fill: Some(Paint::Solid([0.7, 0.3, 0.1, 1.])),
                outline: None,
                style: None,
            }
            .into(),
        )
        .unwrap();
    }
    let node = d.root.children().unwrap()[0].id;
    let mask = d.root.children().unwrap()[1].id;
    h.execute(
        &mut d,
        "Shadow",
        EffectEdit::Add {
            node,
            kind: EffectKind::Shadow {
                radius: 5.,
                offset: [8., 9.],
                color: [0.1, 0.2, 0.8, 1.],
                opacity: 0.7,
            },
        }
        .into(),
    )
    .unwrap();
    let effect = d.artwork.filters[&node][0].id;
    h.execute(
        &mut d,
        "Key",
        Edit::SetAnimationKey {
            target: Channel::Effect {
                effect,
                param: EffectParam::Radius,
            },
            frame: 12,
            value: AnimValue::Scalar(10.),
            interpolation: Interpolation::Smooth,
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Luma",
        ArtEdit::Effect {
            group: root,
            effect: Some(GroupEffect {
                blend: LayerBlend::Multiply,
                mask: Some(AlphaMask {
                    source: mask,
                    mode: MaskMode::Luminance,
                    inverted: true,
                }),
            }),
        }
        .into(),
    )
    .unwrap();
    let path = temp.0.join("effects.riglab");
    save(&path, &d).unwrap();
    assert_eq!(load(&path).unwrap().document, d);
    let recovery_dir = temp.0.join("Recovery");
    let store = RecoveryStore::new(&recovery_dir).unwrap();
    store.checkpoint(&d, Some(path.clone()), 2).unwrap();
    drop(store);
    let store = RecoveryStore::new(&recovery_dir).unwrap();
    let scan = store.scan().unwrap();
    assert_eq!(load(&scan.candidates[0].path).unwrap().document, d);
    let mut wrong = d.clone();
    wrong.version = 16;
    let bad = temp.0.join("mislabeled.riglab");
    std::fs::write(&bad, serde_json::to_vec(&wrong).unwrap()).unwrap();
    assert!(load(&bad).is_err());
}

fn md1_document() -> Document {
    let mut d = Document::new("Media storage", 160, 120).unwrap();
    let mut h = History::default();
    let root = d.root.id;
    h.execute(
        &mut d,
        "Mouth",
        Edit::NewGroup {
            parent: root,
            name: "Mouth".into(),
        },
    )
    .unwrap();
    let group = d.root.children().unwrap()[0].id;
    h.execute(
        &mut d,
        "Rest",
        Edit::NewGroup {
            parent: group,
            name: "X".into(),
        },
    )
    .unwrap();
    let child = d.root.find(group).unwrap().children().unwrap()[0].id;
    h.execute(
        &mut d,
        "Switch",
        Edit::NewControl(NewControl::Switch { group }),
    )
    .unwrap();
    h.execute(
        &mut d,
        "Audio",
        MediaEdit::ImportDecodedAudio {
            name: "Voice".into(),
            bytes: pcm16_wav(&vec![100; 8000], 8000, 1).unwrap(),
            original: Asset {
                name: "voice.flac".into(),
                bytes: b"opaque original FLAC fixture".to_vec(),
            },
            format: "FLAC".into(),
            adapter: "local decoder".into(),
            start: 0,
        }
        .into(),
    )
    .unwrap();
    let clip = *d.media.clips.keys().next().unwrap();
    h.execute(
        &mut d,
        "Cue",
        MediaEdit::Cue(MouthCue {
            id: 0,
            clip,
            start: 0,
            end: 12,
            group,
            child: Some(child),
            viseme: Some(Viseme::X),
        })
        .into(),
    )
    .unwrap();
    d
}
#[test]
fn schema17_effect_fixture_migrates_without_mutating_source_bytes() {
    let temp = Temp::new();
    let path = temp.0.join("e1.riglab");
    let bytes = include_bytes!("../../../fixtures/legacy-v17.riglab");
    std::fs::write(&path, bytes).unwrap();
    let loaded = load(&path).unwrap();
    assert!(loaded.migrated);
    assert_eq!(loaded.document.version, 20);
    assert!(!loaded.document.artwork.filters.is_empty());
    assert!(loaded.document.media.originals.is_empty());
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
#[test]
fn original_media_and_phonetic_labels_roundtrip_recover_and_reject_mislabeled_schema() {
    let temp = Temp::new();
    let path = temp.0.join("media.riglab");
    let d = md1_document();
    save(&path, &d).unwrap();
    assert_eq!(load(&path).unwrap().document, d);
    let folder = temp.0.join("Recovery");
    let store = RecoveryStore::new(&folder).unwrap();
    store.checkpoint(&d, None, 4).unwrap();
    drop(store);
    let scanner = RecoveryStore::new(&folder).unwrap();
    let candidate = scanner.scan().unwrap().candidates.remove(0);
    assert_eq!(load(&candidate.path).unwrap().document, d);
    let mut wrong = d;
    wrong.version = 17;
    let bad = temp.0.join("wrong.riglab");
    std::fs::write(&bad, serde_json::to_vec(&wrong).unwrap()).unwrap();
    assert!(load(&bad).is_err());
}
#[test]
fn original_inventory_paths_and_hashes_are_checked_independently_of_zip_crc() {
    let temp = Temp::new();
    let path = temp.0.join("original.riglab");
    let d = md1_document();
    save(&path, &d).unwrap();
    rewrite(
        &path,
        |name, b| {
            if name.starts_with("originals/") {
                b[0] ^= 1;
            }
        },
        None,
    )
    .unwrap();
    assert!(load(&path).is_err());
    save(&path, &d).unwrap();
    rewrite(
        &path,
        |name, b| {
            if name == "manifest.json" {
                let mut v: serde_json::Value = serde_json::from_slice(b).unwrap();
                let map = v["originals"].as_object_mut().unwrap();
                let value = map.values_mut().next().unwrap();
                value["path"] = "../original.bin".into();
                *b = serde_json::to_vec(&v).unwrap();
            }
        },
        None,
    )
    .unwrap();
    assert!(load(&path).is_err());
}

fn tr1_document() -> Document {
    let mut d = Document::new("Tracking storage", 720, 480).unwrap();
    let parent = d.root.id;
    let mut h = History::default();
    h.execute(
        &mut d,
        "Video",
        TrackingEdit::Import {
            parent,
            start: 0,
            video: DecodedVideo {
                name: "Original test pixels".into(),
                width: 360,
                height: 240,
                fps_num: 24,
                fps_den: 1,
                frames: vec![
                    include_bytes!("../../../fixtures/tracking/tr1-surface.png").to_vec();
                    2
                ],
            },
        }
        .into(),
    )
    .unwrap();
    let video = *d.tracking.videos.keys().next().unwrap();
    let corners = [[60., 50.], [180., 50.], [180., 130.], [60., 130.]];
    let samples = (0..2)
        .map(|frame| TrackingSample {
            frame,
            position: [120., 90.],
            score: 0.4,
            review: Review::Pending,
            corrected: true,
            transform: Some(TrackingTransform {
                corners,
                signal: TrackingSignal::Occluded,
                features: 48,
                inliers: 3,
                residual: 0.8,
            }),
        })
        .collect();
    let signature = d.tracking.videos[&video].signature(&d.animation.shot);
    h.execute(
        &mut d,
        "Draft",
        TrackingEdit::AddDraft(TrackingDraft {
            id: 0,
            video,
            name: "Planar review".into(),
            signature,
            seed_frame: 0,
            seed: [120., 90.],
            radius: 8,
            search: 24,
            samples,
            target: None,
            preserve_offset: true,
            offset: [0., 0.],
            region: Some(TrackingRegion {
                version: 1,
                model: TrackingModel::Planar,
                corners,
            }),
        })
        .into(),
    )
    .unwrap();
    d
}
#[test]
fn schema18_frozen_dialogue_migrates_with_exact_media_and_without_changing_input() {
    let temp = Temp::new();
    let path = temp.0.join("dialogue.riglab");
    let bytes = include_bytes!("../../../fixtures/legacy-v18.riglab");
    std::fs::write(&path, bytes).unwrap();
    let p = load(&path).unwrap();
    assert!(p.migrated);
    assert_eq!(p.document.version, 20);
    assert_eq!(p.document.media.cues.len(), 26);
    assert!(!p.document.media.originals.is_empty());
    assert!(p.document.tracking.drafts.is_empty());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}
#[test]
fn tracking_transform_review_roundtrips_and_recovers_without_external_footage() {
    let d = tr1_document();
    let temp = Temp::new();
    let path = temp.0.join("surface.riglab");
    save(&path, &d).unwrap();
    let p = load(&path).unwrap();
    assert!(!p.migrated);
    assert_eq!(p.document, d);
    let folder = temp.0.join("Recovery");
    let store = RecoveryStore::new(&folder).unwrap();
    store.checkpoint(&d, None, 3).unwrap();
    drop(store);
    let scanner = RecoveryStore::new(&folder).unwrap();
    let candidate = scanner.scan().unwrap().candidates.remove(0);
    assert_eq!(load(&candidate.path).unwrap().document, d);
}
#[test]
fn old_schema_cannot_smuggle_transform_payload_and_unknown_transform_versions_reject() {
    let temp = Temp::new();
    let path = temp.0.join("wrong.json");
    let mut d = tr1_document();
    d.version = 18;
    std::fs::write(&path, serde_json::to_vec(&d).unwrap()).unwrap();
    assert!(load(&path).is_err());
    d.version = 20;
    d.tracking
        .drafts
        .values_mut()
        .next()
        .unwrap()
        .region
        .as_mut()
        .unwrap()
        .version = 2;
    std::fs::write(&path, serde_json::to_vec(&d).unwrap()).unwrap();
    assert!(load(&path).is_err());
}

fn sc1_document() -> Document {
    let mut d = Document::new("Space storage", 320, 240).unwrap();
    let mut h = History::default();
    h.execute(
        &mut d,
        "Geometry",
        SceneEdit::Geometry {
            mesh: Geometry3D::cube(100.).unwrap(),
            original: Some(Asset {
                name: "original.obj".into(),
                bytes: include_bytes!("../../../fixtures/media/sc1-lantern.obj").to_vec(),
            }),
        }
        .into(),
    )
    .unwrap();
    let id = *d
        .scene
        .spatial
        .as_ref()
        .unwrap()
        .meshes
        .keys()
        .next()
        .unwrap();
    for (target, value) in [
        (Channel::LayerPitch(id), AnimValue::Angle(0.5)),
        (Channel::LayerYaw(id), AnimValue::Angle(1.2)),
        (Channel::CameraFocus, AnimValue::Scalar(1500.)),
        (Channel::CameraAperture, AnimValue::Scalar(16.)),
    ] {
        h.execute(
            &mut d,
            "Key",
            Edit::SetAnimationKey {
                target,
                frame: 24,
                value,
                interpolation: Interpolation::Linear,
            },
        )
        .unwrap();
    }
    d
}
#[test]
fn frozen_schema19_surface_studio_migrates_without_changing_tracking_or_source() {
    let temp = Temp::new();
    let path = temp.0.join("surface.riglab");
    let bytes = include_bytes!("../../../fixtures/legacy-v19.riglab");
    std::fs::write(&path, bytes).unwrap();
    let loaded = load(&path).unwrap();
    assert!(loaded.migrated && loaded.document.version == 20);
    assert!(loaded.document.scene.spatial.is_none());
    assert_eq!(loaded.document.tracking.drafts.len(), 4);
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
#[test]
fn geometry_pose_focus_originals_and_key_identities_roundtrip_and_recover() {
    let d = sc1_document();
    let temp = Temp::new();
    let path = temp.0.join("space.riglab");
    save(&path, &d).unwrap();
    let p = load(&path).unwrap();
    assert!(!p.migrated);
    assert_eq!(p.document, d);
    let folder = temp.0.join("Recovery");
    let store = RecoveryStore::new(&folder).unwrap();
    store.checkpoint(&d, None, 3).unwrap();
    drop(store);
    let store = RecoveryStore::new(&folder).unwrap();
    let recovery = store.scan().unwrap().candidates.remove(0);
    assert_eq!(load(&recovery.path).unwrap().document, d);
}
#[test]
fn mislabeled_old_spatial_payload_and_unknown_scene_version_are_rejected() {
    let temp = Temp::new();
    let path = temp.0.join("bad.json");
    let mut d = sc1_document();
    d.version = 19;
    std::fs::write(&path, serde_json::to_vec(&d).unwrap()).unwrap();
    assert!(load(&path).is_err());
    d.version = 20;
    d.scene.spatial.as_mut().unwrap().version = 2;
    std::fs::write(&path, serde_json::to_vec(&d).unwrap()).unwrap();
    assert!(load(&path).is_err());
}
