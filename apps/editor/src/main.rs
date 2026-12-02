mod audio_import;
mod audio_playback;
mod color_io;
mod delivery;
mod drawing;
mod effect_render;
mod import;
mod layer_ops;
mod media_catalog;
mod media_jobs;
mod model;
mod obj_import;
mod onion;
mod picking;
mod psd;
mod recording;
mod region_tracker;
mod render;
mod rigging;
mod sequence;
mod spatial_render;
mod speech;
mod tablet;
mod text_engine;
mod texture_warp;
mod timeline;
mod tracking_fixture;
mod transform;
mod ui;
mod verify;
mod verify_animation;
mod verify_color;
mod verify_controls;
mod verify_drawing;
mod verify_media;
mod verify_motion;
mod verify_rig;
mod verify_scene;
mod verify_tracking;
mod verify_transforms;
mod video_io;

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let mut project = None;
    let mut smoke = None;
    let mut recovery_directory = None;
    let mut start_setup = false;
    let mut start_weights = false;
    let mut start_frame = None;
    let mut show_controls = false;
    let mut control_tab = 0usize;
    let mut show_graph = false;
    let mut drawing = false;
    let mut art_tab = 0;
    let mut onion = false;
    let mut audit_tabs = false;
    let mut audit_workspaces = false;
    let mut audit_transforms = false;
    let mut audit_rigging = false;
    let mut audit_timeline = false;
    let mut audit_drawing = false;
    let mut audit_forms = false;
    let mut audit_assets = false;
    let mut audit_delivery = false;
    let mut audit_layers = false;
    let mut audit_brush = false;
    let mut audit_raster = false;
    let mut audit_topology = false;
    let mut audit_text = false;
    let mut audit_fbf = false;
    let mut audit_raster_mesh = false;
    let mut audit_characters = false;
    let mut audit_effects = false;
    let mut audit_media_expansion = false;
    let mut audit_tracking_expansion = false;
    let mut audit_spatial = false;
    let mut audit_workflow = false;
    let mut audit_layout = false;
    let mut layout_view = None;
    let mut workflow_view = None;
    let mut academy_view = None;
    let mut academy_tool = None;
    let mut spatial_view = None;
    let mut tracking_expansion_view = None;
    let mut media_expansion_view = None;
    let mut effects_view = None;
    let mut character_view = None;
    let mut raster_mesh = false;
    let mut mesh_mode = None;
    let mut exposure_sheet = false;
    let mut trace_preview = false;
    let mut text_preview = false;
    let mut fill_preview = false;
    let mut raster_draft = false;
    let mut brush_draft = false;
    let mut delivery_view = None;
    let mut delivery_job = None;
    let mut preview_media = None;
    let mut asset_collection = None;
    let mut advanced_properties = false;
    let mut draw_tool = None;
    let mut point_index = None;
    let mut timeline_channel = None;
    let mut timeline_view = None;
    let mut rig_step = None;
    let mut test_angle = None;
    let mut canvas_tool = None;
    let mut select_layer = None;
    let mut media = false;
    let mut media_tab = 0;
    let mut motion = false;
    let mut motion_tab = 0;
    let mut scene = false;
    let mut world_view = false;
    let mut workspace = None;
    let mut style_guide = false;
    let mut window_size = [1320_f32, 940_f32];
    let mut color = false;
    let mut image_format = None;
    let mut output_profile = None;
    let mut tracking = false;
    let mut tracking_tab = 0;
    let mut open_tabs = Vec::new();
    let mut video = false;
    let mut batch_file = None;
    let mut export_project = None;
    let mut export_directory = None;
    let mut export_range = None;
    let mut export_size = None;
    let mut export_opaque = false;
    let mut export_gpu = false;
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--documentation-manifest" => {
                let path = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("Supply the manifest destination"))?;
                std::fs::write(
                    path,
                    serde_json::to_vec_pretty(&ui::documentation_manifest())?,
                )?;
                return Ok(());
            }
            "--academy-view" => {
                academy_view = Some(
                    args.next()
                        .ok_or_else(|| anyhow::anyhow!("Supply an academy capture view"))?,
                )
            }
            "--academy-tool" => {
                academy_tool = Some(
                    args.next()
                        .ok_or_else(|| anyhow::anyhow!("Supply a registered ToolId"))?,
                )
            }
            "--audit-tabs" => audit_tabs = true,
            "--audit-workspaces" => audit_workspaces = true,
            "--audit-transforms" => audit_transforms = true,
            "--audit-rigging" => audit_rigging = true,
            "--audit-timeline" => audit_timeline = true,
            "--audit-drawing" => audit_drawing = true,
            "--audit-forms" => audit_forms = true,
            "--audit-assets" => audit_assets = true,
            "--audit-delivery" => audit_delivery = true,
            "--audit-layers" => audit_layers = true,
            "--audit-brush" => audit_brush = true,
            "--audit-raster" => audit_raster = true,
            "--audit-topology" => audit_topology = true,
            "--audit-text" => audit_text = true,
            "--audit-fbf" => audit_fbf = true,
            "--audit-raster-mesh" => audit_raster_mesh = true,
            "--audit-characters" => audit_characters = true,
            "--audit-effects" => audit_effects = true,
            "--audit-media-expansion" => audit_media_expansion = true,
            "--audit-tracking-expansion" => audit_tracking_expansion = true,
            "--audit-spatial" => audit_spatial = true,
            "--audit-workflow" => audit_workflow = true,
            "--audit-layout" => audit_layout = true,
            "--layout-view" => {
                layout_view = Some(
                    args.next()
                        .ok_or_else(|| anyhow::anyhow!("Supply a layout capture view"))?,
                )
            }
            "--workflow-view" => {
                workflow_view = Some(args.next().ok_or_else(|| {
                    anyhow::anyhow!(
                        "Choose standard, drawing, points, rigging, animation, panels or compact"
                    )
                })?)
            }
            "--spatial-view" => {
                spatial_view = Some(args.next().ok_or_else(|| {
                    anyhow::anyhow!("Choose cube, artwork, geometry, review, focus or world")
                })?)
            }
            "--tracking-expansion-view" => {
                tracking_expansion_view = Some(args.next().ok_or_else(|| {
                    anyhow::anyhow!("Choose analyze, similarity, planar, occlusion or preview")
                })?);
            }
            "--media-expansion-view" => {
                media_expansion_view = Some(args.next().ok_or_else(|| {
                    anyhow::anyhow!("Choose audio, record, take, speech, review or psd")
                })?);
            }
            "--effects-view" => {
                effects_view = Some(args.next().ok_or_else(|| {
                    anyhow::anyhow!("Choose stack, paint, mask, draft or bypass")
                })?);
            }
            "--character-view" => {
                character_view =
                    Some(args.next().ok_or_else(|| {
                        anyhow::anyhow!("Choose library, actions, draft or retarget")
                    })?)
            }
            "--raster-mesh" => raster_mesh = true,
            "--mesh-mode" => {
                mesh_mode = Some(args.next().ok_or_else(|| {
                    anyhow::anyhow!("--mesh-mode requires vertices, pins, add, flip or remove")
                })?);
                raster_mesh = true;
            }
            "--exposure-sheet" => exposure_sheet = true,
            "--trace-preview" => trace_preview = true,
            "--text-preview" => text_preview = true,
            "--fill-preview" => fill_preview = true,
            "--raster-draft" => raster_draft = true,
            "--brush-draft" => brush_draft = true,
            "--delivery-view" => {
                delivery_view = Some(
                    args.next()
                        .ok_or_else(|| anyhow::anyhow!("--delivery-view needs queue or history"))?,
                )
            }
            "--delivery-job" => {
                delivery_job = Some(args.next().ok_or_else(|| {
                    anyhow::anyhow!("--delivery-job needs a project name or snapshot ID")
                })?)
            }
            "--preview-media" => {
                preview_media = Some(std::path::PathBuf::from(args.next().ok_or_else(|| {
                    anyhow::anyhow!("--preview-media needs a local PNG, PSD, WAV, or .riglab file")
                })?));
            }
            "--asset-collection" => {
                asset_collection = Some(args.next().ok_or_else(|| {
                    anyhow::anyhow!("--asset-collection needs project, starters, or library")
                })?);
            }
            "--advanced-properties" => advanced_properties = true,
            "--draw-tool" => {
                draw_tool = Some(args.next().ok_or_else(|| {
                    anyhow::anyhow!("--draw-tool needs pencil, pen, rectangle, or ellipse")
                })?);
            }
            "--point-index" => {
                point_index = Some(
                    args.next()
                        .ok_or_else(|| {
                            anyhow::anyhow!("--point-index needs a zero-based point index")
                        })?
                        .parse::<usize>()?,
                );
            }
            "--timeline-channel" => {
                timeline_channel =
                    Some(args.next().ok_or_else(|| {
                        anyhow::anyhow!("--timeline-channel needs an exact label")
                    })?)
            }
            "--timeline-view" => {
                let value = args.next().ok_or_else(|| {
                    anyhow::anyhow!("--timeline-view needs keys, value, or easing")
                })?;
                anyhow::ensure!(
                    ["keys", "value", "easing"].contains(&value.as_str()),
                    "--timeline-view needs keys, value, or easing"
                );
                timeline_view = Some(value);
            }
            "--rig-step" => {
                let step = args.next().ok_or_else(|| {
                    anyhow::anyhow!("--rig-step needs skeleton, binding, or test")
                })?;
                anyhow::ensure!(
                    ["skeleton", "binding", "test"].contains(&step.as_str()),
                    "--rig-step needs skeleton, binding, or test"
                );
                rig_step = Some(step);
            }
            "--test-angle" => {
                let angle = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--test-angle needs degrees"))?
                    .parse::<f64>()?;
                anyhow::ensure!(
                    angle.is_finite() && (-180. ..=180.).contains(&angle),
                    "Test angle must be −180…180 degrees"
                );
                test_angle = Some(angle);
            }
            "--tool" => {
                canvas_tool = Some(args.next().ok_or_else(|| {
                    anyhow::anyhow!("--tool needs select, move, rotate, scale, or points")
                })?)
            }
            "--select-layer" => {
                select_layer = Some(args.next().ok_or_else(|| {
                    anyhow::anyhow!("--select-layer needs an exact name or SVG ID")
                })?)
            }
            "--workspace" => {
                workspace = Some(match args.next().as_deref() {
                    Some("draw") => ui::Workspace::Draw,
                    Some("rig") => ui::Workspace::Rig,
                    Some("animate") => ui::Workspace::Animate,
                    Some("scene") => ui::Workspace::Scene,
                    Some("deliver") => ui::Workspace::Deliver,
                    _ => anyhow::bail!("--workspace needs draw, rig, animate, scene, or deliver"),
                })
            }
            "--style-guide" => style_guide = true,
            "--window-size" => {
                let w = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--window-size needs width and height"))?
                    .parse::<u16>()?;
                let h = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--window-size needs width and height"))?
                    .parse::<u16>()?;
                anyhow::ensure!(
                    (1040..=3840).contains(&w) && (700..=2160).contains(&h),
                    "Window size supports 1040–3840 × 700–2160"
                );
                window_size = [w as f32, h as f32];
            }
            "--color" => color = true,
            "--format" => {
                image_format = Some(match args.next().as_deref() {
                    Some("png8") => scene_core::ImageFormat::Png8,
                    Some("png16") => scene_core::ImageFormat::Png16,
                    Some("exr32") => scene_core::ImageFormat::Exr32,
                    _ => anyhow::bail!("--format needs png8, png16, or exr32"),
                })
            }
            "--profile" => {
                output_profile = Some(match args.next().as_deref() {
                    Some("legacy") => scene_core::OutputProfile::UntaggedSrgb,
                    Some("srgb") => scene_core::OutputProfile::Srgb,
                    Some("display-p3") => scene_core::OutputProfile::DisplayP3,
                    _ => anyhow::bail!("--profile needs legacy, srgb, or display-p3"),
                })
            }
            "--tracking" => tracking = true,
            "--tracking-tab" => {
                tracking_tab = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--tracking-tab needs 0 or 1"))?
                    .parse::<usize>()?;
                anyhow::ensure!(tracking_tab <= 1, "Tracking tab must be 0 or 1");
                tracking = true;
            }
            "--scene" => scene = true,
            "--world-view" => world_view = true,
            "--motion" => motion = true,
            "--motion-tab" => {
                motion_tab = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--motion-tab needs 0–3"))?
                    .parse::<usize>()?;
                anyhow::ensure!(motion_tab <= 3, "Motion tab must be 0–3");
                motion = true;
            }
            "--media" => media = true,
            "--media-tab" => {
                media_tab = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--media-tab needs 0–3"))?
                    .parse::<usize>()?;
                anyhow::ensure!(media_tab <= 4, "Media tab must be 0–4");
                media = true;
            }
            "--open-tab" => open_tabs
                .push(std::path::PathBuf::from(args.next().ok_or_else(|| {
                    anyhow::anyhow!("--open-tab needs a project")
                })?)),
            "--batch" => {
                batch_file =
                    Some(std::path::PathBuf::from(args.next().ok_or_else(|| {
                        anyhow::anyhow!("--batch needs a manifest")
                    })?))
            }
            "--video" => {
                video = true;
                export_project = Some(std::path::PathBuf::from(
                    args.next()
                        .ok_or_else(|| anyhow::anyhow!("--video needs a project"))?,
                ));
            }
            "--drawing" => drawing = true,
            "--onion" => onion = true,
            "--art-tab" => {
                art_tab = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--art-tab needs 0–4"))?
                    .parse::<usize>()?;
                anyhow::ensure!(art_tab <= 4, "Art tab must be 0–4");
                drawing = true;
            }
            "--controls" => show_controls = true,
            "--control-tab" => {
                control_tab = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--control-tab needs 0–4"))?
                    .parse::<usize>()?;
                anyhow::ensure!(control_tab <= 4, "Control tab must be 0–4");
                show_controls = true;
            }
            "--graph" => show_graph = true,
            "--frame" => {
                start_frame = Some(
                    args.next()
                        .ok_or_else(|| anyhow::anyhow!("--frame needs a number"))?
                        .parse::<u32>()?,
                )
            }
            "--export" => {
                export_project =
                    Some(std::path::PathBuf::from(args.next().ok_or_else(|| {
                        anyhow::anyhow!("--export needs a project path")
                    })?))
            }
            "--out" => {
                export_directory =
                    Some(std::path::PathBuf::from(args.next().ok_or_else(|| {
                        anyhow::anyhow!("--out needs a new folder path")
                    })?))
            }
            "--range" => {
                let a = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--range needs In Out"))?
                    .parse::<u32>()?;
                let b = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--range needs In Out"))?
                    .parse::<u32>()?;
                export_range = Some((a, b));
            }
            "--size" => {
                let w = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--size needs Width Height"))?
                    .parse::<u16>()?;
                let h = args
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("--size needs Width Height"))?
                    .parse::<u16>()?;
                export_size = Some((w, h));
            }
            "--opaque" => export_opaque = true,
            "--gpu" => export_gpu = true,
            "--setup" => start_setup = true,
            "--weights" => start_weights = true,
            "--recovery-dir" => {
                recovery_directory =
                    Some(std::path::PathBuf::from(args.next().ok_or_else(|| {
                        anyhow::anyhow!("--recovery-dir needs a path")
                    })?))
            }
            "--verify-transforms" => {
                let dir = std::path::PathBuf::from(
                    args.next()
                        .unwrap_or_else(|| "output/ux2-transforms".into()),
                );
                let (device, queue, _) = pollster::block_on(render::headless_device())?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&verify_transforms::workflow(
                        &dir, &device, &queue
                    )?)?
                );
                return Ok(());
            }
            "--verify-color" => {
                let dir = std::path::PathBuf::from(args.next().unwrap_or_else(|| "output".into()));
                let (device, queue, _) = pollster::block_on(render::headless_device())?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&verify_color::workflow(&dir, &device, &queue)?)?
                );
                return Ok(());
            }
            "--verify-tracking" => {
                let dir = std::path::PathBuf::from(args.next().unwrap_or_else(|| "output".into()));
                let (device, queue, _) = pollster::block_on(render::headless_device())?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&verify_tracking::workflow(
                        &dir, &device, &queue
                    )?)?
                );
                return Ok(());
            }
            "--verify-scene" => {
                let dir = std::path::PathBuf::from(args.next().unwrap_or_else(|| "output".into()));
                let (device, queue, _) = pollster::block_on(render::headless_device())?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&verify_scene::workflow(&dir, &device, &queue)?)?
                );
                return Ok(());
            }
            "--verify-motion" => {
                let directory =
                    std::path::PathBuf::from(args.next().unwrap_or_else(|| "output".into()));
                let (device, queue, _) = pollster::block_on(render::headless_device())?;
                let report = verify_motion::workflow(&directory, &device, &queue)?;
                println!("{}", serde_json::to_string_pretty(&report)?);
                return Ok(());
            }
            "--verify" => {
                return verify::run(std::path::Path::new(
                    &args.next().unwrap_or_else(|| "output".into()),
                ));
            }
            "--smoke-test" => {
                smoke = Some(std::path::PathBuf::from(
                    args.next().unwrap_or_else(|| "output/editor.png".into()),
                ))
            }
            "--project" => {
                project = Some(std::path::PathBuf::from(
                    args.next()
                        .ok_or_else(|| anyhow::anyhow!("--project needs a path"))?,
                ))
            }
            "--help" | "-h" => {
                println!(
                    "Rig Lab Editor\n  --verify DIR       Run renderer, rigging, animation and export checks\n  --smoke-test PNG   Capture the native viewport and exit\n  --project PATH     Open SVG, .riglab, or migrate M0 JSON\n  --setup            Start in Setup mode\n  --weights          Show point-weight inspection\n  --frame N          Start at a shot frame\n  --controls         Open character controls\n  --control-tab N    Open control tab 0–4\n  --graph            Open graph curves\n  --drawing          Open drawing tools\n  --art-tab N        Drawing tab 0–4\n  --onion            Show onion skins for a drawing layer\n  --audit-workspaces Audit dock routing with --smoke-test\n  --workspace NAME   Draw, rig, animate, scene, or deliver\n  --tool NAME        Select, move, rotate, scale, or points\n  --select-layer ID  Select an exact layer name or SVG ID\n  --audit-transforms Audit synthetic canvas events with --smoke-test\n  --audit-rigging    Audit binding, temporary test poses and keyed reset\n  --audit-timeline   Audit selection, retiming and curve gestures\n  --audit-drawing    Audit drawing drafts, point gestures and held cells\n  --audit-forms      Audit inspector forms, units and disclosure\n  --audit-assets     Audit media review, previews and navigation\n  --audit-delivery   Audit job history, summaries and output review\n  --audit-layers     Audit layer clicks, multi-selection and drag/drop\n  --audit-brush      Audit pressure ink, history and exports\n  --audit-raster     Audit paint, erasing, tiled storage and exports\n  --audit-media-expansion  Audit audio codecs, phonetic review, takes and PSD\n  --media-expansion-view V Audio, record, take, speech, review or psd\n  --audit-effects    Audit layer filters, masks, keys and exports\n  --effects-view V   Stack, paint, mask, draft or bypass practice view\n  --audit-media-expansion  Audit audio codecs, phonetic review, takes and PSD\n  --media-expansion-view V Audio, record, take, speech, review or psd\n  --audit-effects     Audit stacks, keys, quality, masks and outputs\n  --effects-view V    Stack, paint, mask, draft or bypass\n  --audit-characters   Audit character rigs, actions and retargeting\n  --character-view V   Library, actions, draft or retarget\n  --audit-raster-mesh  Audit mesh topology, posing, pixels and outputs\n  --raster-mesh      Open selected raster/image mesh controls\n  --mesh-mode MODE   Vertices, pins, add, flip or remove\n  --audit-fbf        Audit exposure-sheet and ghost controls with --smoke-test\n  --exposure-sheet   Open the frame-by-frame exposure sheet\n  --trace-preview    Prepare view-only ghost controls with --smoke-test\n  --audit-text       Audit editable text, IME and cached outlines\n  --text-preview     Prepare a read-only text preview\n  --audit-topology   Audit fills, edge and point editing with --smoke-test\n  --fill-preview     Prepare a read-only region or bucket preview\n  --raster-draft     Prepare a read-only paint preview with --smoke-test\n  --brush-draft      Prepare a read-only ink preview with --smoke-test\n  --delivery-view V  Queue or history\n  --delivery-job ID  Select a project name or snapshot ID\n  --preview-media PATH  Review local artwork/audio without importing\n  --asset-collection NAME  Project, starters, or library\n  --advanced-properties  Start advanced property sections expanded\n  --draw-tool NAME   Text, brush, raster, eraser, fill, bucket, pencil, pen, rectangle, or ellipse\n  --point-index N    Inspect a zero-based point with --tool points\n  --timeline-channel LABEL Select an exact channel label\n  --timeline-view VIEW     Open keys, value, or easing\n  --rig-step STEP    Open skeleton, binding, or test in Rig\n  --test-angle DEG   Set temporary test angle with --rig-step test\n  --verify-transforms DIR  Check transform animation, storage and exports\n  --style-guide      Open the live UI component library\n  --window-size W H  Set initial window size\n  --color            Open color and output settings\n  --format F         Export png8, png16, or exr32\n  --profile P        Export legacy, srgb, or display-p3\n  --tracking         Open video references and tracking\n  --tracking-tab N   Reference/analyze (0) or review/bake (1)\n  --scene            Open scene/camera controls\n  --world-view       Edit unprojected world in Animate\n  --motion           Open procedural motion\n  --motion-tab N     Deform/rigs/motion/particles (0–3)\n  --verify-color DIR Verify M8C using the M8B fixture\n  --verify-tracking DIR Verify M8B using the M8A fixture\n  --verify-scene DIR Verify M8A using the M7 fixture\n  --verify-motion DIR Verify M7 using the M6 fixture\n  --media            Open production media\n  --media-tab N      Audio/cues/artwork/queue (0–3)\n  --open-tab PATH    Open another project tab\n  --video PROJECT --out NEW_FOLDER [--range IN OUT] [--size W H] [--gpu]\n  --batch JSON --out NEW_FOLDER\n  --export PROJECT --out NEW_FOLDER [--range IN OUT] [--size W H] [--opaque] [--gpu]\n  --recovery-dir DIR Override the recovery folder"
                );
                return Ok(());
            }
            _ => anyhow::bail!("Unknown argument: {argument}. Use --help."),
        }
    }
    if let Some(file) = batch_file {
        anyhow::ensure!(
            export_range.is_none() && export_size.is_none() && !export_gpu && !export_opaque,
            "Put batch job settings in its JSON manifest"
        );
        anyhow::ensure!(
            export_project.is_none(),
            "Choose --batch or a single export"
        );
        let jobs = media_jobs::load_batch(&file)?;
        let out = export_directory.ok_or_else(|| anyhow::anyhow!("Use --out NEW_FOLDER"))?;
        let report = media_jobs::batch(
            &jobs,
            &out,
            &std::sync::atomic::AtomicBool::new(false),
            |_| {},
        )?;
        println!("{}", serde_json::to_string_pretty(&report)?);
        anyhow::ensure!(
            report["jobs"]
                .as_array()
                .unwrap()
                .iter()
                .all(|j| j["success"] == true),
            "Some batch jobs failed; see batch.json"
        );
        return Ok(());
    }
    if let Some(project) = export_project {
        let doc = project_io::load(&project)?.document;
        let mut options = sequence::ExportOptions::for_document(&doc);
        if let Some((a, b)) = export_range {
            options.start = a;
            options.end = b;
        }
        if let Some((w, h)) = export_size {
            options.width = w;
            options.height = h;
        }
        if let Some(v) = image_format {
            options.color.format = v;
        }
        if let Some(v) = output_profile {
            options.color.profile = v;
        }
        options.opaque = export_opaque;
        options.gpu = export_gpu;
        let directory = export_directory
            .ok_or_else(|| anyhow::anyhow!("Use --out with a new output folder"))?;
        if video {
            anyhow::ensure!(
                image_format.is_none() && output_profile.is_none(),
                "MP4 has a fixed sRGB/BT.709 output; --format and --profile apply to image sequences"
            );
            media_jobs::video(
                &doc,
                &directory,
                &options,
                &std::sync::atomic::AtomicBool::new(false),
                |_| {},
            )?;
            println!("Video exported to {}", directory.display());
            return Ok(());
        }
        let summary = sequence::export(
            &doc,
            &directory,
            &options,
            &std::sync::atomic::AtomicBool::new(false),
            |_, _| {},
        )?;
        println!("{}", serde_json::to_string_pretty(&summary)?);
        return Ok(());
    }
    anyhow::ensure!(
        export_directory.is_none()
            && export_range.is_none()
            && export_size.is_none()
            && !export_gpu
            && !export_opaque,
        "Export options require --export PROJECT"
    );
    anyhow::ensure!(
        !(audit_tabs
            || audit_workspaces
            || audit_transforms
            || audit_rigging
            || audit_timeline
            || audit_drawing
            || audit_forms
            || audit_assets
            || audit_delivery
            || audit_layers
            || audit_brush
            || audit_raster
            || audit_topology
            || audit_text
            || audit_fbf
            || audit_raster_mesh
            || audit_characters
            || audit_effects
            || audit_media_expansion
            || audit_tracking_expansion
            || audit_spatial
            || audit_workflow
            || audit_layout)
            || smoke.is_some(),
        "Native audits require --smoke-test PNG"
    );
    anyhow::ensure!(
        !(brush_draft || raster_draft || fill_preview || text_preview || trace_preview)
            || smoke.is_some(),
        "Draft/fill previews require --smoke-test"
    );
    anyhow::ensure!(
        test_angle.is_none() || rig_step.as_deref() == Some("test"),
        "--test-angle requires --rig-step test"
    );
    let audit_file = smoke.as_ref().map(|p| p.with_extension("tabs.json"));
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size(window_size)
            .with_min_inner_size([1040., 700.]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native(
        "Rig Lab Editor · Workspace",
        options,
        Box::new(move |cc| {
            let mut lab = ui::Lab::new(
                cc,
                ui::LaunchOptions {
                    workspace,
                    style_guide,
                    path: project,
                    smoke_path: smoke,
                    recovery_directory,
                    start_setup: start_setup
                        || workspace
                            .is_some_and(|w| matches!(w, ui::Workspace::Draw | ui::Workspace::Rig)),
                    start_weights,
                    start_frame,
                    controls: show_controls,
                    control_tab,
                    graph: show_graph,
                    drawing,
                    art_tab,
                    onion,
                    media,
                    media_tab,
                    motion,
                    motion_tab,
                    scene,
                    world_view,
                    color,
                    tracking,
                    tracking_tab,
                },
            )?;
            if audit_workspaces {
                let report = lab.audit_workspaces()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("ux.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_tabs {
                let report = lab.audit_tabs(&cc.egui_ctx)?;
                std::fs::write(
                    audit_file.as_ref().unwrap(),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            for path in open_tabs {
                lab.open_tab_path(path)?;
            }
            lab.activate_tab(0)?;
            if audit_transforms {
                let report = lab.audit_transforms()?;
                std::fs::write(
                    audit_file
                        .as_ref()
                        .unwrap()
                        .with_extension("transforms.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_timeline {
                let report = lab.audit_timeline()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("timeline.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_drawing {
                let report = lab.audit_drawing()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("drawing.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_forms {
                let report = lab.audit_forms()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("forms.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_assets {
                let report = lab.audit_assets()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("assets.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_brush {
                let report = lab.audit_brush()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("brush.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_topology {
                let report = lab.audit_topology()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("topology.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_characters {
                let report = lab.audit_characters()?;
                std::fs::write(
                    audit_file
                        .as_ref()
                        .unwrap()
                        .with_extension("characters.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_layout {
                let report = lab.audit_layout()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("layout.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_workflow {
                let report = lab.audit_workflow()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("workflow.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_spatial {
                let report = lab.audit_spatial()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("spatial.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_tracking_expansion {
                let report = lab.audit_tracking_expansion()?;
                std::fs::write(
                    audit_file
                        .as_ref()
                        .unwrap()
                        .with_extension("tracking-expansion.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_media_expansion {
                let report = lab.audit_media_expansion()?;
                std::fs::write(
                    audit_file
                        .as_ref()
                        .unwrap()
                        .with_extension("media-expansion.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_effects {
                let report = lab.audit_effects()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("effects.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_raster_mesh {
                let report = lab.audit_raster_mesh()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("mesh.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_fbf {
                let report = lab.audit_fbf()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("fbf.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_text {
                let report = lab.audit_text()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("text.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_raster {
                let report = lab.audit_raster()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("raster.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_layers {
                let report = lab.audit_layers()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("layers.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if audit_delivery {
                let report = lab.audit_delivery(&cc.egui_ctx)?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("delivery.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            lab.configure_delivery(delivery_view.as_deref(), delivery_job.as_deref())?;
            if advanced_properties {
                cc.egui_ctx.data_mut(|data| {
                    data.insert_temp(eframe::egui::Id::unique("advanced-property-default"), true)
                });
            }
            lab.configure_media_preview(preview_media.as_deref(), asset_collection.as_deref())?;
            lab.configure_canvas(canvas_tool.as_deref(), select_layer.as_deref())?;
            lab.configure_drawing(draw_tool.as_deref(), point_index)?;
            if brush_draft {
                lab.configure_brush_preview()?;
            }
            if fill_preview {
                lab.configure_fill_preview()?;
            }
            if text_preview {
                lab.configure_text_preview()?;
            }
            if raster_draft {
                lab.configure_raster_preview()?;
            }
            lab.configure_timeline(timeline_channel.as_deref(), timeline_view.as_deref())?;
            if raster_mesh {
                lab.configure_raster_mesh(mesh_mode.as_deref())?;
            }
            if exposure_sheet || trace_preview {
                lab.configure_fbf(trace_preview)?;
            }
            if let Some(step) = rig_step.as_deref() {
                lab.configure_rig_step(step, test_angle)?;
            }
            if audit_rigging {
                let report = lab.audit_rigging()?;
                std::fs::write(
                    audit_file.as_ref().unwrap().with_extension("rigging.json"),
                    serde_json::to_vec_pretty(&report)?,
                )?;
            }
            if let Some(view) = character_view.as_deref() {
                lab.configure_character(view)?;
            }
            if let Some(view) = effects_view.as_deref() {
                lab.configure_effects(view)?;
            }
            if let Some(view) = media_expansion_view.as_deref() {
                lab.configure_media_expansion(view)?;
            }
            if let Some(view) = tracking_expansion_view.as_deref() {
                lab.configure_tracking_expansion(view)?;
            }
            if let Some(view) = spatial_view.as_deref() {
                lab.configure_spatial(view)?;
            }
            if let Some(view) = workflow_view.as_deref() {
                lab.configure_workflow(view)?;
            }
            if let Some(view) = academy_view.as_deref() {
                lab.configure_academy(view, academy_tool.as_deref())?;
            }
            if let Some(view) = layout_view.as_deref() {
                lab.configure_layout(view)?;
            }
            lab.reset_launch_capture_clock();
            Ok(Box::new(lab))
        }),
    )
    .map_err(|error| anyhow::anyhow!("Native editor failed: {error}"))?;
    Ok(())
}
