//! Dark theme and small styled widgets.

use eframe::egui::{
    self, Color32, CornerRadius, FontId, Margin, RichText, Stroke, TextStyle, Vec2,
};

pub const BG: Color32 = Color32::from_rgb(17, 20, 25);
pub const SURFACE: Color32 = Color32::from_rgb(23, 27, 33);
pub const CARD: Color32 = Color32::from_rgb(29, 34, 42);
pub const FIELD: Color32 = Color32::from_rgb(13, 16, 20);
pub const BORDER: Color32 = Color32::from_rgb(45, 52, 63);
pub const TEXT: Color32 = Color32::from_rgb(224, 229, 236);
pub const MUTED: Color32 = Color32::from_rgb(136, 147, 161);
pub const ACCENT: Color32 = Color32::from_rgb(52, 196, 176);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(22, 84, 77);
pub const DANGER: Color32 = Color32::from_rgb(233, 92, 84);
pub const WARN: Color32 = Color32::from_rgb(230, 175, 80);

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |s| {
        let r = CornerRadius::same(8);
        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.window_fill = CARD;
        v.window_stroke = Stroke::new(1.0, BORDER);
        v.extreme_bg_color = FIELD;
        v.text_edit_bg_color = Some(FIELD);
        v.faint_bg_color = SURFACE;
        v.hyperlink_color = ACCENT;
        v.warn_fg_color = WARN;
        v.error_fg_color = DANGER;
        v.window_corner_radius = CornerRadius::same(10);
        v.menu_corner_radius = CornerRadius::same(8);
        v.selection.bg_fill = ACCENT_DARK;
        v.selection.stroke = Stroke::new(1.0, ACCENT);

        let w = &mut v.widgets;
        w.noninteractive.bg_fill = CARD;
        w.noninteractive.weak_bg_fill = CARD;
        w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
        w.noninteractive.corner_radius = r;

        w.inactive.bg_fill = Color32::from_rgb(38, 44, 54);
        w.inactive.weak_bg_fill = Color32::from_rgb(38, 44, 54);
        w.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        w.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        w.inactive.corner_radius = r;

        w.hovered.bg_fill = Color32::from_rgb(48, 56, 68);
        w.hovered.weak_bg_fill = Color32::from_rgb(48, 56, 68);
        w.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
        w.hovered.fg_stroke = Stroke::new(1.5, Color32::WHITE);
        w.hovered.corner_radius = r;
        w.hovered.expansion = 0.0;

        w.active.bg_fill = Color32::from_rgb(56, 65, 79);
        w.active.weak_bg_fill = Color32::from_rgb(56, 65, 79);
        w.active.bg_stroke = Stroke::new(1.0, ACCENT);
        w.active.fg_stroke = Stroke::new(1.5, Color32::WHITE);
        w.active.corner_radius = r;
        w.active.expansion = 0.0;

        w.open = w.hovered;

        s.spacing.item_spacing = Vec2::new(8.0, 8.0);
        s.spacing.button_padding = Vec2::new(12.0, 6.0);
        s.spacing.interact_size.y = 30.0;

        s.text_styles = [
            (TextStyle::Heading, FontId::proportional(24.0)),
            (TextStyle::Body, FontId::proportional(15.0)),
            (TextStyle::Button, FontId::proportional(15.0)),
            (TextStyle::Small, FontId::proportional(12.5)),
            (TextStyle::Monospace, FontId::monospace(14.5)),
        ]
        .into();
    });
}

/// Filled accent button for the main action on a screen.
pub fn primary(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .color(Color32::from_rgb(8, 30, 27))
                .strong(),
        )
        .fill(ACCENT)
        .stroke(Stroke::NONE)
        .min_size(Vec2::new(0.0, 32.0)),
    )
}

/// Quiet button with red text, for destructive actions.
pub fn danger(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(text).color(DANGER)).min_size(Vec2::new(0.0, 32.0)))
}

pub fn secondary(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(text).min_size(Vec2::new(0.0, 32.0)))
}

/// Rounded card that holds a section of content.
pub fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(22))
        .show(ui, add)
        .inner
}

/// Small coloured tag.
pub fn pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.18))
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.6)))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::symmetric(10, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(color).size(13.0))
        });
}

pub fn action_color(action: &str) -> Color32 {
    match action {
        "Keep running" => Color32::from_rgb(88, 196, 120),
        "Transfer" => Color32::from_rgb(96, 160, 240),
        "Cancel" => DANGER,
        "Close account" => Color32::from_rgb(236, 140, 70),
        "Archive only" => Color32::from_rgb(160, 168, 180),
        _ => MUTED,
    }
}

/// Full-width tinted box for a message the user should read first.
pub fn notice(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.12))
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.5)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(text).color(color));
        });
}

/// Muted label used for field names.
pub fn label(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).color(MUTED));
}

/// Single-line text field with comfortable padding.
pub fn field(
    ui: &mut egui::Ui,
    value: &mut String,
    hint: &str,
    width: f32,
    password: bool,
) -> egui::Response {
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .password(password)
            .margin(Margin::symmetric(10, 7))
            .desired_width(width),
    )
}

pub fn multiline(ui: &mut egui::Ui, value: &mut String, rows: usize, width: f32) -> egui::Response {
    ui.add(
        egui::TextEdit::multiline(value)
            .desired_rows(rows)
            .margin(Margin::symmetric(10, 8))
            .desired_width(width),
    )
}

/// "Skynr Keep" wordmark.
pub fn wordmark(ui: &mut egui::Ui, size: f32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label(RichText::new("Skynr").size(size).strong().color(TEXT));
        ui.label(RichText::new(" Keep").size(size).color(ACCENT));
    });
}

/// Centered wordmark for the setup and unlock screens.
pub fn wordmark_centered(ui: &mut egui::Ui, size: f32) {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        "Skynr",
        0.0,
        egui::TextFormat {
            font_id: FontId::proportional(size),
            color: TEXT,
            ..Default::default()
        },
    );
    job.append(
        " Keep",
        0.0,
        egui::TextFormat {
            font_id: FontId::proportional(size),
            color: ACCENT,
            ..Default::default()
        },
    );
    ui.label(job);
}

/// Full-width accent button with the label centered.
pub fn primary_wide(ui: &mut egui::Ui, text: &str, width: f32, height: f32) -> egui::Response {
    let label = RichText::new(text)
        .color(Color32::from_rgb(8, 30, 27))
        .strong();
    ui.add(
        egui::Button::new((egui::Atom::grow(), label, egui::Atom::grow()))
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .min_size(Vec2::new(width, height)),
    )
}
