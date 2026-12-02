use crate::{render, sequence};
use anyhow::{Result, ensure};
use kurbo::{Affine, Point};
use scene_core::*;
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path, sync::atomic::AtomicBool};
fn key(
    doc: &mut Document,
    history: &mut History,
    target: Channel,
    frame: u32,
    value: AnimValue,
    interpolation: Interpolation,
) -> Result<()> {
    history.execute(
        doc,
        "Control key",
        Edit::SetAnimationKey {
            target,
            frame,
            value,
            interpolation,
        },
    )?;
    Ok(())
}
fn source_id(doc: &Document, source: &str) -> Id {
    let mut result = 0;
    doc.root.visit(0, &mut |node, _| {
        if node.source_id == source {
            result = node.id
        }
    });
    result
}

pub fn workflow(
    directory: &Path,
    device: &eframe::wgpu::Device,
    queue: &eframe::wgpu::Queue,
) -> Result<Value> {
    let mut doc = project_io::load(&directory.join("m3-five-second.riglab"))?.document;
    doc.name = "Courier · character controls".into();
    let mut h = History::default();
    let bones: Vec<_> = doc.skeleton.bones.keys().copied().collect();
    ensure!(
        bones.len() == 4,
        "M4 fixture requires the authored arm and leg"
    );
    let sleeve = source_id(&doc, "arm-sleeve");
    let hand = source_id(&doc, "hand");
    let pocket = source_id(&doc, "jacket-pocket");
    let back_hand = source_id(&doc, "resting-hand");
    let smile = source_id(&doc, "smile");
    ensure!(
        [sleeve, hand, pocket, back_hand, smile]
            .iter()
            .all(|id| *id != 0),
        "M4 source artwork is incomplete"
    );
    // Reuse the leg motion independently while the arm is solved by a three-bone target.
    let leg_tracks: Vec<_> = doc
        .animation
        .tracks
        .values()
        .filter(|t| matches!(t.target,Channel::BoneAngle(id) if id==bones[2]||id==bones[3]))
        .map(|t| t.id)
        .collect();
    h.execute(
        &mut doc,
        "Capture leg action",
        Edit::NewControl(NewControl::Action {
            name: "Leg cycle".into(),
            tracks: leg_tracks,
        }),
    )?;
    let action = *doc.controls.actions.keys().next().unwrap();
    h.execute(
        &mut doc,
        "Place leg action",
        Edit::NewControl(NewControl::Clip { action, start: 0 }),
    )?;
    let clip = *doc.controls.clips.keys().next().unwrap();
    let mut controls = doc.controls.clone();
    controls.clips.get_mut(&clip).unwrap().repeats = 2;
    h.execute(
        &mut doc,
        "Repeat action",
        Edit::SetControls(Box::new(controls)),
    )?;
    for (frame, weight) in [(0, 0.5), (60, 1.), (119, 0.5)] {
        key(
            &mut doc,
            &mut h,
            Channel::ActionWeight(clip),
            frame,
            AnimValue::Scalar(weight),
            Interpolation::Smooth,
        )?;
    }
    let wrist = doc.ids.next;
    h.execute(
        &mut doc,
        "Create wrist",
        Edit::CreateBone {
            parent: Some(bones[1]),
            head: [750., 330.],
            tip: [790., 330.],
            name: "Wrist".into(),
        },
    )?;
    let mut bone = doc.skeleton.bones[&wrist].clone();
    bone.limits = Some([-0.45, 0.45]);
    h.execute(&mut doc, "Wrist limits", Edit::UpdateBone(bone))?;
    h.execute(
        &mut doc,
        "Bind hand to wrist",
        Edit::SetSkinBinding {
            node: hand,
            binding: Some(Binding::Rigid(wrist)),
        },
    )?;
    h.execute(
        &mut doc,
        "Arm target",
        Edit::NewControl(NewControl::Ik {
            name: "Hand target".into(),
            root: bones[0],
            tip: wrist,
            position: [735., 245.],
        }),
    )?;
    let ik = *doc.controls.ik.keys().next().unwrap();
    let mut controls = doc.controls.clone();
    controls.ik.get_mut(&ik).unwrap().max_stretch = 1.15;
    h.execute(
        &mut doc,
        "Allow bounded stretch",
        Edit::SetControls(Box::new(controls)),
    )?;
    let ease = CurveEase {
        first: [0.24, 0.05],
        second: [0.72, 1.08],
    };
    for (frame, position) in [(0, [735., 245.]), (60, [710., 280.]), (119, [735., 245.])] {
        key(
            &mut doc,
            &mut h,
            Channel::IkPosition(ik),
            frame,
            AnimValue::Vector(position),
            Interpolation::Bezier(ease),
        )?;
    }
    h.execute(
        &mut doc,
        "Elbow corrective",
        Edit::NewControl(NewControl::Corrective {
            name: "Elbow volume".into(),
            node: sleeve,
            bone: bones[1],
            rest_angle: 0.,
            full_angle: -1.4,
        }),
    )?;
    let corrective = *doc.controls.correctives.keys().next().unwrap();
    let mut controls = doc.controls.clone();
    let g = node_geometry(&doc, sleeve)?;
    for (id, p) in &g.points {
        if p.role == PointRole::Anchor && (p.position[0] - 605.).abs() < 1. {
            let delta = if p.position[1] < 330. {
                [3., -6.]
            } else {
                [-3., 5.]
            };
            for (point, new) in g.move_targets(
                *id,
                [p.position[0] + delta[0], p.position[1] + delta[1]],
                true,
            )? {
                let old = g.points[&point].position;
                controls
                    .correctives
                    .get_mut(&corrective)
                    .unwrap()
                    .deltas
                    .insert(point, [new[0] - old[0], new[1] - old[1]]);
            }
        }
    }
    ensure!(
        !controls.correctives[&corrective].deltas.is_empty(),
        "Corrective fixture did not author any deltas"
    );
    h.execute(
        &mut doc,
        "Sculpt elbow",
        Edit::SetControls(Box::new(controls)),
    )?;
    h.execute(
        &mut doc,
        "Pocket cage",
        Edit::NewControl(NewControl::Mesh {
            node: pocket,
            columns: 3,
            rows: 3,
        }),
    )?;
    let mesh = *doc.controls.meshes.keys().next().unwrap();
    let vertex = *doc.controls.meshes[&mesh].vertices.keys().nth(4).unwrap();
    for (frame, offset) in [(0, [0., 0.]), (60, [4., -5.]), (119, [0., 0.])] {
        key(
            &mut doc,
            &mut h,
            Channel::MeshVertex { mesh, vertex },
            frame,
            AnimValue::Vector(offset),
            Interpolation::Bezier(ease),
        )?;
    }
    h.execute(
        &mut doc,
        "Resting hand pin",
        Edit::NewControl(NewControl::Pin {
            name: "Resting hand pin".into(),
            node: back_hand,
            rest: [257., 450.],
            radius: 45.,
        }),
    )?;
    let pin = *doc.controls.pins.keys().next().unwrap();
    for (frame, position) in [(0, [257., 450.]), (60, [253., 445.]), (119, [257., 450.])] {
        key(
            &mut doc,
            &mut h,
            Channel::PinPosition(pin),
            frame,
            AnimValue::Vector(position),
            Interpolation::Smooth,
        )?;
    }
    // Make two original mouth drawings into a discrete expression switch.
    let parent = doc.parent_of(smile).unwrap().0;
    h.execute(
        &mut doc,
        "Expression group",
        Edit::NewGroup {
            parent,
            name: "Mouth expressions".into(),
        },
    )?;
    let group = doc
        .root
        .find(parent)
        .unwrap()
        .children()?
        .last()
        .unwrap()
        .id;
    h.execute(
        &mut doc,
        "Move smile",
        Edit::ReparentLayer {
            node: smile,
            parent: group,
            index: 0,
        },
    )?;
    h.execute(
        &mut doc,
        "Closed mouth",
        Edit::DuplicateLayer {
            node: smile,
            linked_geometry: false,
        },
    )?;
    let closed = doc.root.find(group).unwrap().children()?[1].id;
    h.execute(
        &mut doc,
        "Name closed mouth",
        Edit::RenameLayer {
            node: closed,
            name: "Closed mouth".into(),
        },
    )?;
    let points: Vec<_> = node_geometry(&doc, closed)?
        .points
        .iter()
        .map(|(id, p)| (*id, p.position))
        .collect();
    for (id, p) in points {
        h.execute(
            &mut doc,
            "Draw closed mouth",
            Edit::MovePoint {
                node: closed,
                point: id,
                to: [p[0], 249.],
                follow_handles: false,
            },
        )?;
    }
    h.execute(
        &mut doc,
        "Switch expressions",
        Edit::NewControl(NewControl::Switch { group }),
    )?;
    for (frame, choice) in [(0, smile), (30, closed), (60, smile), (90, closed)] {
        key(
            &mut doc,
            &mut h,
            Channel::SwitchChild(group),
            frame,
            AnimValue::Choice(Some(choice)),
            Interpolation::Step,
        )?;
    }
    let before = doc.controls.clone();
    let tracks_before = doc.animation.clone();
    h.execute(
        &mut doc,
        "Delete cage",
        Edit::DeleteControl {
            kind: ControlKind::Mesh,
            id: mesh,
        },
    )?;
    h.undo(&mut doc)?;
    ensure!(
        before == doc.controls && tracks_before == doc.animation,
        "Control deletion undo lost keys or identities"
    );
    let curve_key = doc.animation.track(&Channel::IkPosition(ik)).unwrap().keys[0].id;
    h.execute(
        &mut doc,
        "Edit graph",
        Edit::EditAnimationKeys {
            ids: BTreeSet::from([curve_key]),
            operation: KeyOperation::Interpolation(Interpolation::Bezier(CurveEase {
                first: [0.3, -0.1],
                second: [0.7, 1.1],
            })),
        },
    )?;
    h.undo(&mut doc)?;
    let path = directory.join("m4-character.riglab");
    project_io::save(&path, &doc)?;
    let loaded = project_io::load(&path)?.document;
    ensure!(loaded == doc, "M4 package did not reopen identically");
    let authored = serde_json::to_vec(&loaded)?;
    let expected = loaded.evaluate_frame(FrameTime::frame(37))?;
    for frame in [119, 0, 60, 1, 90, 37] {
        let _ = loaded.evaluate_frame(FrameTime::frame(frame))?;
    }
    ensure!(
        expected == loaded.evaluate_frame(FrameTime::new(74, 2)?)?,
        "Advanced controls depend on previous seeks"
    );
    let options = sequence::ExportOptions::for_document(&loaded);
    let out = directory.join(format!("m4-sequence-{}", &loaded.document_id[..8]));
    let summary = sequence::export(&loaded, &out, &options, &AtomicBool::new(false), |_, _| {})?;
    ensure!(summary.frames == 120, "M4 range did not export 120 frames");
    for frame in 0..120 {
        let ops = render::at_frame(&loaded, FrameTime::frame(frame))?;
        let preview =
            render::cpu(&ops, loaded.width, loaded.height, Affine::IDENTITY)?.into_png()?;
        ensure!(
            std::fs::read(out.join(format!("frame_{frame:06}.png")))? == preview,
            "M4 preview/export differs at frame {frame}"
        );
    }
    let mut gpu = render::Gpu::new(device.clone(), queue.clone(), loaded.width, loaded.height);
    let mut comparisons = Vec::new();
    let mut max_error = 0f64;
    let mut max_corrective = 0f64;
    for frame in [0, 30, 60, 90, 119] {
        let evaluated = loaded.evaluate_frame(FrameTime::frame(frame))?;
        let frames = loaded
            .skeleton
            .frames_with_lengths(&evaluated.pose, &evaluated.scales)?;
        let position = match evaluated.values.get(&Channel::IkPosition(ik)) {
            Some(AnimValue::Vector(p)) => point(*p),
            _ => Point::ZERO,
        };
        let end = frames[&wrist]
            * Point::new(
                40. * evaluated.scales.get(&wrist).copied().unwrap_or(1.),
                0.,
            );
        max_error = max_error.max((end - position).hypot());
        max_corrective =
            max_corrective.max(loaded.controls.correctives[&corrective].weight(&evaluated.pose));
        let ops = render::at_frame(&loaded, FrameTime::frame(frame))?;
        let cpu = render::cpu(&ops, loaded.width, loaded.height, Affine::IDENTITY)?;
        gpu.render(&ops, Affine::IDENTITY)?;
        let image = gpu.readback()?;
        let metrics = crate::verify::comparison(cpu.data_as_u8_slice(), image.data_as_u8_slice());
        ensure!(
            metrics["mean_absolute_error_covered_channels"]
                .as_f64()
                .unwrap()
                <= 3.
                && metrics["p95_max_channel_error_covered"].as_u64().unwrap() <= 8,
            "M4 renderers differ"
        );
        if frame == 60 {
            render::save_png(&directory.join("m4-frame-60.png"), image)?;
        }
        comparisons.push(json!({"frame":frame,"passed":true,"cpu_vs_gpu":metrics}));
    }
    ensure!(
        max_corrective > 0.01,
        "The corrective never affected the evaluated artwork"
    );
    ensure!(
        loaded.evaluate_frame(FrameTime::frame(60))?.meshes[&pocket].has_motion(),
        "The cage did not deform"
    );
    ensure!(
        authored == serde_json::to_vec(&loaded)?,
        "Evaluation changed authored M4 data"
    );
    let folder = directory.join("m4-recovery").join(&loaded.document_id);
    let store = project_io::RecoveryStore::new(&folder)?;
    store.checkpoint(&loaded, Some(path.clone()), h.revision())?;
    drop(store);
    let reader = project_io::RecoveryStore::new(&folder)?;
    let candidates = reader.scan()?.candidates;
    ensure!(
        candidates.len() == 1 && project_io::load(&candidates[0].path)?.document == loaded,
        "Recovery lost character controls"
    );
    reader.discard(&candidates[0])?;
    Ok(
        json!({"sample_package":path,"actions":1,"clips":1,"correctives":1,"cages":1,"pins":1,"ik_chain_bones":3,"switch_groups":1,"graph_handles":true,"max_corrective_weight":max_corrective,"max_ik_target_error":max_error,"control_delete_undo":true,"random_seek_and_subframe_equivalence":true,"package_and_recovery_round_trip":true,"authored_data_unchanged":true,"cpu_export":{"directory":summary.directory,"frames":120,"preview_matching_frames":120,"elapsed_ms":summary.elapsed_ms},"cpu_gpu_samples":comparisons}),
    )
}
