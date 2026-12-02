use super::*;

pub const BACKGROUND: Color32 = Color32::from_rgb(19, 23, 28);
pub const PANEL: Color32 = Color32::from_rgb(27, 32, 39);
pub const RAISED: Color32 = Color32::from_rgb(35, 42, 50);
pub const BORDER: Color32 = Color32::from_rgb(49, 58, 69);
pub const TEXT: Color32 = Color32::from_rgb(225, 231, 238);
pub const SUBTLE: Color32 = Color32::from_rgb(151, 165, 181);
pub const TEAL: Color32 = Color32::from_rgb(99, 208, 185);
pub const AMBER: Color32 = Color32::from_rgb(239, 185, 101);
pub const ERROR: Color32 = Color32::from_rgb(245, 128, 133);
pub const SPACING: f32 = 8.;

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.faint_bg_color = RAISED;
    v.extreme_bg_color = BACKGROUND;
    v.override_text_color = Some(TEXT);
    v.weak_text_color = Some(SUBTLE);
    v.selection.bg_fill = Color32::from_rgb(39, 73, 71);
    v.selection.stroke = Stroke::new(1., TEAL);
    v.window_stroke = Stroke::new(1., BORDER);
    v.window_corner_radius = 8.into();
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.noninteractive,
    ] {
        w.corner_radius = 4.into();
        w.expansion = 0.;
        w.bg_stroke = Stroke::new(1., BORDER);
        w.fg_stroke = Stroke::new(1.4, TEXT);
    }
    v.widgets.inactive.bg_fill = RAISED;
    v.widgets.inactive.weak_bg_fill = RAISED;
    v.widgets.hovered.bg_fill = Color32::from_rgb(47, 58, 69);
    v.widgets.hovered.weak_bg_fill = v.widgets.hovered.bg_fill;
    v.widgets.hovered.bg_stroke = Stroke::new(1., SUBTLE);
    v.widgets.active.bg_fill = Color32::from_rgb(43, 77, 76);
    v.widgets.active.weak_bg_fill = v.widgets.active.bg_fill;
    v.widgets.active.bg_stroke = Stroke::new(1., TEAL);
    v.widgets.noninteractive.bg_fill = BACKGROUND;
    v.widgets.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
    ctx.set_visuals_of(egui::Theme::Dark, v);
    ctx.style_mut_of(egui::Theme::Dark, |s| {
        s.text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(12.));
        s.text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(12.));
        s.text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(10.5));
        s.text_styles
            .insert(egui::TextStyle::Heading, FontId::proportional(16.));
        s.text_styles
            .insert(egui::TextStyle::Monospace, FontId::monospace(11.));
        s.spacing.item_spacing = Vec2::new(SPACING, 6.);
        s.spacing.button_padding = Vec2::new(10., 6.);
        s.spacing.interact_size = Vec2::new(28., 28.);
        s.spacing.slider_width = 120.;
        s.spacing.combo_width = 140.;
        s.spacing.text_edit_width = 140.;
        s.spacing.indent = 14.;
    });
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Rectangle,
    Ellipse,
    Brush,
    Bucket,
    Eraser,
    Hand,
    Pointer,
    Move,
    Rotate,
    Scale,
    Points,
    Pen,
    Bone,
    Weight,
    Key,
    Camera,
    Export,
    Layers,
    Folder,
    Image,
    Text,
    Eye,
    EyeOff,
    Lock,
    Unlock,
    Plus,
    Trash,
    Copy,
    Up,
    Down,
    Save,
    Open,
    Undo,
    Redo,
    Play,
    Pause,
    First,
    Last,
    Previous,
    Next,
    Loop,
    Settings,
    Fit,
    Curve,
    Audio,
    Track,
    Check,
    Info,
    Search,
    Help,
}
pub const ICONS: &[(Icon, &str)] = &[
    (Icon::Rectangle, "Rectangle"),
    (Icon::Ellipse, "Ellipse"),
    (Icon::Brush, "Brush"),
    (Icon::Bucket, "Bucket"),
    (Icon::Eraser, "Eraser"),
    (Icon::Hand, "Pan workspace"),
    (Icon::Pointer, "Select"),
    (Icon::Move, "Move"),
    (Icon::Rotate, "Rotate"),
    (Icon::Scale, "Scale"),
    (Icon::Points, "Edit points"),
    (Icon::Pen, "Draw"),
    (Icon::Bone, "Rig"),
    (Icon::Weight, "Weights"),
    (Icon::Key, "Keyframe"),
    (Icon::Camera, "Camera"),
    (Icon::Export, "Export"),
    (Icon::Layers, "Layers"),
    (Icon::Folder, "Group"),
    (Icon::Image, "Artwork"),
    (Icon::Text, "Editable text"),
    (Icon::Eye, "Visible"),
    (Icon::EyeOff, "Hidden"),
    (Icon::Lock, "Locked"),
    (Icon::Unlock, "Unlocked"),
    (Icon::Plus, "Add"),
    (Icon::Trash, "Delete"),
    (Icon::Copy, "Duplicate"),
    (Icon::Up, "Move up"),
    (Icon::Down, "Move down"),
    (Icon::Save, "Save"),
    (Icon::Open, "Open"),
    (Icon::Undo, "Undo"),
    (Icon::Redo, "Redo"),
    (Icon::Play, "Play"),
    (Icon::Pause, "Pause"),
    (Icon::First, "First frame"),
    (Icon::Last, "Last frame"),
    (Icon::Previous, "Previous"),
    (Icon::Next, "Next"),
    (Icon::Loop, "Loop"),
    (Icon::Settings, "Settings"),
    (Icon::Fit, "Fit view"),
    (Icon::Curve, "Curves"),
    (Icon::Audio, "Audio"),
    (Icon::Track, "Tracking"),
    (Icon::Check, "Done"),
    (Icon::Info, "Information"),
    (Icon::Search, "Search"),
    (Icon::Help, "Help"),
];

