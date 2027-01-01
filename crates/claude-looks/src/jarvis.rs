//! Jarvis: a small orb of light in the side panel that shows what Claude does, with a movement of its own for each.

use crate::{
    hologram::Life,
    theme,
    vector::{Drawing, on_circle},
};
use egui::{self, Color32, Pos2, RichText, Ui, pos2, vec2};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

/// The height it needs in the side panel.
pub const HEIGHT: f32 = 122.0;
/// How wide and high the orb is.
const SIZE: f32 = 116.0;
/// Pictures in a second while something moves.
const RATE: f32 = 30.0;
/// At rest a light goes round once in so many seconds, and takes so long for it.
pub const REST: f32 = 9.0;
const ROUND: f32 = 1.5;
/// The tail of that light, as a part of the way round.
const TAIL: f32 = 0.12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Idle,
    /// Only commands or agents in the background.
    Background,
    /// The request is sent, nothing came back yet.
    Waiting,
    Thinking,
    Writing,
    Reading,
    Editing,
    Running,
    Agents,
    /// Any other tool.
    Working,
    Compacting,
    Retrying,
    Asking,
    Limit,
    Offline,
}

impl Mood {
    pub const ALL: [Mood; 15] = [
        Mood::Idle,
        Mood::Background,
        Mood::Waiting,
        Mood::Thinking,
        Mood::Writing,
        Mood::Reading,
        Mood::Editing,
        Mood::Running,
        Mood::Agents,
        Mood::Working,
        Mood::Compacting,
        Mood::Retrying,
        Mood::Asking,
        Mood::Limit,
        Mood::Offline,
    ];

    pub fn of_tool(name: &str) -> Mood {
        match name {
            "Read" | "Grep" | "Glob" | "LS" | "WebFetch" | "WebSearch" | "ToolSearch" | "NotebookRead" => Mood::Reading,
            "Edit" | "MultiEdit" | "Write" | "NotebookEdit" => Mood::Editing,
            "Bash" | "PowerShell" | "BashOutput" | "Monitor" => Mood::Running,
            "Task" | "Agent" => Mood::Agents,
            _ => Mood::Working,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mood::Idle => "Ready",
            Mood::Background => "In the background",
            Mood::Waiting => "Waiting for Claude",
            Mood::Thinking => "Thinking",
            Mood::Writing => "Writing",
            Mood::Reading => "Reading",
            Mood::Editing => "Editing",
            Mood::Running => "Running a command",
            Mood::Agents => "Agents at work",
            Mood::Working => "Using a tool",
            Mood::Compacting => "Compacting",
            Mood::Retrying => "Trying again",
            Mood::Asking => "Waiting for you",
            Mood::Limit => "Usage limit",
            Mood::Offline => "Not running",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            Mood::Asking | Mood::Limit => theme::warn(),
            Mood::Retrying => theme::bad(),
            Mood::Offline => theme::dim(),
            _ => theme::accent(),
        }
    }
}

/// How big the eye is that waits for an answer.
const IRIS: f32 = 0.36;

/// How far that eye is open, 0 to 1, and how far it looks to the right, where the question is.
pub fn look(t: f32) -> (f32, f32) {
    let t = t % 5.0;
    // It blinks twice.
    let blink = [0.3, 0.75].map(|at| 1.0 - (t - at).abs() / 0.18).into_iter().fold(0.0, f32::max);
    let smooth = |from: f32| {
        let n = ((t - from) / 0.3).clamp(0.0, 1.0);
        n * n * (3.0 - 2.0 * n)
    };
    (1.0 - blink, 0.36 * (smooth(2.2) - smooth(3.7)))
}

/// Half the height between the lids.
fn lid(dx: f32, open: f32) -> f32 {
    0.68 * (1.0 - dx * dx).max(0.0) * open
}

/// The core, with its light around it.
pub fn core(d: &mut Drawing, middle: Pos2, size: f32, strength: f32, color: Color32) {
    d.glow(middle, size * 0.62, color, 0.5 * strength);
    d.disc(middle, size * 0.22, color.gamma_multiply(0.25 + 0.6 * strength));
    d.ring(middle, size * 0.27, size * 0.022, color.gamma_multiply(0.7 * strength));
    d.glow(middle, size * 0.2, Color32::WHITE, 0.75 * strength);
}

