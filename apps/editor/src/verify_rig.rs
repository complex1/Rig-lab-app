use crate::{import, render};
use anyhow::{Context, Result, ensure};
use kurbo::{Affine, Point};
use scene_core::*;
use serde_json::{Value, json};
use std::path::Path;

pub fn workflow(
    directory: &Path,
    device: &eframe::wgpu::Device,
    queue: &eframe::wgpu::Queue,
) -> Result<Value> {
    let mut doc = import::parse(import::DEMO, "Courier · authored rig")?;
    let mut history = History::default();
    let arm: Vec<_> = doc.skeleton.bones.keys().copied().collect();
    let mut sleeve = 0;
    let mut trouser = 0;
    let mut boot = 0;
    let mut soles = 0;
    doc.root
        .visit(0, &mut |node, _| match node.source_id.as_str() {
            "arm-sleeve" => sleeve = node.id,
            "left-trouser" => trouser = node.id,
            "left-boot" => boot = node.id,
            "boot-soles" => soles = node.id,
            _ => {}
        });
    ensure!(
        sleeve != 0 && trouser != 0 && boot != 0,
        "Rigging artwork fixture is incomplete"
    );
    let leg = doc.ids.next;
    history.execute(
        &mut doc,
        "Create leg",
        Edit::CreateBone {
            parent: None,
            head: [332., 454.],
            tip: [328., 538.],
            name: "Thigh".into(),
        },
    )?;
    let shin = doc.ids.next;
    history.execute(
        &mut doc,
        "Create shin",
        Edit::CreateBone {
            parent: Some(leg),
            head: [328., 538.],
            tip: [328., 620.],
            name: "Shin".into(),
        },
    )?;
    let leg_binding = doc.auto_binding(trouser, vec![leg, shin])?;
    history.execute(
        &mut doc,
        "Weighted trouser",
        Edit::SetSkinBinding {
            node: trouser,
            binding: Some(leg_binding),
        },
    )?;
    if soles != 0 {
        history.execute(
            &mut doc,
            "Hide combined sole detail",
            Edit::SetVisible {
                node: soles,
                visible: false,
            },
        )?;
    }
    history.execute(
        &mut doc,
        "Rigid boot",
        Edit::SetSkinBinding {
            node: boot,
            binding: Some(Binding::Rigid(shin)),
        },
    )?;
    let Content::Path { geometry, .. } = doc.root.find(sleeve).unwrap().content else {
        unreachable!()
    };
    let point = match doc.geometries[&geometry].contours[0].segments[0].kind {
        SegmentKind::Cubic { to, .. } => to,
        _ => doc.geometries[&geometry].contours[0].start,
    };
    history.execute(
        &mut doc,
        "Correct sleeve weights",
        Edit::SetPointWeights {
            node: sleeve,
            point,
            weights: vec![
                Influence {
                    bone: arm[0],
                    weight: 0.55,
                },
                Influence {
                    bone: arm[1],
                    weight: 0.45,
                },
            ],
            follow_handles: true,
        },
    )?;
    for id in [leg, shin] {
        let mut bone = doc.skeleton.bones[&id].clone();
        bone.limits = Some([-1.4, 1.4]);
        history.execute(&mut doc, "Leg limits", Edit::UpdateBone(bone))?;
    }
    let target = Point::new(294., 604.);
    let mut pose = doc
        .skeleton
        .solve_ik(shin, target, true, &BonePose::new())?;
    pose.insert(arm[0], -0.25);
    pose.insert(arm[1], -1.1);
    let endpoint =
        doc.skeleton.frames(&pose)?[&shin] * Point::new(doc.skeleton.bones[&shin].length, 0.);
    ensure!(
        (endpoint - target).hypot() < 1e-6,
        "Authored leg IK missed its target"
    );
    let geometry_before = doc.geometries.clone();
    let undo_before = history.undo_len();
    history.begin("Pose custom skeleton")?;
    for t in [0.3, 0.6, 1.] {
        history.execute(
            &mut doc,
            "Pose",
            Edit::SetBonePose(pose.iter().map(|(id, a)| (*id, a * t)).collect()),
        )?;
    }
    history.commit();
    ensure!(
        history.undo_len() == undo_before + 1,
        "Pose drag did not coalesce"
    );
    history.execute(
        &mut doc,
        "Pose key",
        Edit::SetBoneKey {
            frame: 24,
            pose: Some(pose.clone()),
        },
    )?;
    let before = doc.skeleton.clone();
    history.execute(&mut doc, "Delete branch", Edit::DeleteBone(leg))?;
    history.undo(&mut doc)?;
    ensure!(
        doc.skeleton == before,
        "Bone deletion undo lost bindings or keys"
    );
    let path = directory.join("m2-workflow.riglab");
    project_io::save(&path, &doc)?;
    let loaded = project_io::load(&path)?.document;
    ensure!(loaded == doc, "M2 rig did not survive save/reopen");
    let mut gpu = render::Gpu::new(device.clone(), queue.clone(), doc.width, doc.height);
    let mut poses = Vec::new();
    for (name, angles, setup) in [
        ("m2-rest", BonePose::new(), true),
        ("m2-rigged", pose, false),
        (
            "m2-deep-bend",
            std::collections::BTreeMap::from([(arm[0], 0.15), (arm[1], -2.3)]),
            false,
        ),
    ] {
        let ops = render::evaluate_pose(&loaded, Pose::default(), &angles, setup)?;
        let cpu = render::cpu(&ops, doc.width, doc.height, Affine::IDENTITY)?;
        gpu.render(&ops, Affine::IDENTITY)?;
        let image = gpu.readback()?;
        let metrics = crate::verify::comparison(cpu.data_as_u8_slice(), image.data_as_u8_slice());
        ensure!(
            metrics["mean_absolute_error_covered_channels"]
                .as_f64()
                .context("Missing comparison")?
                <= 3.
                && metrics["p95_max_channel_error_covered"].as_u64().unwrap() <= 8,
            "M2 CPU/GPU rendering differs"
        );
        render::save_png(&directory.join(format!("{name}-cpu.png")), cpu)?;
        render::save_png(&directory.join(format!("{name}-gpu.png")), image)?;
        poses.push(json!({"name":name,"cpu_vs_gpu":metrics,"passed":true}));
    }
    ensure!(
        geometry_before == doc.geometries,
        "Rig posing changed authored geometry"
    );
    let recovery =
        project_io::RecoveryStore::new(&directory.join("rigging-recovery").join(&doc.document_id))?;
    recovery.checkpoint(&doc, Some(path.clone()), history.revision())?;
    drop(recovery);
    let reader =
        project_io::RecoveryStore::new(&directory.join("rigging-recovery").join(&doc.document_id))?;
    let candidates = reader.scan()?.candidates;
    ensure!(
        candidates.len() == 1 && project_io::load(&candidates[0].path)?.document == doc,
        "Rig recovery changed the scene"
    );
    reader.discard(&candidates[0])?;
    Ok(
        json!({"bones":doc.skeleton.bones.len(),"arbitrary_skeleton":true,"rigid_and_weighted_artwork":true,"manual_point_weights":true,"ik_endpoint_error":(endpoint-target).hypot(),"pose_drag_single_undo":true,"bone_delete_undo":true,"package_and_recovery_round_trip":true,"authored_geometry_unchanged":true,"sample_package":path,"poses":poses}),
    )
}

