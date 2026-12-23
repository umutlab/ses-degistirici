//! 24×24 ızgarada çizgi simgeler. Dosya yüklenmez; her boyutta keskin kalır.

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, epaint::PathStroke, pos2};

use crate::engine::presets::Mode;

#[derive(Clone, Copy)]
pub enum Icon {
    Power,
    Microphone,
    Speaker,
    Headphones,
    Folder,
    Warning,
    Check,
    Stop,
    Record,
    Close,
    Mode(Mode),
}

pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let scale = rect.width() / 24.0;
    let at = |x: f32, y: f32| rect.min + (pos2(x, y) - Pos2::ZERO) * scale;
    let stroke = Stroke::new(2.0 * scale, color);
    let line = |points: &[(f32, f32)]| {
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| at(x, y)).collect();
        // Yuvarlak uçlar
        for end in [points.first(), points.last()].into_iter().flatten() {
            painter.circle_filled(*end, scale, color);
        }
        painter.add(Shape::line(points, PathStroke::from(stroke)));
    };
    let arc = |cx: f32, cy: f32, r: f32, from: f32, to: f32| {
        let points: Vec<(f32, f32)> = (0..=24)
            .map(|i| (from + (to - from) * i as f32 / 24.0).to_radians())
            .map(|a| (cx + r * a.cos(), cy + r * a.sin()))
            .collect();
        line(&points);
    };
    // Ses dalgası: `height` genlik, `cycles` sıklık. Kalın ses geniş, ince ses sık dalgadır.
    let wave = |cycles: f32, height: f32| {
        let points: Vec<(f32, f32)> = (0..=48)
            .map(|i| i as f32 / 48.0)
            .map(|t| (2.5 + 19.0 * t, 12.0 - height * (t * cycles * std::f32::consts::TAU).sin()))
            .collect();
        line(&points);
    };
    match icon {
        Icon::Power => {
            line(&[(12.0, 3.0), (12.0, 12.0)]);
            arc(12.0, 13.0, 8.0, -50.0, 230.0);
        }
        Icon::Microphone => {
            painter.rect_stroke(
                Rect::from_min_max(at(9.0, 2.5), at(15.0, 14.0)),
                3.0 * scale,
                stroke,
                eframe::egui::StrokeKind::Middle,
            );
            arc(12.0, 11.0, 7.0, 0.0, 180.0);
            line(&[(12.0, 18.0), (12.0, 21.5)]);
        }
        Icon::Speaker => {
            line(&[(3.0, 9.0), (7.0, 9.0), (12.0, 4.5), (12.0, 19.5), (7.0, 15.0), (3.0, 15.0), (3.0, 9.0)]);
            arc(12.0, 12.0, 4.5, -45.0, 45.0);
            arc(12.0, 12.0, 8.5, -45.0, 45.0);
        }
        Icon::Headphones => {
            arc(12.0, 13.0, 9.0, 180.0, 360.0);
            line(&[(3.0, 13.0), (3.0, 19.0), (7.0, 19.0), (7.0, 14.0), (3.0, 14.0)]);
            line(&[(21.0, 13.0), (21.0, 19.0), (17.0, 19.0), (17.0, 14.0), (21.0, 14.0)]);
        }
        Icon::Folder => {
            line(&[(3.0, 19.0), (3.0, 5.0), (9.0, 5.0), (11.5, 8.0), (21.0, 8.0), (21.0, 19.0), (3.0, 19.0)]);
        }
        Icon::Warning => {
            line(&[(12.0, 3.5), (22.0, 20.5), (2.0, 20.5), (12.0, 3.5)]);
            line(&[(12.0, 9.5), (12.0, 14.0)]);
            painter.circle_filled(at(12.0, 17.3), 1.3 * scale, color);
        }
        Icon::Check => line(&[(4.0, 12.5), (9.5, 18.0), (20.0, 6.5)]),
        Icon::Close => {
            line(&[(6.0, 6.0), (18.0, 18.0)]);
            line(&[(18.0, 6.0), (6.0, 18.0)]);
        }
        Icon::Stop => {
            painter.rect_filled(Rect::from_min_max(at(5.0, 5.0), at(19.0, 19.0)), 2.0 * scale, color);
        }
        Icon::Record => {
            painter.circle_filled(at(12.0, 12.0), 7.0 * scale, color);
        }
        Icon::Mode(Mode::Man) => wave(1.0, 7.5),
        Icon::Mode(Mode::Deep) => wave(1.5, 6.0),
        Icon::Mode(Mode::Thin) => wave(2.5, 5.0),
        Icon::Mode(Mode::Girl) => wave(3.5, 6.0),
        Icon::Mode(Mode::Off) => {
            arc(12.0, 12.0, 8.5, 0.0, 360.0);
            line(&[(6.0, 6.0), (18.0, 18.0)]);
        }
    }
}