// Original 24-unit outline geometry: no font glyph or external image dependency.
pub fn paint_icon(p: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let rect = Rect::from_center_size(rect.center(), Vec2::splat(rect.width().min(rect.height())))
        .shrink(2.);
    let at = |x: f32, y: f32| rect.min + Vec2::new(x, y) * (rect.width() / 24.);
    let stroke = Stroke::new(1.5, color);
    let line = |points: &[[f32; 2]]| {
        p.add(egui::Shape::line(
            points.iter().map(|v| at(v[0], v[1])).collect(),
            stroke,
        ));
    };
    let box_ = |x, y, w, h| {
        p.rect_stroke(
            Rect::from_min_max(at(x, y), at(x + w, y + h)),
            2.,
            stroke,
            egui::StrokeKind::Inside,
        );
    };
    let circle = |x, y, r| {
        p.circle_stroke(at(x, y), r * rect.width() / 24., stroke);
    };
    match icon {
        Icon::Rectangle => box_(3., 5., 18., 14.),
        Icon::Ellipse => {
            p.add(egui::Shape::ellipse_stroke(
                at(12., 12.),
                Vec2::new(10., 7.) * (rect.width() / 24.),
                stroke,
            ));
        }
        Icon::Brush => {
            line(&[[15., 3.], [20., 7.], [10., 17.], [6., 13.], [15., 3.]]);
            line(&[[6., 13.], [3., 21.], [10., 17.]]);
        }
        Icon::Bucket => {
            line(&[[6., 4.], [17., 15.], [10., 21.], [1., 12.], [10., 3.]]);
            line(&[[4., 10.], [16., 10.]]);
            p.circle_filled(at(20., 18.), 2. * rect.width() / 24., color);
        }
        Icon::Eraser => {
            line(&[
                [3., 15.],
                [13., 4.],
                [21., 12.],
                [13., 21.],
                [9., 21.],
                [3., 15.],
            ]);
            line(&[[7., 11.], [16., 18.]]);
        }
        Icon::Hand => {
            line(&[
                [6., 12.],
                [6., 6.],
                [9., 6.],
                [9., 12.],
                [9., 3.],
                [12., 3.],
                [12., 12.],
                [12., 5.],
                [15., 5.],
                [15., 13.],
                [15., 8.],
                [18., 8.],
                [18., 17.],
                [15., 22.],
                [8., 22.],
                [3., 15.],
                [4., 12.],
                [8., 15.],
            ]);
        }
        Icon::Pointer => line(&[[5., 3.], [19., 12.], [12., 14.], [9., 21.], [5., 3.]]),
        Icon::Move => {
            line(&[[12., 2.], [12., 22.]]);
            line(&[[2., 12.], [22., 12.]]);
            line(&[[8., 6.], [12., 2.], [16., 6.]]);
            line(&[[8., 18.], [12., 22.], [16., 18.]]);
            line(&[[6., 8.], [2., 12.], [6., 16.]]);
            line(&[[18., 8.], [22., 12.], [18., 16.]]);
        }
        Icon::Rotate => {
            line(&[
                [19., 8.],
                [17., 4.],
                [12., 2.],
                [6., 4.],
                [3., 9.],
                [3., 15.],
                [7., 20.],
                [13., 22.],
                [19., 19.],
                [21., 14.],
            ]);
            line(&[[14., 8.], [20., 9.], [21., 3.]]);
            circle(12., 12., 1.);
        }
        Icon::Scale => {
            box_(3., 13., 8., 8.);
            line(&[[10., 14.], [21., 3.], [14., 3.]]);
            line(&[[21., 3.], [21., 10.]]);
        }
        Icon::Points => {
            line(&[[5., 18.], [11., 6.], [20., 15.]]);
            box_(2., 15., 6., 6.);
            box_(8., 3., 6., 6.);
            circle(20., 15., 2.5);
        }
        Icon::Text => {
            line(&[[5., 5.], [19., 5.]]);
            line(&[[12., 5.], [12., 20.]]);
            line(&[[8., 20.], [16., 20.]]);
        }
        Icon::Pen => {
            line(&[
                [4., 20.],
                [6., 13.],
                [16., 3.],
                [21., 8.],
                [11., 18.],
                [4., 20.],
            ]);
            line(&[[14., 5.], [19., 10.]]);
        }
        Icon::Bone => {
            circle(6., 18., 3.);
            circle(18., 6., 3.);
            line(&[[8., 15.], [15., 8.]]);
            line(&[[9., 18.], [18., 9.]]);
        }
        Icon::Weight => {
            circle(12., 12., 9.);
            circle(12., 12., 5.);
            circle(12., 12., 1.);
        }
        Icon::Key => line(&[[12., 3.], [21., 12.], [12., 21.], [3., 12.], [12., 3.]]),
        Icon::Camera => {
            box_(3., 7., 18., 13.);
            line(&[[7., 7.], [9., 3.], [15., 3.], [17., 7.]]);
            circle(12., 13., 4.);
        }
        Icon::Export => {
            line(&[[12., 15.], [12., 2.]]);
            line(&[[7., 7.], [12., 2.], [17., 7.]]);
            line(&[[4., 13.], [4., 21.], [20., 21.], [20., 13.]]);
        }
        Icon::Layers => {
            line(&[[3., 8.], [12., 3.], [21., 8.], [12., 13.], [3., 8.]]);
            line(&[[3., 12.], [12., 17.], [21., 12.]]);
            line(&[[3., 16.], [12., 21.], [21., 16.]]);
        }
        Icon::Folder | Icon::Open => {
            line(&[
                [3., 20.],
                [3., 5.],
                [10., 5.],
                [12., 8.],
                [21., 8.],
                [21., 20.],
                [3., 20.],
            ]);
            if icon == Icon::Open {
                line(&[[3., 20.], [7., 12.], [23., 12.], [21., 20.]]);
            }
        }
        Icon::Image => {
            box_(3., 3., 18., 18.);
            circle(8., 8., 2.);
            line(&[[4., 19.], [11., 12.], [15., 16.], [18., 13.], [21., 16.]]);
        }
        Icon::Eye | Icon::EyeOff => {
            line(&[
                [2., 12.],
                [6., 7.],
                [12., 5.],
                [18., 7.],
                [22., 12.],
                [18., 17.],
                [12., 19.],
                [6., 17.],
                [2., 12.],
            ]);
            circle(12., 12., 3.);
            if icon == Icon::EyeOff {
                line(&[[3., 3.], [21., 21.]]);
            }
        }
        Icon::Lock | Icon::Unlock => {
            box_(5., 10., 14., 11.);
            if icon == Icon::Lock {
                line(&[
                    [8., 10.],
                    [8., 5.],
                    [10., 3.],
                    [14., 3.],
                    [16., 5.],
                    [16., 10.],
                ]);
            } else {
                line(&[[8., 10.], [8., 5.], [10., 3.], [14., 3.], [16., 5.]]);
            }
            line(&[[12., 14.], [12., 17.]]);
        }
        Icon::Plus => {
            line(&[[12., 4.], [12., 20.]]);
            line(&[[4., 12.], [20., 12.]]);
        }
        Icon::Trash => {
            line(&[[3., 6.], [21., 6.]]);
            line(&[[8., 6.], [8., 3.], [16., 3.], [16., 6.]]);
            line(&[[6., 6.], [7., 21.], [17., 21.], [18., 6.]]);
            line(&[[10., 10.], [10., 17.]]);
            line(&[[14., 10.], [14., 17.]]);
        }
        Icon::Copy => {
            box_(3., 3., 13., 13.);
            box_(8., 8., 13., 13.);
        }
        Icon::Up => line(&[[6., 15.], [12., 9.], [18., 15.]]),
        Icon::Down => line(&[[6., 9.], [12., 15.], [18., 9.]]),
        Icon::Previous => line(&[[15., 5.], [8., 12.], [15., 19.]]),
        Icon::Next => line(&[[9., 5.], [16., 12.], [9., 19.]]),
        Icon::Save => {
            line(&[
                [3., 3.],
                [18., 3.],
                [21., 6.],
                [21., 21.],
                [3., 21.],
                [3., 3.],
            ]);
            box_(7., 3., 9., 6.);
            box_(7., 14., 10., 7.);
        }
        Icon::Undo | Icon::Redo => {
            let flip = if icon == Icon::Undo { 0. } else { 24. };
            let sx = if icon == Icon::Undo { 1. } else { -1. };
            let points: Vec<_> = [[4., 10.], [11., 6.], [17., 7.], [20., 12.], [18., 18.]]
                .map(|[x, y]| [flip + sx * x, y])
                .to_vec();
            line(&points);
            line(&[
                [flip + sx * 4., 4.],
                [flip + sx * 4., 10.],
                [flip + sx * 10., 11.],
            ]);
        }
        Icon::Play => line(&[[7., 4.], [20., 12.], [7., 20.], [7., 4.]]),
        Icon::Pause => {
            line(&[[8., 4.], [8., 20.]]);
            line(&[[16., 4.], [16., 20.]]);
        }
        Icon::First | Icon::Last => {
            let sx = if icon == Icon::First { 1. } else { -1. };
            let ox = if icon == Icon::First { 0. } else { 24. };
            line(&[[ox + sx * 6., 4.], [ox + sx * 6., 20.]]);
            line(&[
                [ox + sx * 18., 5.],
                [ox + sx * 9., 12.],
                [ox + sx * 18., 19.],
            ]);
        }
        Icon::Loop => {
            line(&[[4., 10.], [4., 5.], [19., 5.], [22., 8.]]);
            line(&[[18., 2.], [22., 8.], [16., 8.]]);
            line(&[[20., 14.], [20., 19.], [5., 19.], [2., 16.]]);
            line(&[[8., 16.], [2., 16.], [6., 22.]]);
        }
        Icon::Settings => {
            line(&[[3., 6.], [21., 6.]]);
            line(&[[3., 12.], [21., 12.]]);
            line(&[[3., 18.], [21., 18.]]);
            circle(8., 6., 2.);
            circle(16., 12., 2.);
            circle(10., 18., 2.);
        }
        Icon::Fit => {
            for (x, y, sx, sy) in [
                (3., 3., 1., 1.),
                (21., 3., -1., 1.),
                (3., 21., 1., -1.),
                (21., 21., -1., -1.),
            ] {
                line(&[[x + sx * 5., y], [x, y], [x, y + sy * 5.]]);
            }
        }
        Icon::Curve => {
            line(&[[3., 21.], [3., 3.]]);
            line(&[[3., 21.], [21., 21.]]);
            line(&[
                [5., 18.],
                [8., 17.],
                [10., 14.],
                [12., 8.],
                [15., 5.],
                [20., 4.],
            ]);
            circle(12., 8., 2.);
        }
        Icon::Audio => {
            line(&[
                [4., 10.],
                [7., 10.],
                [12., 5.],
                [12., 19.],
                [7., 14.],
                [4., 14.],
                [4., 10.],
            ]);
            line(&[[16., 8.], [18., 12.], [16., 16.]]);
            line(&[[19., 4.], [22., 12.], [19., 20.]]);
        }
        Icon::Track => {
            box_(4., 4., 16., 16.);
            line(&[[12., 1.], [12., 8.]]);
            line(&[[12., 16.], [12., 23.]]);
            line(&[[1., 12.], [8., 12.]]);
            line(&[[16., 12.], [23., 12.]]);
            circle(12., 12., 2.);
        }
        Icon::Check => line(&[[4., 12.], [9., 17.], [20., 6.]]),
        Icon::Search => {
            circle(10., 10., 7.);
            line(&[[15., 15.], [21., 21.]]);
        }
        Icon::Help | Icon::Info => {
            circle(12., 12., 10.);
            if icon == Icon::Info {
                line(&[[12., 10.], [12., 17.]]);
                circle(12., 6., 0.5);
            } else {
                line(&[
                    [8., 8.],
                    [9., 5.],
                    [14., 5.],
                    [16., 8.],
                    [15., 11.],
                    [12., 13.],
                    [12., 15.],
                ]);
                circle(12., 19., 0.5);
            }
        }
    }
}
pub fn icon_button(ui: &mut egui::Ui, icon: Icon, label: &str, active: bool) -> egui::Response {
    let r = ui.add(
        egui::Button::new("")
            .min_size(Vec2::splat(28.))
            .frame(false)
            .selected(active),
    );
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    paint_icon(
        ui.painter(),
        r.rect.shrink(4.),
        icon,
        if !ui.is_enabled() {
            SUBTLE.gamma_multiply(0.45)
        } else if active {
            TEAL
        } else {
            ui.style().interact(&r).fg_stroke.color
        },
    );
    r.on_hover_text(label).on_disabled_hover_text(label)
}
pub fn button(ui: &mut egui::Ui, icon: Icon, label: &str, primary: bool) -> egui::Response {
    let fg = if !ui.is_enabled() {
        SUBTLE.gamma_multiply(0.45)
    } else if primary {
        BACKGROUND
    } else {
        TEXT
    };
    let mut b = egui::Button::new(RichText::new(format!("     {label}")).color(fg));
    if primary && ui.is_enabled() {
        b = b.fill(TEAL);
    }
    let r = ui.add(b);
    paint_icon(
        ui.painter(),
        Rect::from_center_size(
            Pos2::new(r.rect.left() + 14., r.rect.center().y),
            Vec2::splat(18.),
        ),
        icon,
        fg,
    );
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    r
}
pub fn section(ui: &mut egui::Ui, label: &str) {
    ui.add_space(4.);
    ui.label(
        RichText::new(label.to_uppercase())
            .size(10.)
            .strong()
            .color(SUBTLE),
    );
    ui.add_space(2.);
}