/// A light on its way round, with a tail of `long`. `from`: the tail does not reach behind this turn.
pub fn comet(d: &mut Drawing, at: (Pos2, f32, f32), head: f32, long: f32, from: f32, color: Color32) {
    let (middle, r, wide) = at;
    let (start, end) = ((head - long).max(from), head.min(from + 1.0));
    if end <= start {
        return;
    }
    let fade = |turn: f32| (1.0 - (head - turn) / long).clamp(0.0, 1.0).powf(1.6);
    d.halo(middle, r, wide * 4.5, (start, end), |turn| color.gamma_multiply(0.5 * fade(turn)));
    d.arc(middle, (r - wide / 2.0, r + wide / 2.0), (start, end), |turn| color.gamma_multiply(fade(turn)));
}

/// The outer ring at rest: a thin line, and marks as on a dial.
fn dial(d: &mut Drawing, middle: Pos2, size: f32, color: Color32) {
    d.ring(middle, size * 0.97, size * 0.02, color.gamma_multiply(0.55));
    for n in 0..48 {
        let (turn, long) = (n as f32 / 48.0, if n % 4 == 0 { 0.075 } else { 0.035 });
        let ends = (on_circle(middle, size * 0.93, turn), on_circle(middle, size * (0.93 - long), turn));
        let color = color.gamma_multiply(if n % 4 == 0 { 0.6 } else { 0.35 });
        d.line(ends, size * 0.016, (color, color));
    }
}

