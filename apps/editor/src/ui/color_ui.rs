use super::*;

pub(super) fn settings(ui: &mut egui::Ui, value: &mut ColorOutput, id: &str) {
    design::property(ui, "Profile", |ui| {
        egui::ComboBox::from_id_salt((id, "profile"))
            .width(ui.available_width())
            .selected_text(value.profile.label())
            .show_ui(ui, |ui| {
                for p in [
                    OutputProfile::Srgb,
                    OutputProfile::DisplayP3,
                    OutputProfile::UntaggedSrgb,
                ] {
                    ui.selectable_value(&mut value.profile, p, p.label());
                }
            })
            .response
    });
    design::property(ui, "Format", |ui| {
        egui::ComboBox::from_id_salt((id, "format"))
            .width(ui.available_width())
            .selected_text(value.format.label())
            .show_ui(ui, |ui| {
                for f in [ImageFormat::Png8, ImageFormat::Png16, ImageFormat::Exr32] {
                    ui.selectable_value(&mut value.format, f, f.label());
                }
            })
            .response
    });
    ui.label(
        RichText::new(if value.format == ImageFormat::Exr32 {
            "Linear RGBA · preserves transparency"
        } else {
            "RGBA · preserves transparency"
        })
        .small()
        .color(MUTED),
    );
}
impl Lab {
    pub(super) fn color_panel(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Image delivery");
        ui.label(
            RichText::new("Set defaults, then export a frame or the shot.")
                .small()
                .color(MUTED),
        );
        let mut color = self.document.color_output;
        settings(ui, &mut color, "project-output");
        if color != self.document.color_output {
            self.history.commit();
            self.edit("Color and output defaults", Edit::SetColorOutput(color));
        }
        ui.separator();
        design::section(ui, "Current shot");
        ui.label(format!(
            "{} × {} px",
            self.document.width, self.document.height
        ));
        let shot = &self.document.animation.shot;
        ui.label(format!(
            "{} frames · {:.2} fps · {:.2} seconds",
            shot.count(),
            shot.fps(),
            shot.count() as f64 / shot.fps()
        ));
        ui.add_space(8.);
        if ui
            .add_enabled_ui(
                self.export_job.is_none() && self.media_ui.worker.is_none(),
                |ui| design::button(ui, design::Icon::Export, "Export image sequence", true),
            )
            .inner
            .clicked()
        {
            self.export_options = crate::sequence::ExportOptions::for_document(&self.document);
            self.show_export = true;
        }
        if design::button(ui, design::Icon::Image, "Export current frame", false).clicked()
            && let Err(e) = self.export()
        {
            self.message = format!("{e:#}");
        }
        if design::button(ui, design::Icon::Layers, "Open render queue", false).clicked() {
            self.navigate(
                super::workspace::Workspace::Deliver,
                super::workspace::Page::Queue,
                false,
            );
        }
        ui.separator();
        design::hint(
            ui,
            "The canvas uses 8-bit sRGB. Higher-depth exports do not add HDR detail. Profiles preserve appearance in a color-managed viewer.",
        );
        design::advanced(
            ui,
            "output-color-details",
            "Advanced · color details",
            format!("{} · {}", color.profile.label(), color.format.label()),
            |ui| {
                ui.label("PNG stores straight RGBA; Display P3 embeds an ICC profile. EXR stores linear premultiplied RGBA with chromaticities.");
                ui.label("Sequence and queue jobs can override project defaults. MP4 uses its own opaque sRGB delivery settings.");
            },
        );
    }
}