/// Shared inspector row. The returned response belongs to the value widget so
/// existing drag/focus transactions keep their original boundaries.
pub fn property(
    ui: &mut egui::Ui,
    label: &str,
    add: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> egui::Response {
    ui.push_id(label, |ui| {
        ui.horizontal(|ui| {
            let width = (ui.available_width() * 0.38).clamp(78., 116.);
            let caption = ui
                .add_sized(
                    [width, 28.],
                    egui::Label::new(label).truncate().halign(egui::Align::Min),
                )
                .on_hover_text(label);
            let response = add(ui);
            response.labelled_by(caption.id)
        })
        .inner
    })
    .inner
}

pub fn number<T: egui::emath::Numeric>(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut T,
    unit: &str,
    range: std::ops::RangeInclusive<T>,
    speed: f64,
) -> egui::Response {
    property(ui, label, |ui| {
        ui.add_sized(
            [ui.available_width().min(200.), 28.],
            egui::DragValue::new(value)
                .suffix(unit)
                .speed(speed)
                .range(range)
                .clamp_existing_to_range(false),
        )
    })
}

pub fn xy(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut [f64; 2],
    unit: &str,
    speed: f64,
) -> [egui::Response; 2] {
    [
        number(
            ui,
            &format!("{label} X"),
            &mut value[0],
            unit,
            -1e6..=1e6,
            speed,
        ),
        number(
            ui,
            &format!("{label} Y"),
            &mut value[1],
            unit,
            -1e6..=1e6,
            speed,
        ),
    ]
}

pub fn frame_range(ui: &mut egui::Ui, label: &str, value: &mut [u32; 2]) -> [egui::Response; 2] {
    section(ui, label);
    [
        number(ui, "Start", &mut value[0], " f", 0..=MAX_FRAME - 1, 1.),
        number(
            ui,
            "End (exclusive)",
            &mut value[1],
            " f",
            1..=MAX_FRAME,
            1.,
        ),
    ]
}

pub fn slider<T: egui::emath::Numeric>(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut T,
    range: std::ops::RangeInclusive<T>,
    unit: &str,
) -> egui::Response {
    property(ui, label, |ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 68.).clamp(32., 110.);
        ui.add(
            egui::Slider::new(value, range)
                .suffix(unit)
                .clamping(egui::SliderClamping::Edits),
        )
    })
}

