use super::*;
use crate::media_catalog::{self, AudioView, Peaks};

impl Lab {
    fn audio_peaks(&mut self, key: &str) -> Result<Peaks> {
        if !self.media_ui.browser.peaks.contains_key(key) {
            let asset = self
                .document
                .media
                .audio
                .get(key)
                .context("Embedded audio is missing")?;
            let peaks = Peaks::new(&asset.bytes)?;
            self.media_ui.browser.peaks.insert(key.into(), peaks);
        }
        Ok(self.media_ui.browser.peaks[key].clone())
    }
    pub(super) fn audio_waveform_input(
        &mut self,
        response: &egui::Response,
        rect: Rect,
        view: AudioView,
    ) {
        let shot = self.document.animation.shot.clone();
        if view.overlaps(&shot)
            && (response.clicked() || response.dragged())
            && let Some(p) = response.interact_pointer_pos()
        {
            self.seek(view.seek(((p.x - rect.left()) / rect.width().max(1.)) as f64, &shot));
        }
    }
    pub(super) fn navigate_audio_cue(&mut self, forward: bool) -> bool {
        let Some(clip) = self.media_ui.selected_clip else {
            return false;
        };
        let shot = &self.document.animation.shot;
        let mut frames = self
            .document
            .media
            .cues
            .values()
            .filter(|c| c.clip == clip && c.start >= shot.start && c.start < shot.end)
            .map(|c| c.start)
            .collect::<Vec<_>>();
        frames.sort_unstable();
        frames.dedup();
        let target = if forward {
            frames.into_iter().find(|f| *f as f64 > self.frame)
        } else {
            frames.into_iter().rev().find(|f| (*f as f64) < self.frame)
        };
        if let Some(frame) = target {
            self.seek(frame);
            true
        } else {
            false
        }
    }
    pub(super) fn audio_browser_panel(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Audio clips");
        if design::button(ui, design::Icon::Open, "Preview audio file", true).clicked() {
            self.choose_media_file(true);
        }
        self.import_review(ui);
        if let Some(clip) = self.media_ui.selected_clip {
            self.original_media_panel(ui, clip);
        }
        ui.checkbox(&mut self.media_ui.sound, "Sound on playback");
        let previous = self.media_ui.browser.audio_search.clone();
        ui.add(
            egui::TextEdit::singleline(&mut self.media_ui.browser.audio_search)
                .hint_text("Find audio…")
                .desired_width(ui.available_width()),
        );
        if previous != self.media_ui.browser.audio_search {
            self.media_ui.browser.audio_page = 0;
        }
        let search = self.media_ui.browser.audio_search.to_lowercase();
        let clips = self
            .document
            .media
            .clips
            .values()
            .filter(|c| c.name.to_lowercase().contains(&search))
            .cloned()
            .collect::<Vec<_>>();
        let pages = clips.len().div_ceil(4).max(1);
        self.media_ui.browser.audio_page = self.media_ui.browser.audio_page.min(pages - 1);
        for clip in clips
            .iter()
            .skip(self.media_ui.browser.audio_page * 4)
            .take(4)
        {
            let peaks = match self.audio_peaks(&clip.asset) {
                Ok(p) => p,
                Err(error) => {
                    design::hint(ui, &error.to_string());
                    continue;
                }
            };
            let selected = self.media_ui.selected_clip == Some(clip.id);
            let card = egui::Frame::new()
                .fill(if selected {
                    Color32::from_rgb(39, 73, 71)
                } else {
                    design::PANEL
                })
                .stroke(Stroke::new(1., design::BORDER))
                .corner_radius(4)
                .inner_margin(8)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(68., 38.), Sense::hover());
                        let values = (0..48)
                            .map(|i| {
                                peaks.range_peak(
                                    clip.source_in as f64
                                        + i as f64 / 48.
                                            * (clip.source_out - clip.source_in) as f64,
                                    clip.source_in as f64
                                        + (i + 1) as f64 / 48.
                                            * (clip.source_out - clip.source_in) as f64,
                                )
                            })
                            .collect::<Vec<_>>();
                        media_browser_ui::waveform(
                            ui.painter(),
                            rect,
                            &values,
                            if clip.muted { MUTED } else { design::TEAL },
                        );
                        ui.vertical(|ui| {
                            ui.add(egui::Label::new(RichText::new(&clip.name).strong()).truncate())
                                .on_hover_text(&clip.name);
                            design::summary(
                                ui,
                                format!(
                                    "{:.2} s · {} · embedded",
                                    (clip.source_out - clip.source_in) as f64
                                        / peaks.info.rate as f64,
                                    if clip.muted {
                                        "Muted"
                                    } else if clip.gain == 0. {
                                        "Gain 0"
                                    } else {
                                        "Ready"
                                    }
                                ),
                            );
                        });
                    });
                })
                .response;
            let response = ui.interact(
                card.rect,
                ui.make_persistent_id(("audio-card", clip.id)),
                Sense::click(),
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Button,
                    true,
                    format!("Select audio {}", clip.name),
                )
            });
            if response.clicked() {
                self.history.commit();
                self.media_ui.selected_clip = Some(clip.id);
            }
        }
        if pages > 1 {
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        self.media_ui.browser.audio_page > 0,
                        egui::Button::new("Previous clips"),
                    )
                    .clicked()
                {
                    self.media_ui.browser.audio_page -= 1;
                }
                ui.label(format!(
                    "{} / {pages}",
                    self.media_ui.browser.audio_page + 1
                ));
                if ui
                    .add_enabled(
                        self.media_ui.browser.audio_page + 1 < pages,
                        egui::Button::new("Next clips"),
                    )
                    .clicked()
                {
                    self.media_ui.browser.audio_page += 1;
                }
            });
        }
        if !search.is_empty()
            && self
                .media_ui
                .selected_clip
                .is_some_and(|id| !clips.iter().any(|c| c.id == id))
        {
            design::hint(
                ui,
                "The selected clip is outside this search. Select a matching clip or clear the search.",
            );
            return;
        }
        let Some(mut clip) = self
            .media_ui
            .selected_clip
            .and_then(|id| self.document.media.clips.get(&id))
            .cloned()
        else {
            design::hint(
                ui,
                "Choose a clip or preview an audio file to see its source and timing.",
            );
            return;
        };
        let peaks = match self.audio_peaks(&clip.asset) {
            Ok(p) => p,
            Err(error) => {
                design::hint(ui, &error.to_string());
                return;
            }
        };
        let info = peaks.info;
        let shot = self.document.animation.shot.clone();
        let clip_view = AudioView::clip(&clip, &peaks, &shot);
        design::section(ui, "Waveform");
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.media_ui.browser.clip_view, false, "Fit shot");
            ui.selectable_value(&mut self.media_ui.browser.clip_view, true, "Fit clip");
            if ui
                .add_enabled(clip_view.overlaps(&shot), egui::Button::new("Go to clip"))
                .clicked()
            {
                self.seek(clip.start.clamp(shot.start, shot.end - 1));
            }
        });
        let view = if self.media_ui.browser.clip_view {
            clip_view
        } else {
            AudioView::shot(&shot)
        };
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), 82.),
            Sense::click_and_drag(),
        );
        let values = (0..160)
            .map(|i| {
                peaks.at_timeline(
                    &clip,
                    &shot,
                    view.start + (view.end - view.start) * i as f64 / 160.,
                    view.start + (view.end - view.start) * (i + 1) as f64 / 160.,
                )
            })
            .collect::<Vec<_>>();
        media_browser_ui::waveform(
            ui.painter(),
            rect,
            &values,
            if clip.muted { MUTED } else { design::TEAL },
        );
        let x = |frame: f64| {
            rect.left() + ((frame - view.start) / (view.end - view.start)) as f32 * rect.width()
        };
        let cues = self
            .document
            .media
            .cues
            .values()
            .filter(|c| c.clip == clip.id)
            .cloned()
            .collect::<Vec<_>>();
        for cue in &cues {
            let a = x(cue.start as f64).clamp(rect.left(), rect.right());
            let b = x(cue.end as f64).clamp(rect.left(), rect.right());
            if b > a {
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        Pos2::new(a, rect.bottom() - 6.),
                        Pos2::new(b, rect.bottom()),
                    ),
                    0.,
                    design::AMBER,
                );
            }
        }
        if self.frame >= view.start && self.frame < view.end {
            let px = x(self.frame);
            ui.painter().line_segment(
                [Pos2::new(px, rect.top()), Pos2::new(px, rect.bottom())],
                Stroke::new(1.5, Color32::WHITE),
            );
        }
        self.audio_waveform_input(&response, rect, view);
        design::summary(
            ui,
            format!(
                "[{:.0}, {:.0}) f · frame {} · source amplitude before gain/mute",
                view.start, view.end, self.frame as u32
            ),
        );
        let status = if !clip_view.overlaps(&shot) {
            "Outside shot · move the clip or change the shot range"
        } else if clip.muted {
            "Clip muted · waveform retained"
        } else if clip.gain == 0. {
            "Gain is zero · waveform retained"
        } else if !self.media_ui.sound {
            "Playback sound off"
        } else {
            "Embedded source ready"
        };
        design::summary(ui, status);
        if !cues.is_empty() {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Previous cue").clicked() {
                    self.navigate_audio_cue(false);
                }
                if ui.button("Next cue").clicked() {
                    self.navigate_audio_cue(true);
                }
            });
        }
        ui.separator();
        design::section(ui, "Clip properties");
        let mut responses = vec![
            design::property(ui, "Name", |ui| ui.text_edit_singleline(&mut clip.name)),
            design::number(
                ui,
                "Timeline start",
                &mut clip.start,
                " f",
                0..=MAX_FRAME - 1,
                1.,
            ),
            design::slider(ui, "Gain", &mut clip.gain, 0. ..=4., "×"),
            ui.checkbox(&mut clip.muted, "Mute clip (retain mouth cues)"),
        ];
        let mut input = clip.source_in as f64 / info.rate as f64;
        let mut output = clip.source_out as f64 / info.rate as f64;
        let duration = info.frames as f64 / info.rate as f64;
        let asset = &self.document.media.audio[&clip.asset];
        design::advanced(
            ui,
            ("audio-source", clip.id),
            "Source & trim",
            format!(
                "{} · {:.3}–{:.3} s of {:.2} s",
                asset.name, input, output, duration
            ),
            |ui| {
                design::summary(
                    ui,
                    format!(
                        "PCM16 WAV · {} Hz · {} channels · {}",
                        info.rate,
                        info.channels,
                        media_catalog::size(asset.bytes.len())
                    ),
                );
                design::summary(
                    ui,
                    "Embedded in the project. Playback does not depend on the original file remaining on disk.",
                );
                responses.push(design::number(
                    ui,
                    "Source start",
                    &mut input,
                    " s",
                    0. ..=duration,
                    0.01,
                ));
                responses.push(design::number(
                    ui,
                    "Source end (excl.)",
                    &mut output,
                    " s",
                    0. ..=duration,
                    0.01,
                ));
            },
        );
        if responses
            .iter()
            .any(|r| r.drag_started() || r.gained_focus())
        {
            self.begin("Audio settings");
        }
        if responses.iter().any(egui::Response::changed) {
            clip.source_in = (input * info.rate as f64).round() as u64;
            clip.source_out = (output * info.rate as f64).round() as u64;
            self.playing = false;
            self.edit("Audio settings", MediaEdit::UpdateClip(clip.clone()).into());
        }
        if responses.iter().any(|r| r.drag_stopped() || r.lost_focus())
            || self.history.transaction_label() == Some("Audio settings")
                && !ui.input(|i| i.pointer.any_down())
                && !ui.ctx().egui_wants_keyboard_input()
        {
            self.history.commit();
        }
        if !cues.is_empty() {
            design::advanced(
                ui,
                ("clip-cues", clip.id),
                "Cue list",
                format!("{} mouth cues · amber waveform markers", cues.len()),
                |ui| {
                    for cue in &cues {
                        let name = cue
                            .child
                            .and_then(|id| self.document.root.find(id))
                            .map_or("None", |n| n.name.as_str());
                        let label = format!("{}–{} f · {name}", cue.start, cue.end);
                        if ui
                            .add_enabled(
                                cue.start >= shot.start && cue.start < shot.end,
                                egui::Button::new(label),
                            )
                            .clicked()
                        {
                            self.seek(cue.start);
                        }
                    }
                },
            );
        }
        if ui.button("Remove clip and its cues").clicked()
            && self.media_edit("Delete audio clip", MediaEdit::DeleteClip(clip.id))
        {
            self.media_ui.selected_clip = self.document.media.clips.keys().next().copied();
        }
    }
}