pub fn workload(device: &eframe::wgpu::Device, queue: &eframe::wgpu::Queue) -> Result<Value> {
    use std::{collections::BTreeMap, time::Instant};
    let mut doc = Document::new("50 bone workload", 1920, 1080)?;
    for row in 0..5 {
        for column in 0..5 {
            let a = doc.ids.allocate()?;
            let b = doc.ids.allocate()?;
            doc.skeleton.bones.insert(
                a,
                Bone {
                    id: a,
                    name: format!("Root {row}-{column}"),
                    parent: None,
                    origin: [110. + column as f64 * 360., 100. + row as f64 * 210.],
                    angle: 0.,
                    length: 72.,
                    limits: None,
                },
            );
            doc.skeleton.bones.insert(
                b,
                Bone {
                    id: b,
                    name: format!("Tip {row}-{column}"),
                    parent: Some(a),
                    origin: [72., 0.],
                    angle: 0.,
                    length: 72.,
                    limits: None,
                },
            );
        }
    }
    let allowed: Vec<_> = doc.skeleton.bones.keys().copied().collect();
    for row in 0..10 {
        for column in 0..10 {
            let mut commands = Vec::new();
            for i in 0..100 {
                let angle = i as f64 * std::f64::consts::TAU / 100.;
                let p = [angle.cos() * 32., angle.sin() * 32.];
                commands.push(if i == 0 {
                    CurveCommand::Move(p)
                } else {
                    CurveCommand::Line(p)
                });
            }
            commands.push(CurveCommand::Close);
            let geometry = doc.add_geometry(&Curve(commands))?;
            let id = doc.ids.allocate()?;
            doc.root.children_mut()?.push(Node {
                id,
                source_id: String::new(),
                name: format!("Shape {row}-{column}"),
                visible: true,
                locked: false,
                transform: Affine::translate((65. + column as f64 * 190., 60. + row as f64 * 106.))
                    .as_coeffs(),
                content: Content::Path {
                    geometry,
                    fill: Some(Paint::Solid([
                        0.16 + column as f32 * 0.04,
                        0.4 + row as f32 * 0.03,
                        0.6,
                        1.,
                    ])),
                    outline: None,
                    even_odd: false,
                    stroke_first: false,
                    bound: false,
                },
            });
            let binding = if (row + column) % 2 == 0 {
                doc.auto_binding(id, allowed.clone())?
            } else {
                let center = doc.world_transform(id)? * Point::ZERO;
                let frames = doc.skeleton.rest_frames()?;
                let bone = allowed
                    .iter()
                    .min_by(|a, b| {
                        ((frames[a] * Point::ZERO) - center)
                            .hypot()
                            .total_cmp(&((frames[b] * Point::ZERO) - center).hypot())
                    })
                    .unwrap();
                Binding::Rigid(*bone)
            };
            doc.skeleton.bindings.insert(id, binding);
        }
    }
    doc.validate()?;
    let authored = doc.geometries.clone();
    let mut gpu = render::Gpu::new(device.clone(), queue.clone(), 1920, 1080);
    let (mut eval, mut cpu, mut gpu_times) = (Vec::new(), Vec::new(), Vec::new());
    for frame in 0..29 {
        let angles: BTreeMap<_, _> = allowed
            .iter()
            .enumerate()
            .map(|(i, id)| (*id, ((frame as f64 * 0.09) + (i as f64 * 0.4)).sin() * 0.22))
            .collect();
        let start = Instant::now();
        let ops = render::evaluate_pose(&doc, Pose::default(), &angles, false)?;
        let evaluated = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        let _ = render::cpu(&ops, 1920, 1080, Affine::IDENTITY)?;
        let raster = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        gpu.render(&ops, Affine::IDENTITY)?;
        device.poll(eframe::wgpu::PollType::wait_indefinitely())?;
        let gpu_time = start.elapsed().as_secs_f64() * 1000.;
        if frame >= 5 {
            eval.push(evaluated);
            cpu.push(raster);
            gpu_times.push(gpu_time);
        }
    }
    ensure!(
        doc.geometries == authored,
        "Workload evaluation changed authored points"
    );
    Ok(
        json!({"bones":50,"hierarchies":"25 independent two-bone chains","shapes":100,"authored_points":10000,"bindings":"50 rigid, 50 weighted; up to four automatic influences per point","resolution":[1920,1080],"warmup_frames":5,"evaluation":crate::verify::timing(eval),"cpu_raster":crate::verify::timing(cpu),"gpu_encode_submit_wait":crate::verify::timing(gpu_times),"limitations":"Synthetic filled polygons without strokes, clips, corrective drivers or recorded input latency. Not a production character benchmark."}),
    )
}
