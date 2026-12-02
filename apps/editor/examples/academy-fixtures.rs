//! Original editable academy exercises. Every checkpoint validates and round trips natively.
#[allow(dead_code, unused_imports)]
#[path = "../src/import.rs"]
mod import;
#[allow(dead_code, unused_imports)]
#[path = "support/learning-art.rs"]
mod learning_art;
#[allow(dead_code, unused_imports)]
#[path = "../src/model.rs"]
mod model;
use anyhow::{Context, Result, ensure};
use learning_art::{bone, id, source};
use scene_core::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
fn key(d: &mut Document, c: Channel, f: u32, v: AnimValue, i: Interpolation) -> Result<()> {
    History::default().execute(
        d,
        "Academy key",
        Edit::SetAnimationKey {
            target: c,
            frame: f,
            value: v,
            interpolation: i,
        },
    )?;
    Ok(())
}
fn load(p: &Path) -> Result<Document> {
    Ok(project_io::load(p)?.document)
}
// The fixture metadata stays adjacent to the saved document for reproducibility.
#[allow(clippy::too_many_arguments)]
fn stage(
    out: &Path,
    manifest: &mut Vec<Value>,
    slug: &str,
    which: &str,
    d: &Document,
    view: &str,
    select: &str,
    frame: u32,
    setup: bool,
) -> Result<()> {
    d.validate().with_context(|| format!("{slug}-{which}"))?;
    let dir = out.join(slug);
    std::fs::create_dir_all(&dir)?;
    let p = dir.join(format!("{which}.riglab"));
    project_io::save(&p, d)?;
    ensure!(load(&p)? == *d, "{slug} {which} roundtrip");
    for f in [0, frame, d.animation.shot.end - 1] {
        d.evaluate_frame(FrameTime::frame(f))?;
    }
    let mut layers = Vec::new();
    d.root.visit(0, &mut |n, _| {
        layers.push(json!({"id":n.id,"name":n.name,"sourceId":n.source_id}))
    });
    manifest.push(json!({"project":slug,"stage":which,"src":format!("assets/projects/{slug}/{which}.riglab"),
  "sha256":asset_hash(&std::fs::read(&p)?),"bytes":std::fs::metadata(p)?.len(),"shot":d.animation.shot,
  "view":view,"selection":select,"frame":frame,"setup":setup,"name":d.name,"layers":layers,
  "bones":d.skeleton.bones.values().map(|b|json!({"id":b.id,"name":b.name})).collect::<Vec<_>>(),
  "features":{"tracks":d.animation.tracks.len(),"switches":d.controls.switches.len(),"characters":d.characters.rigs.len(),"correctives":d.controls.correctives.len(),"meshes":d.controls.meshes.len(),"audioClips":d.media.clips.len(),"mouthCues":d.media.cues.len()}}));
    Ok(())
}
fn art(simple: bool) -> Result<Document> {
    import::parse(&source(simple, false), "Nova · character construction")
}
fn face(kind: &str) -> Result<Document> {
    let eyes = if kind == "blink" {
        r##"<g id="eyes" data-name="Eyes"><g id="open" data-name="Open"><circle cx="425" cy="310" r="16"/><circle cx="535" cy="310" r="16"/></g><g id="half" data-name="Half"><path d="M409 310H441M519 310H551" stroke="#203d43" stroke-width="12"/></g><g id="closed" data-name="Closed"><path d="M409 312Q425 325 441 312M519 312Q535 325 551 312" fill="none" stroke="#203d43" stroke-width="7"/></g></g>"##
    } else {
        r##"<circle id="eye-left" data-name="Eye left" cx="425" cy="310" r="16"/><circle id="eye-right" data-name="Eye right" cx="535" cy="310" r="16"/>"##
    };
    let mouth = if kind == "mouth" {
        r##"<g id="mouth" data-name="Mouth"><g id="rest" data-name="Rest"><path d="M443 390Q480 405 517 390" fill="none" stroke="#943e4d" stroke-width="9"/></g><g id="mouth-open" data-name="Open"><ellipse cx="480" cy="397" rx="30" ry="39" fill="#702f43"/><ellipse cx="480" cy="417" rx="21" ry="12" fill="#f28991"/></g><g id="wide" data-name="Wide"><ellipse cx="480" cy="395" rx="47" ry="21" fill="#702f43"/></g></g>"##
    } else {
        r##"<path id="mouth" data-name="Mouth" d="M440 385Q480 426 520 385" fill="none" stroke="#943e4d" stroke-width="9" stroke-linecap="round"/>"##
    };
    let mut d = import::parse(
        &format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="720"><rect id="background" width="960" height="720" fill="#edf3f2"/><g id="face" data-name="Face"><ellipse id="head" data-name="Head" cx="480" cy="340" rx="164" ry="182" fill="#efbd99"/><path id="hair" data-name="Hair" d="M317 290Q310 123 482 143Q640 130 645 290L601 222Q477 276 356 216Z" fill="#203d43"/><g fill="#203d43">{eyes}</g>{mouth}</g></svg>"##
        ),
        "Mira · face study",
    )?;
    d.animation.shot.end = 24;
    Ok(d)
}
fn switch(d: &mut Document, g: Id) -> Result<()> {
    History::default().execute(
        d,
        "Create switch",
        Edit::NewControl(NewControl::Switch { group: g }),
    )?;
    Ok(())
}
fn choices(d: &mut Document, g: Id, values: &[(u32, &str)]) -> Result<()> {
    for (f, s) in values {
        let n = id(d, s);
        key(
            d,
            Channel::SwitchChild(g),
            *f,
            AnimValue::Choice(Some(n)),
            Interpolation::Step,
        )?;
    }
    Ok(())
}
fn waveform(seconds: u32) -> Vec<u8> {
    let n = 16000 * seconds;
    let mut pcm = Vec::new();
    for i in 0..n {
        let t = i as f64 / 16000.;
        let pulse = if (t * 4.) % 2. < 1.4 { 1. } else { 0. };
        let amp = ((t * std::f64::consts::TAU * 170.).sin() * 0.17 * pulse * 32767.) as i16;
        pcm.extend(amp.to_le_bytes());
    }
    let mut b = b"RIFF".to_vec();
    b.extend((36 + pcm.len() as u32).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16_u32.to_le_bytes());
    b.extend(1_u16.to_le_bytes());
    b.extend(1_u16.to_le_bytes());
    b.extend(16000_u32.to_le_bytes());
    b.extend(32000_u32.to_le_bytes());
    b.extend(2_u16.to_le_bytes());
    b.extend(16_u16.to_le_bytes());
    b.extend(b"data");
    b.extend((pcm.len() as u32).to_le_bytes());
    b.extend(pcm);
    b
}
fn add_audio(d: &mut Document, g: Id, start: u32) -> Result<()> {
    let mut h = History::default();
    h.execute(
        d,
        "Timing tone",
        MediaEdit::ImportAudio {
            name: "Original synthetic timing guide · not speech".into(),
            bytes: waveform(1),
            start,
        }
        .into(),
    )?;
    let clip = *d.media.clips.keys().next_back().unwrap();
    let children = d
        .root
        .find(g)
        .unwrap()
        .children()?
        .iter()
        .map(|n| n.id)
        .collect::<Vec<_>>();
    for (a, b, c) in [(0, 4, 0), (4, 8, 1), (8, 12, 2), (12, 16, 1), (16, 24, 0)] {
        h.execute(
            d,
            "Mouth cue",
            MediaEdit::Cue(MouthCue {
                id: 0,
                clip,
                group: g,
                start: start + a,
                end: start + b,
                child: Some(children[c]),
                viseme: None,
            })
            .into(),
        )?;
    }
    Ok(())
}
fn rig_bone(d: &Document, name: &str) -> Id {
    d.skeleton
        .bones
        .values()
        .find(|b| b.name == name)
        .unwrap()
        .id
}
fn animate(d: &mut Document, run: bool) -> Result<()> {
    d.animation.tracks.clear();
    d.animation.shot.end = if run { 16 } else { 24 };
    let end = d.animation.shot.end;
    for f in (0..=end).step_by(2) {
        let p = f as f64 / end as f64 * std::f64::consts::TAU;
        for (name, a) in [
            ("Front thigh", -0.5 * p.cos()),
            ("Back thigh", 0.5 * p.cos()),
            ("Front shin", -0.8 * p.sin().max(0.)),
            ("Back shin", -0.8 * (-p.sin()).max(0.)),
            ("Front upper arm", 0.4 * p.cos()),
            ("Back upper arm", -0.4 * p.cos()),
            ("Front forearm", -0.4),
            ("Back forearm", 0.4),
        ] {
            let b = rig_bone(d, name);
            key(
                d,
                Channel::BoneAngle(b),
                f,
                AnimValue::Angle(a),
                Interpolation::Smooth,
            )?;
        }
    }
    Ok(())
}
fn mouth_on_rig(d: &mut Document) -> Result<Id> {
    let head = id(d, "head");
    let smile = id(d, "smile");
    d.root.find_mut(smile).unwrap().visible = false;
    let g = d.ids.next;
    History::default().execute(
        d,
        "Mouth group",
        Edit::NewGroup {
            parent: head,
            name: "Mouth".into(),
        },
    )?;
    let mut h = History::default();
    for (name, rx, ry) in [("Rest", 12., 2.), ("Open", 10., 13.), ("Wide", 18., 5.)] {
        h.execute(
            d,
            "Mouth view",
            ArtEdit::Draw {
                parent: g,
                name: name.into(),
                shape: DrawingShape::Ellipse {
                    from: [480. - rx, 247. - ry],
                    to: [480. + rx, 247. + ry],
                },
                fill: Some(Paint::Solid([0.42, 0.15, 0.23, 1.])),
                outline: None,
                style: None,
            }
            .into(),
        )?;
        let node = d.root.find(g).unwrap().children()?.last().unwrap().id;
        let b = rig_bone(d, "Head");
        h.execute(
            d,
            "Bind mouth",
            Edit::SetSkinBinding {
                node,
                binding: Some(Binding::Rigid(b)),
            },
        )?;
    }
    switch(d, g)?;
    Ok(g)
}
fn main() -> Result<()> {
    let dest = PathBuf::from(std::env::args().nth(1).context("Output asset directory")?);
    std::fs::create_dir_all(&dest)?;
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../website/dist/assets/projects");
    let mut m = Vec::new();
    let mut d = face("simple")?;
    let full = d.clone();
    let head = id(&d, "head");
    let face_id = id(&d, "face");
    d.root
        .find_mut(face_id)
        .unwrap()
        .children_mut()?
        .retain(|n| n.id == head);
    stage(
        &dest,
        &mut m,
        "simple-face",
        "start",
        &d,
        "drawing",
        "Head",
        0,
        true,
    )?;
    let mut mid = full.clone();
    let mouth = id(&mid, "mouth");
    mid.root.find_mut(mouth).unwrap().visible = false;
    stage(
        &dest,
        &mut m,
        "simple-face",
        "checkpoint",
        &mid,
        "drawing",
        "Eye left",
        0,
        true,
    )?;
    stage(
        &dest,
        &mut m,
        "simple-face",
        "finished",
        &full,
        "drawing",
        "Mouth",
        0,
        true,
    )?;
    let start = art(true)?;
    let done = art(false)?;
    stage(
        &dest,
        &mut m,
        "cartoon-character",
        "start",
        &start,
        "drawing",
        "Torso",
        0,
        true,
    )?;
    let mut mid = done.clone();
    let hd = id(&mid, "head");
    mid.root.find_mut(hd).unwrap().visible = false;
    stage(
        &dest,
        &mut m,
        "cartoon-character",
        "checkpoint",
        &mid,
        "layers",
        "Torso",
        0,
        true,
    )?;
    stage(
        &dest,
        &mut m,
        "cartoon-character",
        "finished",
        &done,
        "drawing",
        "Torso",
        0,
        true,
    )?;
    let mut ball = import::parse(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="720"><rect width="960" height="720" fill="#edf3f2"/><path id="ground" data-name="Ground" d="M100 610H860" stroke="#57777a" stroke-width="4"/><circle id="ball" data-name="Ball" cx="0" cy="0" transform="translate(480 240)" r="54" fill="#ef8a50"/></svg>"##,
        "Bouncing ball · spacing study",
    )?;
    ball.animation.shot.end = 24;
    let b = id(&ball, "ball");
    stage(
        &dest,
        &mut m,
        "bouncing-ball",
        "start",
        &ball,
        "timeline",
        "Ball",
        0,
        true,
    )?;
    for (f, y) in [(0, 0.), (6, 170.), (12, 316.)] {
        key(
            &mut ball,
            Channel::LayerPosition(b),
            f,
            AnimValue::Vector([0., y]),
            Interpolation::Smooth,
        )?;
    }
    stage(
        &dest,
        &mut m,
        "bouncing-ball",
        "checkpoint",
        &ball,
        "timeline",
        "Ball",
        12,
        false,
    )?;
    for (f, y) in [(18, 170.), (24, 0.)] {
        key(
            &mut ball,
            Channel::LayerPosition(b),
            f,
            AnimValue::Vector([0., y]),
            Interpolation::Smooth,
        )?;
    }
    for (f, v) in [
        (0, [1., 1.]),
        (10, [0.9, 1.1]),
        (12, [1.2, 0.85]),
        (14, [0.9, 1.1]),
        (24, [1., 1.]),
    ] {
        key(
            &mut ball,
            Channel::LayerScale(b),
            f,
            AnimValue::Vector(v),
            Interpolation::Smooth,
        )?;
    }
    stage(
        &dest,
        &mut m,
        "bouncing-ball",
        "finished",
        &ball,
        "curves",
        "Ball",
        6,
        false,
    )?;
    for (slug, kind, group, seq) in [
        (
            "blinking-eyes",
            "blink",
            "eyes",
            vec![
                (0, "open"),
                (9, "half"),
                (10, "closed"),
                (12, "half"),
                (13, "open"),
                (23, "open"),
            ],
        ),
        (
            "mouth-switches",
            "mouth",
            "mouth",
            vec![(0, "rest"), (6, "mouth-open"), (12, "wide"), (18, "rest")],
        ),
    ] {
        let mut d = face(kind)?;
        stage(
            &dest,
            &mut m,
            slug,
            "start",
            &d,
            "layers",
            if kind == "blink" { "Eyes" } else { "Mouth" },
            0,
            true,
        )?;
        let g = id(&d, group);
        switch(&mut d, g)?;
        choices(&mut d, g, &seq[..2])?;
        stage(
            &dest,
            &mut m,
            slug,
            "checkpoint",
            &d,
            "switches",
            if kind == "blink" { "Eyes" } else { "Mouth" },
            seq[1].0,
            false,
        )?;
        choices(&mut d, g, &seq[2..])?;
        stage(
            &dest,
            &mut m,
            slug,
            "finished",
            &d,
            "timeline",
            if kind == "blink" { "Eyes" } else { "Mouth" },
            seq[2].0,
            false,
        )?;
    }
    let mut pend = import::parse(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="720"><rect width="960" height="720" fill="#edf3f2"/><path d="M300 140H660" stroke="#203d43" stroke-width="10"/><g id="pendulum" data-name="Pendulum" transform="translate(480 150)"><path d="M0 0V320" stroke="#58797b" stroke-width="9"/><circle cx="0" cy="350" r="52" fill="#e79a55"/></g><circle cx="480" cy="150" r="12" fill="#203d43"/></svg>"##,
        "Pendulum · a fixed pivot",
    )?;
    pend.animation.shot.end = 24;
    let n = id(&pend, "pendulum");
    stage(
        &dest, &mut m, "pendulum", "start", &pend, "layers", "Pendulum", 0, true,
    )?;
    // The group has a local origin at the hinge. The UI custom pivot is view-only.
    key(
        &mut pend,
        Channel::LayerRotation(n),
        0,
        AnimValue::Angle((-25_f64).to_radians()),
        Interpolation::Smooth,
    )?;
    key(
        &mut pend,
        Channel::LayerRotation(n),
        12,
        AnimValue::Angle(25_f64.to_radians()),
        Interpolation::Smooth,
    )?;
    stage(
        &dest,
        &mut m,
        "pendulum",
        "checkpoint",
        &pend,
        "curves",
        "Pendulum",
        12,
        false,
    )?;
    key(
        &mut pend,
        Channel::LayerRotation(n),
        24,
        AnimValue::Angle((-25_f64).to_radians()),
        Interpolation::Smooth,
    )?;
    stage(
        &dest, &mut m, "pendulum", "finished", &pend, "curves", "Pendulum", 6, false,
    )?;
    let rig = load(&base.join("character-rig.riglab"))?;
    let raw = art(false)?;
    for (slug, parts) in [("arm-rig", 0), ("leg-rig", 1), ("full-body-skeleton", 2)] {
        stage(
            &dest, &mut m, slug, "start", &raw, "bones", "Torso", 0, true,
        )?;
        let mut mid = if parts == 0 {
            load(&base.join("character-bones.riglab"))?
        } else if parts == 1 {
            let mut x = raw.clone();
            let mut h = History::default();
            let a = bone(
                &mut x,
                &mut h,
                "Front thigh",
                None,
                [500., 400.],
                [520., 500.],
            )?;
            bone(
                &mut x,
                &mut h,
                "Front shin",
                Some(a),
                [520., 500.],
                [515., 598.],
            )?;
            x
        } else {
            let mut x = rig.clone();
            x.skeleton.bindings.clear();
            x
        };
        stage(
            &dest,
            &mut m,
            slug,
            "checkpoint",
            &mid,
            "bones",
            if parts == 0 {
                "Front forearm"
            } else {
                "Front shin artwork"
            },
            0,
            true,
        )?;
        if parts == 0 {
            mid = load(&base.join("character-bound.riglab"))?;
        } else if parts == 1 {
            let mut h = History::default();
            for (s, bn) in [
                ("leg-front-upper", "Front thigh"),
                ("knee-front", "Front thigh"),
                ("leg-front-lower", "Front shin"),
                ("foot-front", "Front shin"),
            ] {
                let node = id(&mid, s);
                let bone = rig_bone(&mid, bn);
                h.execute(
                    &mut mid,
                    "Bind leg",
                    Edit::SetSkinBinding {
                        node,
                        binding: Some(Binding::Rigid(bone)),
                    },
                )?;
            }
        } else {
            mid = rig.clone();
        }
        stage(
            &dest,
            &mut m,
            slug,
            "finished",
            &mid,
            "binding",
            if parts == 0 {
                "Front forearm"
            } else {
                "Front shin artwork"
            },
            0,
            true,
        )?;
    }
    let mut wave = rig.clone();
    wave.animation.shot.end = 48;
    stage(
        &dest,
        &mut m,
        "waving-hand",
        "start",
        &wave,
        "bones",
        "Front forearm",
        0,
        true,
    )?;
    let upper = rig_bone(&wave, "Front upper arm");
    let lower = rig_bone(&wave, "Front forearm");
    for (f, a) in [(0, 0.), (12, -1.4)] {
        key(
            &mut wave,
            Channel::BoneAngle(upper),
            f,
            AnimValue::Angle(a),
            Interpolation::Smooth,
        )?;
    }
    stage(
        &dest,
        &mut m,
        "waving-hand",
        "checkpoint",
        &wave,
        "timeline",
        "Front forearm",
        12,
        false,
    )?;
    for (f, a) in [
        (0, 0.),
        (12, -0.8),
        (18, -1.2),
        (24, -0.6),
        (30, -1.2),
        (36, -0.8),
        (47, 0.),
    ] {
        key(
            &mut wave,
            Channel::BoneAngle(lower),
            f,
            AnimValue::Angle(a),
            Interpolation::Smooth,
        )?;
    }
    key(
        &mut wave,
        Channel::BoneAngle(upper),
        47,
        AnimValue::Angle(0.),
        Interpolation::Smooth,
    )?;
    stage(
        &dest,
        &mut m,
        "waving-hand",
        "finished",
        &wave,
        "timeline",
        "Front forearm",
        24,
        false,
    )?;
    let walk = load(&base.join("walk-cycle.riglab"))?;
    stage(
        &dest,
        &mut m,
        "walk-cycle",
        "start",
        &rig,
        "bones",
        "Nova",
        0,
        true,
    )?;
    let mut mid = walk.clone();
    for t in mid.animation.tracks.values_mut() {
        t.keys.retain(|k| k.frame <= 6)
    }
    stage(
        &dest,
        &mut m,
        "walk-cycle",
        "checkpoint",
        &mid,
        "timeline",
        "Nova",
        6,
        false,
    )?;
    stage(
        &dest,
        &mut m,
        "walk-cycle",
        "finished",
        &walk,
        "timeline",
        "Nova",
        12,
        false,
    )?;
    let turn = load(&base.join("character-turn.riglab"))?;
    let mut mid = turn.clone();
    mid.animation.tracks.clear();
    let mut start = mid.clone();
    start.controls.switches.clear();
    stage(
        &dest,
        &mut m,
        "head-turn",
        "start",
        &start,
        "layers",
        "Head views",
        0,
        true,
    )?;
    stage(
        &dest,
        &mut m,
        "head-turn",
        "checkpoint",
        &mid,
        "switches",
        "Head views",
        0,
        true,
    )?;
    stage(
        &dest,
        &mut m,
        "head-turn",
        "finished",
        &turn,
        "timeline",
        "Head views",
        16,
        false,
    )?;
    // Expressions are complete alternative face drawings, kept as direct children of one switch.
    let mut expressions = import::parse(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="720"><rect width="960" height="720" fill="#edf3f2"/><g id="expressions" data-name="Face expressions"><g id="neutral" data-name="Neutral"><circle cx="480" cy="340" r="175" fill="#efbd99"/><circle cx="425" cy="310" r="15" fill="#203d43"/><circle cx="535" cy="310" r="15" fill="#203d43"/><path d="M445 402H515" stroke="#943e4d" stroke-width="8"/></g><g id="happy" data-name="Happy"><circle cx="480" cy="340" r="175" fill="#efbd99"/><path d="M405 312Q425 285 445 312M515 312Q535 285 555 312M430 390Q480 465 530 390" fill="none" stroke="#943e4d" stroke-width="9"/></g><g id="surprised" data-name="Surprised"><circle cx="480" cy="340" r="175" fill="#efbd99"/><circle cx="425" cy="310" r="19" fill="#203d43"/><circle cx="535" cy="310" r="19" fill="#203d43"/><ellipse cx="480" cy="411" rx="26" ry="36" fill="#943e4d"/></g></g></svg>"##,
        "Mira · expressions",
    )?;
    expressions.animation.shot.end = 48;
    stage(
        &dest,
        &mut m,
        "facial-expressions",
        "start",
        &expressions,
        "layers",
        "Face expressions",
        0,
        true,
    )?;
    let g = id(&expressions, "expressions");
    switch(&mut expressions, g)?;
    stage(
        &dest,
        &mut m,
        "facial-expressions",
        "checkpoint",
        &expressions,
        "switches",
        "Face expressions",
        0,
        true,
    )?;
    choices(
        &mut expressions,
        g,
        &[
            (0, "neutral"),
            (12, "happy"),
            (24, "surprised"),
            (36, "neutral"),
        ],
    )?;
    stage(
        &dest,
        &mut m,
        "facial-expressions",
        "finished",
        &expressions,
        "timeline",
        "Face expressions",
        24,
        false,
    )?;
    let mut talk = face("mouth")?;
    let g = id(&talk, "mouth");
    switch(&mut talk, g)?;
    stage(
        &dest,
        &mut m,
        "talking-character",
        "start",
        &talk,
        "switches",
        "Mouth",
        0,
        true,
    )?;
    History::default().execute(
        &mut talk,
        "Audio",
        MediaEdit::ImportAudio {
            name: "Original timing tone · replace with your voice".into(),
            bytes: waveform(1),
            start: 0,
        }
        .into(),
    )?;
    stage(
        &dest,
        &mut m,
        "talking-character",
        "checkpoint",
        &talk,
        "audio",
        "Mouth",
        4,
        false,
    )?;
    talk.media = Media::default();
    add_audio(&mut talk, g, 0)?;
    stage(
        &dest,
        &mut m,
        "talking-character",
        "finished",
        &talk,
        "audio",
        "Mouth",
        8,
        false,
    )?;
    std::fs::write(dest.join("timing-guide.wav"), waveform(1))?;
    let mut reuse = rig.clone();
    stage(
        &dest,
        &mut m,
        "reusable-rig",
        "start",
        &reuse,
        "bones",
        "Nova",
        0,
        true,
    )?;
    let branch = id(&reuse, "character");
    let mut h = History::default();
    h.execute(
        &mut reuse,
        "Register Nova",
        CharacterEdit::Register {
            branch,
            name: "Nova".into(),
        }
        .into(),
    )?;
    stage(
        &dest,
        &mut m,
        "reusable-rig",
        "checkpoint",
        &reuse,
        "characters",
        "character",
        0,
        true,
    )?;
    h.execute(
        &mut reuse,
        "Wave action",
        ActionEdit::New {
            owner: branch,
            name: "Hello wave".into(),
            duration: 48,
        }
        .into(),
    )?;
    let a = *reuse.controls.actions.keys().next().unwrap();
    let mut draft = reuse.action_document(a)?;
    for t in wave.animation.tracks.values() {
        for k in &t.keys {
            key(
                &mut draft,
                t.target.clone(),
                k.frame,
                k.value.clone(),
                k.interpolation,
            )?;
        }
    }
    let edit = reuse.action_update(a, &draft)?;
    h.execute(&mut reuse, "Apply wave", edit)?;
    h.execute(
        &mut reuse,
        "Place action",
        Edit::NewControl(NewControl::Clip {
            action: a,
            start: 0,
        }),
    )?;
    reuse.animation.shot.end = 48;
    stage(
        &dest,
        &mut m,
        "reusable-rig",
        "finished",
        &reuse,
        "actions",
        "character",
        24,
        false,
    )?;
    let mut correct = face("simple")?;
    stage(
        &dest,
        &mut m,
        "facial-correctives",
        "start",
        &correct,
        "drawing",
        "Mouth",
        0,
        true,
    )?;
    let mut h = History::default();
    let b = bone(
        &mut correct,
        &mut h,
        "Smile driver",
        None,
        [710., 230.],
        [790., 230.],
    )?;
    let n = id(&correct, "mouth");
    h.execute(
        &mut correct,
        "Smile correction",
        Edit::NewControl(NewControl::Corrective {
            name: "Smile curve".into(),
            node: n,
            bone: b,
            rest_angle: 0.,
            full_angle: 30_f64.to_radians(),
        }),
    )?;
    stage(
        &dest,
        &mut m,
        "facial-correctives",
        "checkpoint",
        &correct,
        "correctives",
        "Mouth",
        0,
        true,
    )?;
    let geom = node_geometry(&correct, n)?;
    let pts = geom.points.keys().copied().collect::<Vec<_>>();
    let c = correct.controls.correctives.values_mut().next().unwrap();
    for (p, dy) in pts.iter().zip([-14., 12., -14.]) {
        c.deltas.insert(*p, [0., dy]);
    }
    for (f, a) in [(0, 0.), (12, 30.), (24, 0.)] {
        key(
            &mut correct,
            Channel::BoneAngle(b),
            f,
            AnimValue::Angle(f64::to_radians(a)),
            Interpolation::Smooth,
        )?;
    }
    stage(
        &dest,
        &mut m,
        "facial-correctives",
        "finished",
        &correct,
        "correctives",
        "Mouth",
        12,
        false,
    )?;
    let mut mesh = raw.clone();
    stage(
        &dest,
        &mut m,
        "limb-mesh",
        "start",
        &mesh,
        "drawing",
        "Front forearm",
        0,
        true,
    )?;
    let n = id(&mesh, "arm-front-lower");
    History::default().execute(
        &mut mesh,
        "Limb cage",
        Edit::NewControl(NewControl::Mesh {
            node: n,
            columns: 3,
            rows: 3,
        }),
    )?;
    stage(
        &dest,
        &mut m,
        "limb-mesh",
        "checkpoint",
        &mesh,
        "mesh",
        "Front forearm",
        0,
        true,
    )?;
    let me = mesh.controls.meshes.values().next().unwrap().clone();
    for (v, x) in me.vertices {
        for (f, scale) in [(0, 0.), (12, 1.), (24, 0.)] {
            let t = ((x.rest[1] - 360.) / 80.).clamp(0., 1.);
            key(
                &mut mesh,
                Channel::MeshVertex {
                    mesh: me.id,
                    vertex: v,
                },
                f,
                AnimValue::Vector([14. * t * scale, -3. * t * scale]),
                Interpolation::Smooth,
            )?;
        }
    }
    stage(
        &dest,
        &mut m,
        "limb-mesh",
        "finished",
        &mesh,
        "mesh",
        "Front forearm",
        12,
        false,
    )?;
    let mut run = rig.clone();
    stage(
        &dest,
        &mut m,
        "run-cycle",
        "start",
        &run,
        "bones",
        "Nova",
        0,
        true,
    )?;
    animate(&mut run, true)?;
    let mut mid = run.clone();
    for t in mid.animation.tracks.values_mut() {
        t.keys.retain(|k| k.frame <= 8);
    }
    stage(
        &dest,
        &mut m,
        "run-cycle",
        "checkpoint",
        &mid,
        "timeline",
        "Nova",
        8,
        false,
    )?;
    stage(
        &dest,
        &mut m,
        "run-cycle",
        "finished",
        &run,
        "timeline",
        "Nova",
        4,
        false,
    )?;
    let mut acting = rig.clone();
    acting.animation.shot.end = 96;
    stage(
        &dest, &mut m, "acting", "start", &acting, "bones", "Nova", 0, true,
    )?;
    for (f, t) in [(0, 0.), (12, -0.3), (24, 1.), (48, 1.), (60, 0.3), (95, 0.)] {
        for (name, amount) in [
            ("Head", -0.18),
            ("Torso", 0.08),
            ("Front upper arm", -0.8),
            ("Front forearm", -0.7),
        ] {
            let b = rig_bone(&acting, name);
            key(
                &mut acting,
                Channel::BoneAngle(b),
                f,
                AnimValue::Angle(amount * t),
                Interpolation::Smooth,
            )?;
        }
    }
    let mut mid = acting.clone();
    for t in mid.animation.tracks.values_mut() {
        t.keys.retain(|k| k.frame <= 24);
    }
    stage(
        &dest,
        &mut m,
        "acting",
        "checkpoint",
        &mid,
        "timeline",
        "Nova",
        12,
        false,
    )?;
    stage(
        &dest, &mut m, "acting", "finished", &acting, "curves", "Nova", 48, false,
    )?;
    let mut convo = rig.clone();
    convo.animation.shot.end = 48;
    let mouth = mouth_on_rig(&mut convo)?;
    stage(
        &dest,
        &mut m,
        "conversation",
        "start",
        &convo,
        "switches",
        "Mouth",
        0,
        true,
    )?;
    let branch = id(&convo, "character");
    let mut h = History::default();
    h.execute(
        &mut convo,
        "Register",
        CharacterEdit::Register {
            branch,
            name: "Nova".into(),
        }
        .into(),
    )?;
    let r = *convo.characters.rigs.keys().next().unwrap();
    let root = convo.root.id;
    h.execute(
        &mut convo,
        "Duplicate actor",
        CharacterEdit::Duplicate {
            rig: r,
            parent: root,
            offset: [-300., 0.],
        }
        .into(),
    )?;
    let second = convo
        .characters
        .rigs
        .values()
        .find(|x| x.id != r)
        .unwrap()
        .clone();
    h.execute(
        &mut convo,
        "Name actor",
        CharacterEdit::Rename {
            rig: second.id,
            name: "Nori".into(),
        }
        .into(),
    )?;
    stage(
        &dest,
        &mut m,
        "conversation",
        "checkpoint",
        &convo,
        "characters",
        "backdrop",
        0,
        true,
    )?;
    let mouth2 = convo
        .controls
        .switches
        .keys()
        .copied()
        .find(|g| {
            *g != mouth
                && convo.root.find(second.root).unwrap().find(*g).is_some()
                && convo.root.find(*g).unwrap().name == "Mouth"
        })
        .unwrap();
    add_audio(&mut convo, mouth, 0)?;
    add_audio(&mut convo, mouth2, 24)?;
    stage(
        &dest,
        &mut m,
        "conversation",
        "finished",
        &convo,
        "audio",
        "backdrop",
        30,
        false,
    )?;
    let mut camera = walk.clone();
    camera.animation.shot.end = 48;
    stage(
        &dest,
        &mut m,
        "camera-scene",
        "start",
        &camera,
        "layers",
        "Nova",
        0,
        true,
    )?;
    camera.scene.camera.enabled = true;
    camera.scene.camera.position = [0., 0.];
    let bg = id(&camera, "backdrop");
    let ground = id(&camera, "ground");
    let actor = id(&camera, "character");
    camera.scene.planes.insert(
        bg,
        DepthPlane {
            depth: 300.,
            keep_size: true,
        },
    );
    camera.scene.planes.insert(
        ground,
        DepthPlane {
            depth: -100.,
            keep_size: true,
        },
    );
    camera.scene.planes.insert(
        actor,
        DepthPlane {
            depth: 0.,
            keep_size: true,
        },
    );
    stage(
        &dest,
        &mut m,
        "camera-scene",
        "checkpoint",
        &camera,
        "camera",
        "Nova",
        0,
        false,
    )?;
    for (f, p, z) in [
        (0, [-50., 0.], 1.),
        (24, [60., -12.], 1.12),
        (47, [100., -20.], 1.2),
    ] {
        key(
            &mut camera,
            Channel::CameraPosition,
            f,
            AnimValue::Vector(p),
            Interpolation::Smooth,
        )?;
        key(
            &mut camera,
            Channel::CameraZoom,
            f,
            AnimValue::Scalar(z),
            Interpolation::Smooth,
        )?;
    }
    camera.scene.spatial = Some(Scene3D::default());
    camera.scene.spatial.as_mut().unwrap().poses.insert(
        actor,
        Pose3D {
            tilt: [0., 0.08],
            pivot: [480., 360.],
            ..Default::default()
        },
    );
    stage(
        &dest,
        &mut m,
        "camera-scene",
        "finished",
        &camera,
        "camera",
        "Nova",
        24,
        false,
    )?;
    ensure!(m.len() == 63, "Need21 projects ×3 stages");
    std::fs::write(
        dest.join("project-manifest.json"),
        serde_json::to_vec_pretty(
            &json!({"version":env!("CARGO_PKG_VERSION"),"schema":20,"container":2,"projects":21,"stages":m,"assets":{"timing-guide.wav":{"purpose":"Synthetic beat guide for manual mouth cue timing. This is not speech or a phonetic recognition result.","sha256":asset_hash(&waveform(1))}}}),
        )?,
    )?;
    println!("Validated63 native stage files for21 academy projects.");
    Ok(())
}