/// The picture at `t` seconds.
pub fn draw(mood: Mood, t: f32, orb: egui::Rect, pixels_per_point: f32) -> Drawing {
    let mut drawing = Drawing::new(pixels_per_point);
    let d = &mut drawing;
    // Within the place there is a little room for the light around it.
    let (m, size) = (orb.center(), orb.width() / 2.0 * 0.99);
    let (color, eye) = (mood.color(), if mood == Mood::Offline { mood.color() } else { theme::eye() });
    let lit = |strength: f32| color.gamma_multiply(strength);
    let wave = |speed: f32| 0.5 + 0.5 * (t * speed).sin();
    let part = |from: f32, to: f32| (size * from, size * to);
    let edge = (m, size * 0.95, size * 0.06);
    let thin = |d: &mut Drawing, strength: f32| d.ring(m, size * 0.97, size * 0.02, lit(strength));
    // What many have in common, at rest.
    let rest = |d: &mut Drawing| {
        dial(d, m, size, color);
        d.ring(m, size * 0.58, size * 0.05, lit(0.3));
        core(d, m, size, 0.85, eye);
    };
    match mood {
        Mood::Offline => {
            dial(d, m, size, lit(0.7));
            d.ring(m, size * 0.58, size * 0.05, lit(0.2));
            d.ring(m, size * 0.24, size * 0.03, lit(0.6));
            d.disc(m, size * 0.2, lit(0.25));
        }
        Mood::Idle => {
            rest(d);
            let round = (t % REST) / ROUND;
            if round < 1.0 + TAIL {
                comet(d, edge, round, TAIL, 0.0, color);
            }
        }
        // At rest, with one small moon.
        Mood::Background => {
            rest(d);
            let at = t * 0.2;
            comet(d, edge, at, 0.2, at - 1.0, color);
            let moon = on_circle(m, size * 0.93, at);
            d.glow(moon, size * 0.2, color, 0.6);
            d.disc(moon, size * 0.07, color);
        }
        // Three lights chase each other.
        Mood::Waiting => {
            thin(d, 0.35);
            d.ring(m, size * 0.58, size * 0.05, lit(0.3));
            for n in 0..3 {
                let at = t * 0.5 + n as f32 / 3.0;
                comet(d, edge, at, 0.22, at - 1.0, color);
            }
            core(d, m, size, 0.6 + 0.4 * wave(3.0), eye);
        }
        // Two broken rings turn against each other.
        Mood::Thinking => {
            d.ring(m, size * 0.95, size * 0.015, lit(0.25));
            d.ring(m, size * 0.58, size * 0.015, lit(0.25));
            for n in 0..5 {
                let from = (n as f32 + t * 0.7) / 5.0;
                d.arc(m, part(0.89, 1.0), (from, from + 0.62 / 5.0), |_| lit(0.9));
            }
            for n in 0..3 {
                let from = (n as f32 - t * 0.9) / 3.0;
                d.arc(m, part(0.52, 0.64), (from, from + 0.2), |_| lit(0.65));
            }
            core(d, m, size, 0.55 + 0.45 * wave(4.0), eye);
        }
        // The wave of a voice.
        Mood::Writing => {
            thin(d, 0.5);
            for n in -10..=10_i32 {
                let dx = n as f32 * 0.08;
                let x = dx * 12.5 + 12.0;
                let loud = ((x * 0.9 + t * 7.0).sin() * (x * 0.37 - t * 3.3).sin()).abs();
                let round = (0.86_f32.powi(2) - dx * dx).max(0.0).sqrt();
                let high = ((0.1 + 0.75 * loud) * (1.0 - dx * dx)).min(round);
                // Not behind the core.
                let hole = (0.32_f32.powi(2) - dx * dx).max(0.0).sqrt();
                for sign in [-1.0, 1.0] {
                    let at = |dy: f32| m + vec2(dx, sign * dy) * size;
                    if high > hole {
                        d.line((at(hole), at(high)), size * 0.036, (lit(0.95), lit(0.4)));
                    }
                }
            }
            core(d, m, size, 0.6 + 0.4 * wave(7.0), eye);
        }
        // A radar.
        Mood::Reading => {
            thin(d, 0.55);
            d.ring(m, size * 0.62, size * 0.012, lit(0.3));
            let at = t * 0.45;
            let fade = |turn: f32| (1.0 - (at - turn) / 0.32).clamp(0.0, 1.0);
            d.arc(m, part(0.27, 0.95), (at - 0.32, at), |turn| lit(0.55 * fade(turn).powf(1.5)));
            let color = lit(1.0);
            d.line((on_circle(m, size * 0.27, at), on_circle(m, size * 0.98, at)), size * 0.035, (color, color));
            core(d, m, size, 0.8, eye);
        }
        // A line goes down and leaves something new behind.
        Mood::Editing => {
            thin(d, 0.5);
            let line = (t * 0.55).fract() * 2.6 - 1.3;
            for n in -5..=5_i32 {
                let dy = n as f32 * 0.145;
                if dy > line {
                    break;
                }
                // Words of a text, as long as there is room beside the core.
                let half = (0.82_f32.powi(2) - dy * dy).max(0.0).sqrt();
                let hole = (0.36_f32.powi(2) - dy * dy).max(0.0).sqrt();
                let new = 0.45 + 0.5 * (1.0 - (line - dy) / 0.4).max(0.0);
                let (mut x, mut word) = (-half, (n + 5) as usize);
                while x < half {
                    let end = (x + [0.3, 0.16, 0.42, 0.22, 0.12][word % 5]).min(half);
                    for (from, to) in [(x, end.min(-hole)), (x.max(hole), end)] {
                        if to - from > 0.06 && (hole > 0.0 || from == x) {
                            let ends = (m + vec2(from, dy) * size, m + vec2(to, dy) * size);
                            d.line(ends, size * 0.045, (lit(new), lit(new)));
                        }
                    }
                    (x, word) = (end + 0.08, word + 1);
                }
            }
            core(d, m, size, 0.8, eye);
            let half = (1.0 - line * line).max(0.0).sqrt();
            if half > 0.05 {
                let ends = (m + vec2(-half, line) * size, m + vec2(half, line) * size);
                d.line_halo(ends, size * 0.34, lit(0.5));
                d.line(ends, size * 0.045, (color, color));
            }
        }
        // Rings go out from the core.
        Mood::Running => {
            for n in 0..3 {
                let r = ((t * 1.3).fract() + n as f32) / 2.0;
                let strength = ((r - 0.27) / 0.12).clamp(0.0, 1.0) * ((1.03 - r) / 0.2).clamp(0.0, 1.0);
                if strength > 0.0 {
                    d.halo(m, size * r, size * 0.3, (0.0, 1.0), |_| lit(0.4 * strength));
                    d.ring(m, size * r, size * 0.06, lit((1.0 - 0.4 * r) * strength));
                }
            }
            core(d, m, size, 1.0, eye);
        }
        // Small ones around the big one.
        Mood::Agents => {
            d.ring(m, size * 0.72, size * 0.02, lit(0.4));
            for n in 0..4 {
                let at = on_circle(m, size * 0.72, n as f32 / 4.0 + t * 0.16);
                d.glow(at, size * 0.34, color, 0.4);
                d.disc(at, size * 0.13, color);
                d.glow(at, size * 0.1, Color32::WHITE, 0.6);
            }
            core(d, m, size, 0.5 + 0.5 * wave(3.0), eye);
        }
        // A gear.
        Mood::Working => {
            d.arc(m, part(0.52, 0.74), (0.0, 1.0), |_| lit(0.45));
            d.ring(m, size * 0.74, size * 0.03, lit(0.8));
            for n in 0..8 {
                let from = (n as f32 + t * 0.8) / 8.0;
                d.arc(m, part(0.76, 0.98), (from, from + 0.0625), |_| lit(0.8));
            }
            core(d, m, size, 0.8, eye);
        }
        // Everything goes in.
        Mood::Compacting => {
            for n in 0..3 {
                let r = (n as f32 + 1.0 - (t * 1.1).fract()) / 2.0;
                let strength = ((r - 0.27) / 0.08).clamp(0.0, 1.0) * ((1.03 - r) / 0.12).clamp(0.0, 1.0);
                // Broken, and it turns as it goes in.
                for k in 0..12 {
                    let from = k as f32 / 12.0 + (1.0 - r) * 0.25;
                    if strength > 0.0 {
                        let wide = 0.05 + 0.04 * r;
                        let ring = part(r - wide / 2.0, r + wide / 2.0);
                        d.arc(m, ring, (from, from + 0.05), |_| lit((1.15 - 0.7 * r).min(1.0) * strength));
                    }
                }
            }
            core(d, m, size, 0.6 + 0.4 * wave(7.0), eye);
        }
        // A bad picture: other pieces are missing each time.
        Mood::Retrying => {
            let step = (t * 6.0) as u32;
            let noise = |n: u32| ((n * 73 + step * 28_300).wrapping_mul(2_654_435_769) >> 12) % 100;
            for n in 0..24 {
                let turns = (n as f32 / 24.0, (n as f32 + 0.86) / 24.0);
                for (k, r, wide, strength) in [(0, 0.95, 0.045, 0.55), (31, 0.58, 0.06, 0.4)] {
                    let (r, wide, strength) = match noise(n + k) {
                        0..30 => continue,
                        30..45 => (r - 0.05, 0.09, 1.0),
                        _ => (r, wide, strength),
                    };
                    d.arc(m, part(r - wide / 2.0, r + wide / 2.0), turns, |_| lit(strength));
                }
            }
            let (off, weak) = match noise(77) {
                0..25 => (-0.06, 0.45),
                25..50 => (0.06, 0.7),
                _ => (0.0, 0.85),
            };
            core(d, m + vec2(off * size, 0.0), size, weak, eye);
        }
        // An eye that looks at the owner, blinks, and glances at the question.
        Mood::Asking => {
            let (open, side) = look(t);
            let across = |from: f32, to: f32| (0..=48).map(move |n| from + (to - from) * n as f32 / 48.0);
            let lids = |dx: f32| lid(dx, open);
            let within = |middle: f32, r: f32| {
                // Closer together at the sides, where it is steep.
                across(0.0, std::f32::consts::PI).map(move |turn| {
                    let dx = middle - r * turn.cos();
                    let half = (r * r - (dx - middle).powi(2)).max(0.0).sqrt().min(lids(dx)) * size;
                    (m.x + dx * size, m.y - half, m.y + half)
                })
            };
            d.between(within(0.0, 1.0), lit(0.1));
            d.between(within(side, IRIS), eye.gamma_multiply(0.55));
            d.between(within(side, IRIS * 0.78), eye.gamma_multiply(0.6));
            d.between(within(side, 0.14), eye.lerp_to_gamma(Color32::WHITE, 0.8));
            for sign in [-1.0, 1.0] {
                let line = |dx: f32| m + vec2(dx, sign * lids(dx)) * size;
                let lid: Vec<Pos2> = across(-1.0, 1.0).map(line).collect();
                d.curve(&lid, size * 0.055, color);
            }
        }
        // A clock.
        Mood::Limit => {
            let at = t / 12.0;
            dial(d, m, size, lit(0.8));
            d.arc(m, part(0.92, 1.0), (0.0, at.fract()), |_| lit(0.85));
            d.arc(m, part(0.27, 0.7), (at - 0.06, at), |turn| lit(0.4 * (1.0 - (at - turn) / 0.06).clamp(0.0, 1.0)));
            let hand = (on_circle(m, size * 0.27, at), on_circle(m, size * 0.76, at));
            d.line(hand, size * 0.05, (color, color));
            core(d, m, size, 0.8, eye);
        }
    }
    drawing
}

