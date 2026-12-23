//! Özel çizilen denetimler. Hepsi klavyeyle odaklanır ve ekran okuyucuya kendini tanıtır.

use eframe::egui::{
    Align2, Color32, FontId, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, lerp, pos2, vec2,
};

use super::icons::{self, Icon};
use super::theme::{self, *};
use crate::engine::presets::Mode;

const FOCUS: Stroke = Stroke { width: 2.0, color: TEXT };

fn focus_ring(ui: &Ui, response: &Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(response.rect.expand(3.0), 11.0, FOCUS, StrokeKind::Middle);
    }
}

/// Fareyle tıklamadan sonra odağı bırakır: Boşluk ve 1–5 kısayolları hemen çalışsın.
fn release_pointer_focus(ui: &Ui, response: &Response) {
    if response.clicked() && ui.input(|i| i.pointer.any_released()) {
        response.surrender_focus();
    }
}

pub struct ButtonLook {
    pub fill: Color32,
    pub hover: Color32,
    pub text: Color32,
    pub icon: Color32,
    pub border: Color32,
}

impl ButtonLook {
    pub const PLAIN: ButtonLook = ButtonLook { fill: RAISED, hover: HOVER, text: TEXT, icon: TEXT, border: BORDER };

    pub const fn filled(color: Color32) -> Self {
        ButtonLook { fill: color, hover: color, text: ON_COLOR, icon: ON_COLOR, border: color }
    }
}

/// Simgeli düğme. `pressed` verilirse aç/kapa düğmesi olarak bildirilir.
pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    text: &str,
    size: eframe::egui::Vec2,
    font: FontId,
    look: &ButtonLook,
    pressed: Option<bool>,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| match pressed {
        Some(on) => WidgetInfo::selected(Role::Button, ui.is_enabled(), on, text),
        None => WidgetInfo::labeled(Role::Button, ui.is_enabled(), text),
    });
    let fill = if response.hovered() { look.hover } else { look.fill };
    let border = if response.hovered() { TEXT } else { look.border };
    ui.painter().rect(rect, RADIUS, fill, Stroke::new(1.0, border), StrokeKind::Inside);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), look.text);
    let icon_size = font.size * 1.25;
    let left = rect.center().x - (icon_size + 10.0 + galley.size().x) / 2.0;
    let icon_rect = Rect::from_center_size(pos2(left + icon_size / 2.0, rect.center().y), vec2(icon_size, icon_size));
    icons::paint(ui.painter(), icon_rect, icon, look.icon);
    ui.painter().galley(pos2(left + icon_size + 10.0, rect.center().y - galley.size().y / 2.0), galley, look.text);
    focus_ring(ui, &response);
    release_pointer_focus(ui, &response);
    response
}

/// Bir düğmenin metnine göre genişliği.
pub fn button_width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    ui.painter().layout_no_wrap(text.to_owned(), font.clone(), TEXT).size().x + font.size * 1.25 + 38.0
}

pub fn mode_card(ui: &mut Ui, mode: Mode, label: &str, shortcut: usize, selected: bool, width: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 84.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), selected, label));
    let look = match (selected, response.hovered()) {
        (true, _) => ButtonLook::filled(ACCENT),
        (false, true) => ButtonLook { fill: HOVER, ..ButtonLook::PLAIN },
        (false, false) => ButtonLook::PLAIN,
    };
    let painter = ui.painter();
    painter.rect(rect, RADIUS, look.fill, Stroke::new(1.0, look.border), StrokeKind::Inside);
    let icon_rect = Rect::from_center_size(rect.center_top() + vec2(0.0, 30.0), vec2(30.0, 30.0));
    icons::paint(painter, icon_rect, Icon::Mode(mode), look.icon);
    let font = if selected { theme::strong(14.0) } else { FontId::proportional(14.0) };
    painter.text(rect.center_bottom() - vec2(0.0, 18.0), Align2::CENTER_CENTER, label, font, look.text);
    focus_ring(ui, &response);
    release_pointer_focus(ui, &response);
    response.on_hover_text(format!("{label} ({shortcut})"))
}

