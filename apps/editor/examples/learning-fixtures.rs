//! Reproducible, original practice documents for the public learning website.
#[allow(dead_code)]
#[path = "../src/import.rs"]
mod import;
#[allow(dead_code)]
#[path = "../src/model.rs"]
mod model;
use anyhow::{Result, ensure};
use scene_core::*;
use std::{collections::BTreeMap, path::Path};

#[path = "support/learning-art.rs"]
mod learning_art;
use learning_art::{bone, id, source};
fn save(dir: &Path, name: &str, d: &Document) -> Result<()> {
    d.validate()?;
    let path = dir.join(format!("{name}.riglab"));
    project_io::save(&path, d)?;
    ensure!(
        project_io::load(&path)?.document == *d,
        "Practice project round trip failed"
    );
    Ok(())
}
fn main() -> Result<()> {
    let dir = std::env::args().nth(1).expect("destination directory");
    let dir = Path::new(&dir);
    std::fs::create_dir_all(dir)?;
    for (name, simple) in [("character-shapes", true), ("character-art", false)] {
        let svg = source(simple, false);
        std::fs::write(dir.join(format!("{name}.svg")), &svg)?;
        save(dir, name, &import::parse(&svg, "Nova · vector character")?)?;
    }
    let mut arm = import::parse(&source(false, false), "Nova · two-bone practice")?;
    let mut h = History::default();
    let upper = bone(
        &mut arm,
        &mut h,
        "Front upper arm",
        None,
        [535., 295.],
        [575., 365.],
    )?;
    let lower = bone(
        &mut arm,
        &mut h,
        "Front forearm",
        Some(upper),
        [575., 365.],
        [561., 436.],
    )?;
    save(dir, "character-bones", &arm)?;
    let upper_shape = id(&arm, "arm-front-upper");
    h.execute(
        &mut arm,
        "Rigid sleeve",
        Edit::SetSkinBinding {
            node: upper_shape,
            binding: Some(Binding::Rigid(upper)),
        },
    )?;
    let lower_shape = id(&arm, "arm-front-lower");
    let weighted = arm.auto_binding(lower_shape, vec![upper, lower])?;
    h.execute(
        &mut arm,
        "Weighted forearm",
        Edit::SetSkinBinding {
            node: lower_shape,
            binding: Some(weighted),
        },
    )?;
    let hand = id(&arm, "hand-front");
    h.execute(
        &mut arm,
        "Rigid hand",
        Edit::SetSkinBinding {
            node: hand,
            binding: Some(Binding::Rigid(lower)),
        },
    )?;
    save(dir, "character-bound", &arm)?;
    let mut rig = import::parse(&source(false, false), "Nova · complete learning rig")?;
    let mut h = History::default();
    let mut bones = BTreeMap::new();
    let hip = bone(
        &mut rig,
        &mut h,
        "Hip root",
        None,
        [480., 400.],
        [480., 350.],
    )?;
    bones.insert("Hip root", hip);
    let torso = bone(
        &mut rig,
        &mut h,
        "Torso",
        Some(hip),
        [480., 400.],
        [480., 280.],
    )?;
    bones.insert("Torso", torso);
    let head = bone(
        &mut rig,
        &mut h,
        "Head",
        Some(torso),
        [480., 280.],
        [480., 157.],
    )?;
    bones.insert("Head", head);
    for (side, head, knee, ankle, toe, shoulder, elbow, hand) in [
        (
            "Back",
            [460., 400.],
            [445., 500.],
            [450., 598.],
            [410., 610.],
            [425., 295.],
            [385., 365.],
            [407., 435.],
        ),
        (
            "Front",
            [500., 400.],
            [520., 500.],
            [515., 598.],
            [555., 610.],
            [535., 295.],
            [575., 365.],
            [561., 436.],
        ),
    ] {
        let thigh = bone(
            &mut rig,
            &mut h,
            &format!("{side} thigh"),
            Some(hip),
            head,
            knee,
        )?;
        let shin = bone(
            &mut rig,
            &mut h,
            &format!("{side} shin"),
            Some(thigh),
            knee,
            ankle,
        )?;
        let foot = bone(
            &mut rig,
            &mut h,
            &format!("{side} foot"),
            Some(shin),
            ankle,
            toe,
        )?;
        let ua = bone(
            &mut rig,
            &mut h,
            &format!("{side} upper arm"),
            Some(torso),
            shoulder,
            elbow,
        )?;
        let fa = bone(
            &mut rig,
            &mut h,
            &format!("{side} forearm"),
            Some(ua),
            elbow,
            hand,
        )?;
        let keys = if side == "Back" {
            [
                "Back thigh",
                "Back shin",
                "Back foot",
                "Back upper arm",
                "Back forearm",
            ]
        } else {
            [
                "Front thigh",
                "Front shin",
                "Front foot",
                "Front upper arm",
                "Front forearm",
            ]
        };
        for (k, b) in keys.into_iter().zip([thigh, shin, foot, ua, fa]) {
            bones.insert(k, b);
        }
        let prefix = side.to_lowercase();
        for (part, b) in [
            (format!("leg-{prefix}-upper"), thigh),
            (format!("leg-{prefix}-lower"), shin),
            (format!("knee-{prefix}"), thigh),
            (format!("foot-{prefix}"), foot),
            (format!("arm-{prefix}-upper"), ua),
            (format!("arm-{prefix}-lower"), fa),
            (format!("hand-{prefix}"), fa),
        ] {
            let n = id(&rig, &part);
            h.execute(
                &mut rig,
                "Bind learning part",
                Edit::SetSkinBinding {
                    node: n,
                    binding: Some(Binding::Rigid(b)),
                },
            )?;
        }
    }
    let n = id(&rig, "torso");
    h.execute(
        &mut rig,
        "Bind torso",
        Edit::SetSkinBinding {
            node: n,
            binding: Some(Binding::Rigid(torso)),
        },
    )?;
    let n = id(&rig, "neck");
    h.execute(
        &mut rig,
        "Bind neck",
        Edit::SetSkinBinding {
            node: n,
            binding: Some(Binding::Rigid(head)),
        },
    )?;
    let mut head_parts = Vec::new();
    rig.root
        .find(id(&rig, "head"))
        .unwrap()
        .visit(0, &mut |n, _| {
            if matches!(n.content, Content::Path { .. }) {
                head_parts.push(n.id);
            }
        });
    for n in head_parts {
        h.execute(
            &mut rig,
            "Bind head",
            Edit::SetSkinBinding {
                node: n,
                binding: Some(Binding::Rigid(head)),
            },
        )?;
    }
    save(dir, "character-rig", &rig)?;
    for frame in [0, 3, 6, 9, 12, 15, 18, 21, 24] {
        let phase = frame as f64 / 24. * std::f64::consts::TAU;
        let f = -0.30 * phase.cos();
        let b = -f;
        let fs = -0.55 * phase.sin().max(0.);
        let bs = 0.55 * (-phase.sin()).max(0.);
        let mut pose = BonePose::new();
        for (name, a) in [
            ("Front thigh", f),
            ("Back thigh", b),
            ("Front shin", fs),
            ("Back shin", bs),
            ("Front foot", -f - fs),
            ("Back foot", -b - bs),
            ("Front upper arm", 0.22 * phase.cos()),
            ("Back upper arm", -0.22 * phase.cos()),
            ("Front forearm", -0.12),
            ("Back forearm", 0.12),
        ] {
            pose.insert(bones[name], a);
        }
        h.execute(
            &mut rig,
            "Key walk phase",
            Edit::KeyPose {
                frame,
                pose,
                create: true,
                only_changed: false,
            },
        )?;
    }
    for track in rig.animation.tracks.values_mut() {
        for key in &mut track.keys {
            key.interpolation = Interpolation::Linear;
        }
    }
    rig.animation.shot.end = 24;
    rig.name = "Nova · 24-frame walk study".into();
    save(dir, "walk-cycle", &rig)?;
    let mut turn = import::parse(&source(false, true), "Nova · drawn head turn")?;
    let mut h = History::default();
    let views = id(&turn, "head-views");
    h.execute(
        &mut turn,
        "Configure head switch",
        Edit::NewControl(NewControl::Switch { group: views }),
    )?;
    for (frame, view) in [
        (0, "view-front"),
        (8, "view-quarter"),
        (16, "view-side"),
        (24, "view-front"),
    ] {
        let child = id(&turn, view);
        h.execute(
            &mut turn,
            "Key drawn view",
            Edit::SetAnimationKey {
                target: Channel::SwitchChild(views),
                frame,
                value: AnimValue::Choice(Some(child)),
                interpolation: Interpolation::Step,
            },
        )?;
    }
    turn.animation.shot.end = 24;
    save(dir, "character-turn", &turn)?;
    let texture = dir.join("texture-grain.png");
    let mut pixels = Vec::new();
    for y in 0..128_u32 {
        for x in 0..128_u32 {
            let r = ((x * 149 + y * 227 + x * y * 13) % 31) as i16 - 15;
            let fleck = if (x * 11 + y * 7) % 53 == 0 { 20 } else { 0 };
            for c in [72, 154, 136] {
                pixels.push((c + r + fleck).clamp(0, 255) as u8);
            }
            pixels.push(255);
        }
    }
    let mut enc = png::Encoder::new(std::fs::File::create(&texture)?, 128, 128);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&pixels)?;
    let mut tex = import::parse(&source(false, false), "Nova · texture compositing")?;
    let mut h = History::default();
    let root = tex.root.id;
    let group = tex.ids.next;
    h.execute(
        &mut tex,
        "Texture group",
        Edit::NewGroup {
            parent: root,
            name: "Jacket texture".into(),
        },
    )?;
    tex.root.find_mut(group).unwrap().source_id = "jacket-texture".into();
    let hash = tex.add_png("Practice grain", std::fs::read(&texture)?)?;
    let image = Node {
        id: tex.ids.allocate()?,
        source_id: "texture-image".into(),
        name: "Grain image".into(),
        visible: true,
        locked: false,
        transform: [1.1, 0., 0., 0.95, 410., 280.],
        content: Content::Image {
            asset: hash,
            width: 128,
            height: 128,
        },
    };
    tex.root
        .find_mut(group)
        .unwrap()
        .children_mut()?
        .push(image);
    save(dir, "texture-import", &tex)?;
    let mut mask = tex.root.find(id(&tex, "torso")).unwrap().clone();
    mask.id = tex.ids.allocate()?;
    mask.name = "Jacket silhouette mask".into();
    mask.source_id = "jacket-mask".into();
    if let Content::Path { fill, outline, .. } = &mut mask.content {
        *fill = Some(Paint::Solid([1., 1., 1., 1.]));
        *outline = None;
    }
    let mask_id = mask.id;
    tex.root.find_mut(group).unwrap().children_mut()?.push(mask);
    h.execute(
        &mut tex,
        "Mask jacket texture",
        Edit::Art(Box::new(ArtEdit::Effect {
            group,
            effect: Some(GroupEffect {
                blend: LayerBlend::Multiply,
                mask: Some(AlphaMask {
                    mode: MaskMode::Alpha,
                    source: mask_id,
                    inverted: false,
                }),
            }),
        })),
    )?;
    save(dir, "texture-art", &tex)?;
    println!(
        "Created original Nova artwork, staged rig, 24-frame walk, head-view switch and texture projects in {}",
        dir.display()
    );
    Ok(())
}