pub fn key_button(ui: &mut egui::Ui, enabled: bool, label: &str) -> egui::Response {
    ui.add_enabled_ui(enabled, |ui| button(ui, Icon::Key, label, false))
        .inner
        .on_disabled_hover_text("Switch to Animate to author keys at the current frame.")
}

pub fn summary(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.add(egui::Label::new(RichText::new(text.into()).small().color(SUBTLE)).wrap());
}

pub fn advanced<R>(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    summary: impl Into<String>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> Option<R> {
    ui.add_space(4.);
    let result = egui::CollapsingHeader::new(label)
        .id_salt(id)
        .default_open(
            ui.ctx()
                .data(|data| data.get_temp::<bool>(egui::Id::unique("advanced-property-default")))
                .unwrap_or(false),
        )
        .show(ui, add);
    self::summary(ui, summary);
    result.body_returned
}
pub fn hint(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new()
        .fill(BACKGROUND)
        .corner_radius(4)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.label(RichText::new(text).small().color(SUBTLE));
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn luminance(c: Color32) -> f64 {
        let channel = |v: u8| {
            let v = v as f64 / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }
    #[test]
    fn text_and_selection_tokens_keep_readable_contrast() {
        for (fg, bg) in [
            (TEXT, PANEL),
            (SUBTLE, PANEL),
            (TEAL, PANEL),
            (AMBER, PANEL),
            (BACKGROUND, TEAL),
        ] {
            let a = luminance(fg);
            let b = luminance(bg);
            assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5);
        }
    }
    #[test]
    fn property_rows_fit_compact_width_and_preserve_existing_values() {
        for width in [290., 400.] {
            let ctx = egui::Context::default();
            apply(&ctx);
            let mut coordinate = 123456.789012345;
            let mut gain = 12_f32;
            let mut identity = u64::MAX;
            let mut ids = Vec::new();
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 700.))),
                    ..Default::default()
                },
                |root| {
                    egui::CentralPanel::default().show(root, |ui| {
                        let right = ui.max_rect().right();
                        for response in [
                            number(
                                ui,
                                "A long property label",
                                &mut coordinate,
                                " px/s²",
                                -10. ..=10.,
                                0.1,
                            ),
                            slider(ui, "Gain", &mut gain, 0. ..=4., "×"),
                            number(ui, "Seed", &mut identity, "", 0..=10, 1.),
                        ] {
                            assert!(
                                response.rect.right() <= right + 1.,
                                "Property overflow at {width}"
                            );
                            assert!(response.rect.height() >= 28.);
                            assert!(!response.changed());
                            ids.push(response.id);
                        }
                    });
                },
            );
            output.textures_delta.clear();
            assert_eq!(coordinate, 123456.789012345);
            assert_eq!(gain, 12.);
            assert_eq!(identity, u64::MAX);
            assert!(ids[0] != ids[1] && ids[1] != ids[2]);
        }
    }
    #[test]
    fn collapsed_advanced_sections_do_not_run_hidden_fields() {
        for open in [false, true] {
            let ctx = egui::Context::default();
            ctx.data_mut(|data| {
                data.insert_temp(egui::Id::unique("advanced-property-default"), open)
            });
            let mut called = false;
            let mut output = ctx.run_ui(egui::RawInput::default(), |root| {
                egui::CentralPanel::default().show(root, |ui| {
                    advanced(
                        ui,
                        "test-details",
                        "Advanced · solver",
                        "12 iterations",
                        |ui| {
                            called = true;
                            ui.label("Solver detail");
                        },
                    );
                });
            });
            output.textures_delta.clear();
            assert_eq!(called, open);
        }
    }
}