/// Yatay seviye çubuğu, desibel ölçekli (-54…0 dB). Kırpılmaya yakın bölge kırmızıdır.
pub fn level_meter(ui: &mut Ui, label: &str, peak: f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    let level = meter_position(peak);
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::Meter, true, label);
        info.value = Some(f64::from((level * 100.0).round()));
        info
    });
    ui.painter().rect_filled(rect, 3.0, LINE);
    if level > 0.0 {
        let color = match level {
            l if l > 0.95 => RECORD,
            l if l > 0.85 => WARNING,
            _ => LIVE,
        };
        let filled = Rect::from_min_size(rect.min, vec2(rect.width() * level, rect.height()));
        ui.painter().rect_filled(filled, 3.0, color);
    }
}

fn meter_position(peak: f32) -> f32 {
    const FLOOR_DB: f32 = -54.0;
    if peak <= 0.0 { 0.0 } else { (1.0 - 20.0 * peak.log10() / FLOOR_DB).clamp(0.0, 1.0) }
}

/// Perde şeridi: konuşanın sesi ile dışarı giden sesin yerini aynı logaritmik ölçekte gösterir.
pub fn pitch_strip(ui: &mut Ui, you: &str, sent: &str, idle: &str, pitch: Option<(f32, f32)>) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
    let summary = pitch.map_or_else(|| idle.to_owned(), |(a, b)| format!("{you} {a:.0} Hz, {sent} {b:.0} Hz"));
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &summary));
    let painter = ui.painter();
    let axis_y = rect.center().y;
    let x_of = |hz: f32| {
        let t = ((hz / 50.0).log2() / (600.0f32 / 50.0).log2()).clamp(0.0, 1.0);
        lerp(rect.left() + 8.0..=rect.right() - 8.0, t)
    };
    painter.hline(rect.left()..=rect.right(), axis_y, Stroke::new(2.0, LINE));
    let Some((own, changed)) = pitch else {
        let text = painter.layout_no_wrap(idle.to_owned(), FontId::proportional(13.0), MUTED);
        let area = Rect::from_center_size(rect.center(), text.size() + vec2(20.0, 4.0));
        painter.rect_filled(area, 0.0, SURFACE);
        painter.galley(area.min + vec2(10.0, 2.0), text, MUTED);
        return;
    };
    for octave in [50.0, 100.0, 200.0, 400.0] {
        painter.vline(x_of(octave), axis_y - 4.0..=axis_y + 4.0, Stroke::new(1.0, BORDER));
    }
    let (own_x, changed_x) = (x_of(own), x_of(changed));
    painter.line_segment([pos2(own_x, axis_y), pos2(changed_x, axis_y)], Stroke::new(3.0, ACCENT));
    painter.circle(pos2(own_x, axis_y), 6.0, SURFACE, Stroke::new(2.5, TEXT));
    painter.circle_filled(pos2(changed_x, axis_y), 7.0, ACCENT);
    // Kendi sesi çizginin üstünde, giden ses altında: etiketler hiç çakışmaz.
    let label = |x: f32, y: f32, anchor: Align2, text: String, color: Color32| {
        let galley = painter.layout_no_wrap(text, FontId::proportional(13.0), color);
        let half = galley.size().x / 2.0;
        let x = x.clamp(rect.left() + half, rect.right() - half);
        painter.galley(anchor.anchor_size(pos2(x, y), galley.size()).min, galley, color);
    };
    label(own_x, axis_y - 10.0, Align2::CENTER_BOTTOM, format!("{you} {own:.0} Hz"), TEXT);
    label(changed_x, axis_y + 10.0, Align2::CENTER_TOP, format!("{sent} {changed:.0} Hz"), ACCENT);
}

#[cfg(test)]
mod tests {
    use super::meter_position;

    #[test]
    fn meter_is_logarithmic_and_bounded() {
        assert_eq!(meter_position(0.0), 0.0);
        assert_eq!(meter_position(2.0), 1.0);
        assert_eq!(meter_position(1.0), 1.0);
        assert!((meter_position(0.0447) - 0.5).abs() < 0.01); // -27 dB
    }
}
