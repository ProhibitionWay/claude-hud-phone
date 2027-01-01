//! The looks of Claude HUD, for the desktop and the phone.

pub mod boxes;
pub mod clawd;
pub mod face;
pub mod hologram;
pub mod icon;
pub mod jarvis;
pub mod season;
pub mod solid;
pub mod theme;
pub mod vector;

use egui::{Color32, Mesh, Rect, Vec2};
use theme::Look;

/// A character that `clawd` shows beside itself: its middle and its colour.
pub type Sign = (egui::Pos2, &'static str, Color32);

/// Who shows what Claude does, in this look, at `t` seconds and in a square of this size. For what draws without egui.
/// `life`: the one of the last picture, for Jarvis in 3D.
pub fn figure(
    life: Option<&mut hologram::Life>,
    look: Look,
    mood: jarvis::Mood,
    t: f32,
    size: f32,
    pixels_per_point: f32,
) -> (Mesh, Vec<Sign>) {
    theme::set(look);
    let place = Rect::from_min_size(egui::Pos2::ZERO, Vec2::splat(size));
    match look {
        Look::Jarvis if theme::flat() => (jarvis::draw(mood, t, place, pixels_per_point).mesh, Vec::new()),
        Look::Jarvis => {
            let drawing = match life {
                Some(life) => life.draw(mood, t, place, pixels_per_point),
                None => hologram::draw(mood, t, place, pixels_per_point),
            };
            (drawing.mesh, Vec::new())
        }
        Look::Night => (face::draw(mood, t, place, pixels_per_point).mesh, Vec::new()),
        Look::Terminal => clawd::picture(mood, t, place, pixels_per_point),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_look_draws_every_state_and_moves() {
        for (look, _, _) in Look::ALL {
            for mood in jarvis::Mood::ALL {
                let points = |t| figure(None, look, mood, t, 116.0, 3.0);
                let (mesh, _) = points(1.0);
                assert!(!mesh.vertices.is_empty() && mesh.is_valid(), "{look:?} {mood:?}");
                assert!(mesh.vertices.len() < 65_536, "one part is enough for the phone");
                // At rest and off, little or nothing moves.
                if !matches!(mood, jarvis::Mood::Idle | jarvis::Mood::Offline) {
                    let moves = (1..12).any(|n| points(1.0 + n as f32 * 0.3) != points(1.0));
                    assert!(moves, "{look:?} {mood:?}");
                }
            }
        }
    }
}
