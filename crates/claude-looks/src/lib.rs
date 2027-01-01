//! The looks of Claude HUD, for the desktop and the phone.

pub mod boxes;
pub mod clawd;
pub mod face;
pub mod hologram;
pub mod icon;
pub mod jarvis;
pub mod netrunner;
pub mod season;
pub mod solid;
mod states;
pub mod theme;
pub mod vector;

use egui::{Color32, Mesh, Rect, Vec2};
use theme::Look;

/// A character that `clawd` shows beside itself: its middle and its colour.
pub type Sign = (egui::Pos2, &'static str, Color32);

/// Who shows what Claude does, in this look, at `t` seconds and in a square of this size. For what draws without egui.
/// `life`: the one of the last picture, for Jarvis in 3D.
pub fn figure(
    life: Option<&mut Lives>,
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
                Some(life) => life.jarvis.draw(mood, t, place, pixels_per_point),
                None => hologram::draw(mood, t, place, pixels_per_point),
            };
            (drawing.mesh, Vec::new())
        }
        Look::Night => {
            let drawing = match life {
                Some(life) => life.face.draw(mood, t, place, pixels_per_point),
                None => face::draw(mood, t, place, pixels_per_point),
            };
            (drawing.mesh, Vec::new())
        }
        Look::Terminal => match life {
            Some(life) => life.clawd.picture(mood, t, place, pixels_per_point),
            None => clawd::picture(mood, t, place, pixels_per_point),
        },
    }
}

/// What the figures keep from picture to picture, so that they go over from one state into the next.
#[derive(Default)]
pub struct Lives {
    jarvis: hologram::Life,
    face: face::Life,
    clawd: clawd::Life,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cyber_and_clawd_go_over_from_one_state_into_the_next() {
        use jarvis::Mood;
        for look in [Look::Night, Look::Terminal] {
            for (from, to) in [(Mood::Idle, Mood::Agents), (Mood::Offline, Mood::Asking), (Mood::Writing, Mood::Limit)]
            {
                let mut lives = Lives::default();
                let mut kept = |mood, t| figure(Some(&mut lives), look, mood, t, 116.0, 3.0).0;
                let before = kept(from, 1.0);
                // At the moment of the change it is still as it was: nothing jumps.
                assert!(kept(to, 1.0) == before, "{look:?} {from:?} to {to:?}");
                // Half the way it is neither, and then it has arrived.
                let half = (1..=6).map(|n| kept(to, 1.0 + n as f32 * 0.05)).last().unwrap();
                assert!(half != figure(None, look, from, 1.3, 116.0, 3.0).0, "{look:?} {to:?}");
                assert!(half != figure(None, look, to, 1.3, 116.0, 3.0).0, "{look:?} {to:?}");
                let there = (7..=20).map(|n| kept(to, 1.0 + n as f32 * 0.05)).last().unwrap();
                assert!(half != there);
                if look == Look::Terminal {
                    assert!(there == figure(None, look, to, 2.0, 116.0, 3.0).0, "{to:?}");
                }
            }
        }
    }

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
