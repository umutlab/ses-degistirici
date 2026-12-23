//! Renkler, yazı tipleri ve egui stili.

use std::path::Path;
use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke, TextStyle, Visuals,
    vec2,
};

pub const BG: Color32 = Color32::from_rgb(0x0E, 0x11, 0x16);
pub const SURFACE: Color32 = Color32::from_rgb(0x17, 0x1B, 0x22);
pub const RAISED: Color32 = Color32::from_rgb(0x22, 0x28, 0x33);
pub const HOVER: Color32 = Color32::from_rgb(0x2D, 0x35, 0x43);
/// Denetim sınırı: zeminle 3:1 üzeri karşıtlık.
pub const BORDER: Color32 = Color32::from_rgb(0x6C, 0x78, 0x8C);
pub const LINE: Color32 = Color32::from_rgb(0x2A, 0x31, 0x3D);
pub const TEXT: Color32 = Color32::from_rgb(0xF2, 0xF5, 0xF9);
pub const MUTED: Color32 = Color32::from_rgb(0xA9, 0xB4, 0xC4);
pub const ACCENT: Color32 = Color32::from_rgb(0x6E, 0xA8, 0xFF);
pub const LIVE: Color32 = Color32::from_rgb(0x3D, 0xDC, 0x84);
pub const RECORD: Color32 = Color32::from_rgb(0xFF, 0x6B, 0x6B);
pub const WARNING: Color32 = Color32::from_rgb(0xFF, 0xC2, 0x4B);
/// Renkli dolguların üstündeki yazı ve simge.
pub const ON_COLOR: Color32 = Color32::from_rgb(0x08, 0x0C, 0x12);

pub const RADIUS: CornerRadius = CornerRadius::same(8);
pub const CONTROL_HEIGHT: f32 = 44.0;

pub fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("strong".into()))
}

pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, strong(20.0)),
            (TextStyle::Body, FontId::proportional(15.0)),
            (TextStyle::Button, FontId::proportional(15.0)),
            (TextStyle::Small, FontId::proportional(13.0)),
            (TextStyle::Monospace, FontId::monospace(14.0)),
        ]
        .into();
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.button_padding = vec2(14.0, 8.0);
        style.spacing.interact_size.y = CONTROL_HEIGHT;
        style.spacing.menu_margin = Margin::same(6);
        style.interaction.selectable_labels = false;
        style.visuals = visuals();
    });
}

/// Windows'un Segoe UI'ı (Türkçe harfler tam); bulunamazsa egui'nin yazı tipine düşülür.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let folder = Path::new(&windows).join("Fonts");
    let mut strong_family = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if let Ok(bytes) = std::fs::read(folder.join("segoeui.ttf")) {
        fonts.font_data.insert("segoe".into(), Arc::new(FontData::from_owned(bytes)));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "segoe".into());
        strong_family.insert(0, "segoe".into());
    }
    if let Ok(bytes) = std::fs::read(folder.join("seguisb.ttf")) {
        fonts.font_data.insert("segoe-strong".into(), Arc::new(FontData::from_owned(bytes)));
        strong_family.insert(0, "segoe-strong".into());
    }
    fonts.families.insert(FontFamily::Name("strong".into()), strong_family);
    fonts
}

fn visuals() -> Visuals {
    let mut v = Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.weak_text_color = Some(MUTED);
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    v.window_stroke = Stroke::new(1.0, LINE);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = RADIUS;
    v.extreme_bg_color = BG;
    v.hyperlink_color = ACCENT;
    v.slider_trailing_fill = true;
    v.interact_cursor = Some(egui::CursorIcon::PointingHand);
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::new(1.0, ON_COLOR);
    let w = &mut v.widgets;
    for (state, fill, border) in [
        (&mut w.noninteractive, SURFACE, LINE),
        (&mut w.inactive, RAISED, BORDER),
        (&mut w.hovered, HOVER, MUTED),
        (&mut w.active, HOVER, ACCENT),
        (&mut w.open, HOVER, ACCENT),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0, border);
        state.fg_stroke = Stroke::new(1.5, TEXT);
        state.corner_radius = RADIUS;
        state.expansion = 0.0;
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contrast(a: Color32, b: Color32) -> f32 {
        let luminance = |c: Color32| {
            let rgba = egui::Rgba::from(c); // doğrusal ışık
            0.2126 * rgba.r() + 0.7152 * rgba.g() + 0.0722 * rgba.b()
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn text_meets_wcag_aa() {
        for ground in [BG, SURFACE, RAISED, HOVER] {
            assert!(contrast(TEXT, ground) >= 4.5 && contrast(MUTED, ground) >= 4.5, "{ground:?}");
        }
        for fill in [ACCENT, LIVE, RECORD, WARNING] {
            assert!(contrast(ON_COLOR, fill) >= 4.5, "{fill:?}");
        }
    }

    #[test]
    fn control_edges_and_signals_meet_non_text_contrast() {
        for mark in [BORDER, ACCENT, LIVE, RECORD, WARNING] {
            assert!(contrast(mark, SURFACE) >= 3.0, "{mark:?}");
        }
    }
}