/// `--demo`: every state for some seconds, and which one of them it is. `None`: it is over.
pub fn demo(since: Duration) -> Option<(Mood, usize)> {
    let n = (since.as_secs() / 4) as usize;
    Mood::ALL.get(n).map(|mood| (*mood, n + 1))
}

/// When the picture changes next. `None`: never by itself.
pub fn pause(mood: Mood, t: f32) -> Option<Duration> {
    let seconds = match mood {
        Mood::Offline => return None,
        Mood::Idle if t % REST > ROUND * (1.0 + TAIL) => REST - t % REST,
        _ => 1.0 / RATE,
    };
    Some(Duration::from_secs_f32(seconds.max(0.01)))
}

/// The orb, and beside it the state and `more`: how long already, or what about. `light`: how bright, 0 to 1.
/// Gives the place of the orb.
pub fn show(ui: &mut Ui, mood: Mood, more: &str, light: f32) -> egui::Rect {
    // `t` starts again after some hours, before its steps get coarse.
    let t = ui.input(|i| i.time % 7200.0) as f32;
    // At rest behind other windows it need not move at all.
    let focused = ui.input(|i| i.focused);
    // In 3D his rings always turn, at rest only slowly.
    let turns = mood == Mood::Idle && !theme::night() && !theme::flat();
    let pause = if turns { Some(Duration::from_millis(50)) } else { pause(mood, t) };
    if let Some(pause) = pause.filter(|_| mood != Mood::Idle || focused) {
        // Half as often there, for whatever is in front.
        ui.ctx().request_repaint_after(if focused { pause } else { pause * 2 });
    }
    let all = ui.available_rect_before_wrap();
    ui.expand_to_include_rect(all);
    let orb = egui::Rect::from_min_size(pos2(all.left(), all.center().y - SIZE / 2.0), egui::Vec2::splat(SIZE));
    if light > 0.0 {
        let pixels = ui.ctx().pixels_per_point();
        let mut mesh = if theme::night() {
            // One for each window.
            let id = egui::Id::unique(("cyber", ui.ctx().viewport_id()));
            let life = ui.data_mut(|d| d.get_temp_mut_or_default::<Arc<Mutex<crate::face::Life>>>(id).clone());
            let mut life = life.lock().unwrap_or_else(|e| e.into_inner());
            let mesh = life.draw(mood, t, orb, pixels).mesh;
            if life.moves() {
                ui.ctx().request_repaint_after(Duration::from_secs_f32(if focused { 0.5 } else { 1.0 } / RATE));
            }
            mesh
        } else if theme::flat() {
            draw(mood, t, orb, pixels).mesh
        } else {
            // One for each window.
            let id = egui::Id::unique(("jarvis", ui.ctx().viewport_id()));
            let life = ui.data_mut(|d| d.get_temp_mut_or_default::<Arc<Mutex<Life>>>(id).clone());
            let mut life = life.lock().unwrap_or_else(|e| e.into_inner());
            let mesh = life.draw(mood, t, orb, pixels).mesh;
            // Also on the way to a state in which nothing moves.
            if life.moves() {
                ui.ctx().request_repaint_after(Duration::from_secs_f32(if focused { 0.5 } else { 1.0 } / RATE));
            }
            mesh
        };
        for v in &mut mesh.vertices {
            v.color = v.color.gamma_multiply(light);
        }
        ui.painter().add(mesh);
    }
    words(ui, mood, more, light, orb, all);
    orb
}

/// The state and `more`, beside the picture `orb`.
pub fn words(ui: &mut Ui, mood: Mood, more: &str, light: f32, orb: egui::Rect, all: egui::Rect) {
    let beside = orb.right() + 12.0;
    let text = egui::Rect::from_min_max(egui::pos2(beside, all.center().y - 26.0), all.max);
    ui.scope_builder(egui::UiBuilder::new().max_rect(text), |ui| {
        ui.multiply_opacity(light);
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.set_max_width((all.right() - beside).max(20.0));
        // Smaller where the longest word has no room: it would break inside.
        let font = egui::TextStyle::Body.resolve(ui.style());
        let wide = |word: &str| ui.painter().layout_no_wrap(word.into(), font.clone(), mood.color()).size().x;
        let longest = mood.name().split(' ').map(wide).fold(1.0, f32::max);
        let size = font.size * (ui.available_width() / longest * 0.98).clamp(0.6, 1.0);
        ui.label(RichText::new(mood.name()).color(mood.color()).size(size));
        if !more.is_empty() {
            ui.add(egui::Label::new(RichText::new(more).small().color(theme::dim())).truncate()).on_hover_text(more);
        }
    });
}
