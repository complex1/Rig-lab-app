mod import;
mod model;
mod render;
mod ui;
mod verify;

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let mut project = None;
    let mut smoke = None;
    while let Some(argument) = args.next() {
        match argument.as_str() {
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
                    "Rig Lab\n  --verify DIR       Compare CPU/GPU renderers and run benchmarks\n  --smoke-test PNG   Capture the native GPU viewport and exit\n  --project PATH     Open an SVG or prototype JSON project"
                );
                return Ok(());
            }
            _ => anyhow::bail!("Unknown argument: {argument}. Use --help."),
        }
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1320., 880.])
            .with_min_inner_size([1040., 700.]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native(
        "Rig Lab · SVG Animation",
        options,
        Box::new(move |cc| Ok(Box::new(ui::Lab::new(cc, project, smoke)?))),
    )
    .map_err(|error| anyhow::anyhow!("Native editor failed: {error}"))?;
    Ok(())
}
