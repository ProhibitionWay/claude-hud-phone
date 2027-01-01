//! Clawd, the mascot of Claude Code, for the look "Claude terminal": at the start in place of the ring, and in the side panel in
//! place of Jarvis. There each state has a movement of its own; at rest Clawd watches the mouse, and hunts it when it comes near.

use crate::{
    Sign,
    boxes::{Solid, View},
    jarvis::{self, Mood},
    season::{self, noise},
    states::States,
    theme,
};
use egui::{Align2, Color32, FontId, Mesh, Painter, Pos2, Rect, Ui, Vec2, pos2, vec2};
use std::{
    f32::consts::TAU,
    sync::{Arc, Mutex},
    time::Duration,
};

/// As Claude 2.1.357 draws it. Each character is two pixels wide and two high, and a pixel is twice as high as wide.
/// `blocks` is the same shape, taken apart to move.
pub const DRAWN: [&str; 3] = [" ▐▛███▛█ ", "▝▜██████▀", " ▝▝   ▝▝ "];

/// The place in the side panel, and the width of one pixel in it.
const PLACE: Vec2 = vec2(112.0, 114.0);
const UNIT: f32 = 4.0;
/// From the middle of the place down to the feet, in pixels.
const FEET: f32 = 8.0;
/// Pictures in a second while something moves.
const RATE: f32 = 15.0;
/// Those of Claude itself while it thinks.
const STAR: [&str; 6] = ["·", "✢", "✳", "✶", "✻", "✽"];

/// How Clawd stands. All in pixels, from the middle between the feet to the right and down.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pose {
    at: Vec2,
    /// Where the eyes look.
    eyes: Vec2,
    shut: bool,
    /// How far each arm is up, left and right.
    arms: [f32; 2],
    /// How far each foot is up, 0 to 1.
    feet: [f32; 4],
    /// How high the body is, 1 as usual.
    high: f32,
}

const STILL: Pose = Pose { at: Vec2::ZERO, eyes: Vec2::ZERO, shut: false, arms: [0.0; 2], feet: [0.0; 4], high: 1.0 };

impl Pose {
    /// `t` in steps.
    fn walk(mut self, t: f32) -> Pose {
        let up = |n: f32| (t * TAU + n).sin().max(0.0);
        self.feet = [up(0.0), up(TAU / 2.0), up(0.0), up(TAU / 2.0)];
        self.at.y -= 0.5 * (t * TAU).sin().abs();
        self
    }

    fn jump(mut self, high: f32) -> Pose {
        self.at.y -= high;
        self.feet = [if high > 0.3 { 0.5 } else { 0.0 }; 4];
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Part {
    Body,
    Arm,
    /// From left to right.
    Foot(usize),
    Eye,
}

fn blocks(p: &Pose) -> Vec<(Rect, Part)> {
    let block =
        |x: f32, y: f32, w: f32, h: f32, part| (Rect::from_min_size(p.at.to_pos2() + vec2(x, y), vec2(w, h)), part);
    let tall = 8.0 * p.high;
    let up = |share: f32| -2.0 - tall * share;
    let mut all = vec![
        block(-6.5, up(1.0), 13.0, tall, Part::Body),
        block(-8.5, up(0.5) - p.arms[0], 2.0, 2.0 * p.high, Part::Arm),
        block(6.5, up(0.5) - p.arms[1], 2.0, 2.0 * p.high, Part::Arm),
    ];
    for (n, (x, up)) in [-6.5, -4.5, 3.5, 5.5].into_iter().zip(p.feet).enumerate() {
        if up < 1.0 {
            all.push(block(x, -2.0, 1.0, 2.0 * (1.0 - up), Part::Foot(n)));
        }
    }
    let (x, y) = (p.eyes.x.clamp(-1.5, 1.5), p.eyes.y.clamp(-1.0, 1.5));
    for eye in [-4.5, 3.5] {
        let (y, high) = if p.shut { (up(0.75) + 1.0, 0.5) } else { (up(0.75) + y, 2.0 * p.high) };
        all.push(block(eye + x, y, 1.0, high, Part::Eye));
    }
    all
}

/// Draws with the feet at `feet`, on whole pixels of the screen, so that no line shows between the parts.
fn draw(paint: &Painter, feet: Pos2, unit: f32, pose: &Pose, light: f32) {
    for (r, part) in blocks(pose) {
        let color = if part == Part::Eye { theme::deep() } else { theme::accent() };
        fill(paint, feet, unit, r, color.gamma_multiply(light));
    }
}

fn fill(paint: &Painter, feet: Pos2, unit: f32, r: Rect, color: Color32) {
    paint.rect_filled(placed(feet, unit, r, paint.ctx().pixels_per_point()), 0.0, color);
}

/// On whole pixels of the screen.
fn placed(feet: Pos2, unit: f32, r: Rect, pixel: f32) -> Rect {
    let on = |p: Pos2| {
        let p = feet + p.to_vec2() * unit;
        pos2((p.x * pixel).round() / pixel, (p.y * pixel).round() / pixel)
    };
    Rect::from_min_max(on(r.min), on(r.max))
}

/// How far one sees Clawd from the side and from above in 3D, in parts of a whole turn.
pub const SIDE: f32 = -0.083;
pub const ABOVE: f32 = 0.045;
/// Seen from there it needs a little more room.
const LESS: f32 = 0.94;
/// Asleep it is darker.
const ASLEEP: f32 = 0.6;

/// The same blocks with a depth. `small`: how big it is, and `at` where its feet are.
fn body(all: &mut Vec<Solid>, pose: &Pose, (at, small): ([f32; 3], f32), light: f32) {
    for (r, part) in blocks(pose) {
        let (back, front) = match part {
            Part::Body => (-3.25, 3.25),
            Part::Arm => (-0.6, 1.6),
            // The outer ones are in front, so that it walks as an animal with four feet does.
            Part::Foot(0 | 3) => (1.6, 2.8),
            Part::Foot(_) => (-2.8, -1.6),
            Part::Eye => (3.25, 3.6),
        };
        let color = if part == Part::Eye { theme::deep() } else { theme::deep().lerp_to_gamma(theme::accent(), light) };
        let place = |v: [f32; 3]| std::array::from_fn(|k| at[k] + small * v[k]);
        all.push(Solid { min: place([r.min.x, -r.max.y, back]), max: place([r.max.x, -r.min.y, front]), color });
    }
}

/// How deep a thing is, and where: in the hand, on the floor in front, or on the thing before it.
fn with_depth(all: &[Solid], r: Rect, mood: Mood) -> (f32, f32) {
    let on = all.iter().rev().find(|s| {
        let under = Rect::from_min_max(pos2(s.min[0], -s.max[1]), pos2(s.max[0], -s.min[1]));
        under.shrink(0.01).intersects(r.shrink(0.01))
    });
    if let Some(on) = on {
        return (on.max[2], on.max[2] + 0.3);
    }
    let (least, most) = (r.width().min(r.height()), r.width().max(r.height()));
    match mood {
        // What presses is as deep as what it presses.
        Mood::Compacting => {
            if r.width() > 4.0 {
                (-3.6, 3.6)
            } else {
                (-1.0, 1.0)
            }
        }
        // The floor is in front of the feet.
        _ if r.min.y > -1.5 => (3.7, 3.7 + if most > 4.0 { 3.0 } else { least.clamp(1.0, 3.0) }),
        // A page is thin.
        _ if least > 4.0 => (2.4, 3.0),
        _ => (2.7 - least.min(3.0) / 2.0, 2.7 + least.min(3.0) / 2.0),
    }
}

/// A thing, the state it belongs to, and how big it is: less than 1 while it comes or goes.
type Held = (Thing, Mood, f32);

fn held(mood: Mood, things: &[Thing]) -> Vec<Held> {
    things.iter().map(|t| (*t, mood, 1.0)).collect()
}

/// Clawd in 3D and all that belongs to it. What is written is given back. `awake`: 1, less asleep.
fn solid(
    mesh: &mut Mesh,
    (feet, unit, pixel): (Pos2, f32, f32),
    pose: &Pose,
    things: &[Held],
    (awake, light): (f32, f32),
) -> Vec<Sign> {
    let view = View::new(feet, unit * LESS, (SIDE, ABOVE));
    let (mut all, mut own, mut signs) = (Vec::new(), Vec::new(), Vec::new());
    // Each state's blocks as if they were whole: how deep one is comes from those under it.
    let mut whole: Vec<(Mood, Vec<Solid>)> = Vec::new();
    body(&mut all, pose, ([0.0; 3], 1.0), awake);
    for &(thing, mood, size) in things {
        match thing {
            Thing::Block(r, tone) => {
                if whole.last().is_none_or(|w| w.0 != mood) {
                    whole.push((mood, Vec::new()));
                }
                let mine = &mut whole.last_mut().expect("just made").1;
                let (back, front) = with_depth(mine, r, mood);
                let full =
                    Solid { min: [r.min.x, -r.max.y, back], max: [r.max.x, -r.min.y, front], color: tone.color() };
                mine.push(full);
                // It grows from its middle, and shrinks into it.
                let mid: [f32; 3] = std::array::from_fn(|k| (full.min[k] + full.max[k]) / 2.0);
                let near = |v: [f32; 3]| std::array::from_fn(|k| mid[k] + (v[k] - mid[k]) * size);
                own.push(Solid { min: near(full.min), max: near(full.max), color: full.color });
            }
            // In front of the big one.
            Thing::Small(p) => {
                body(&mut all, &Pose { at: Vec2::ZERO, ..p }, ([p.at.x, 2.8 - p.at.y, 4.7], SMALL * size), 1.0);
            }
            // Some of them behind each other, the last one bright.
            Thing::Sign(at, text, tone) => signs.extend((0..4).rev().map(|n| {
                let color = theme::deep().lerp_to_gamma(tone.color(), if n == 0 { 1.0 } else { 0.5 });
                (view.see([at.x, -at.y, 2.7 - 0.4 * n as f32]), text, color.gamma_multiply(size))
            })),
        }
    }
    all.extend(own);
    view.draw(mesh, &all, 1.0 / pixel, light);
    signs
}

impl Pose {
    /// On the way from this one to `to`, `s` of it gone.
    fn mixed(self, to: Pose, s: f32) -> Pose {
        let mix = |a: f32, b: f32| a + (b - a) * s;
        Pose {
            at: self.at + (to.at - self.at) * s,
            eyes: self.eyes + (to.eyes - self.eyes) * s,
            shut: if s > 0.5 { to.shut } else { self.shut },
            arms: std::array::from_fn(|k| mix(self.arms[k], to.arms[k])),
            feet: std::array::from_fn(|k| mix(self.feet[k], to.feet[k])),
            high: mix(self.high, to.high),
        }
    }
}

/// Clawd from picture to picture: in 3D it moves over from one state into the next, and what belongs to the old one shrinks
/// away before the new one's things grow. Flat it changes at once.
#[derive(Default)]
pub struct Life {
    states: States,
}

impl Life {
    /// Is it still on its way from one state to another?
    pub fn moves(&self) -> bool {
        !theme::flat_clawd() && self.states.moves()
    }

    /// How it stands at `t` by now, with what, and how awake it is. `eyes`: where it looks at rest.
    fn scene(&self, t: f32, eyes: Option<Vec2>) -> Option<(Pose, Vec<Held>, f32)> {
        let shares: Vec<_> = self.states.shares().collect();
        // The things of a state go in the first half of the way out of it, and come in the second half of the way in.
        let half = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let (mut pose, mut awake, mut things) = (None::<Pose>, 1.0, Vec::new());
        for (n, &(mood, share)) in shares.iter().enumerate() {
            let (mut now, mine) = scene(mood, t);
            if mood == Mood::Idle && game(t).is_none() {
                now.eyes = eyes.unwrap_or(now.eyes);
            }
            let light = if mood == Mood::Offline { ASLEEP } else { 1.0 };
            awake = if n == 0 { light } else { awake + (light - awake) * share };
            pose = Some(pose.map_or(now, |p| p.mixed(now, share)));
            let come = if n == 0 { 1.0 } else { half(2.0 * share - 1.0) };
            let size = shares[n + 1..].iter().fold(come, |size, next| size * (1.0 - half(2.0 * next.1)));
            if size > 0.0 {
                things.extend(mine.into_iter().map(|thing| (thing, mood, size)));
            }
        }
        pose.map(|p| (p, things, awake))
    }

    /// The next picture for the phone app, as `picture` gives it.
    pub fn picture(&mut self, mood: Mood, t: f32, place: Rect, pixels_per_point: f32) -> (Mesh, Vec<Sign>) {
        self.states.go(mood, t);
        match self.scene(t, None) {
            Some((pose, things, awake)) if !theme::flat_clawd() => {
                let unit = place.width() / PLACE.y * UNIT;
                let feet = place.center() + vec2(0.0, FEET * unit);
                let mut mesh = Mesh::default();
                let signs = solid(&mut mesh, (feet, unit, pixels_per_point), &pose, &things, (awake, 1.0));
                (mesh, signs)
            }
            _ => picture(mood, t, place, pixels_per_point),
        }
    }
}

/// Clawd in 3D on the screen.
fn show_solid(paint: &Painter, feet: Pos2, unit: f32, pose: &Pose, things: &[Held], light: (f32, f32)) {
    let mut mesh = Mesh::default();
    let signs = solid(&mut mesh, (feet, unit, paint.ctx().pixels_per_point()), pose, things, light);
    paint.add(mesh);
    for (at, text, color) in signs {
        paint.text(at, Align2::CENTER_CENTER, text, FontId::monospace(17.0), color);
    }
}

/// Clawd on screen with all that belongs to it, in 3D or flat.
fn stand(paint: &Painter, feet: Pos2, unit: f32, mood: Mood, (pose, things): (&Pose, &[Thing]), light: f32) {
    if !theme::flat_clawd() {
        let awake = if mood == Mood::Offline { ASLEEP } else { 1.0 };
        show_solid(paint, feet, unit, pose, &held(mood, things), (awake, light));
        return;
    }
    draw(paint, feet, unit, pose, if mood == Mood::Offline { ASLEEP * light } else { light });
    for thing in things {
        match thing {
            Thing::Block(r, tone) => fill(paint, feet, unit, *r, tone.color()),
            Thing::Sign(at, text, tone) => {
                paint.text(feet + *at * unit, Align2::CENTER_CENTER, text, FontId::monospace(17.0), tone.color());
            }
            Thing::Small(pose) => {
                let at = feet + pose.at * unit;
                draw(paint, at, unit * SMALL, &Pose { at: Vec2::ZERO, ..*pose }, 1.0);
            }
        }
    }
}

/// How Clawd stands at `t` when nobody plays with it, and with what.
fn scene(mood: Mood, t: f32) -> (Pose, Vec<Thing>) {
    match game(t) {
        Some((game, since)) if mood == Mood::Idle => play(game, since),
        _ => act(mood, t),
    }
}

/// The picture for the phone app, where there is no mouse to hunt. The signs are drawn by who calls.
pub fn picture(mood: Mood, t: f32, place: Rect, pixels_per_point: f32) -> (Mesh, Vec<Sign>) {
    let unit = place.width() / PLACE.y * UNIT;
    let feet = place.center() + vec2(0.0, FEET * unit);
    let (mut mesh, mut signs) = (Mesh::default(), Vec::new());
    let (pose, things) = scene(mood, t);
    if !theme::flat_clawd() {
        let awake = if mood == Mood::Offline { ASLEEP } else { 1.0 };
        signs = solid(&mut mesh, (feet, unit, pixels_per_point), &pose, &held(mood, &things), (awake, 1.0));
        return (mesh, signs);
    }
    let mut stand = |feet: Pos2, unit: f32, pose: &Pose, light: f32| {
        for (r, part) in blocks(pose) {
            let color = if part == Part::Eye { theme::deep() } else { theme::accent() };
            mesh.add_colored_rect(placed(feet, unit, r, pixels_per_point), color.gamma_multiply(light));
        }
    };
    stand(feet, unit, &pose, if mood == Mood::Offline { ASLEEP } else { 1.0 });
    for thing in &things {
        if let Thing::Small(pose) = thing {
            stand(feet + pose.at * unit, unit * SMALL, &Pose { at: Vec2::ZERO, ..*pose }, 1.0);
        }
    }
    for thing in things {
        match thing {
            Thing::Block(r, tone) => mesh.add_colored_rect(placed(feet, unit, r, pixels_per_point), tone.color()),
            Thing::Sign(at, text, tone) => signs.push((feet + at * unit, text, tone.color())),
            Thing::Small(_) => {}
        }
    }
    (mesh, signs)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tone {
    Body,
    Text,
    Dim,
    Warn,
    Bad,
    Good,
}

impl Tone {
    fn color(self) -> Color32 {
        match self {
            Tone::Body => theme::accent(),
            Tone::Text => theme::text(),
            Tone::Dim => theme::dim(),
            Tone::Warn => theme::warn(),
            Tone::Bad => theme::bad(),
            Tone::Good => theme::good(),
        }
    }
}

/// What Clawd has to do with, in the same pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Thing {
    Block(Rect, Tone),
    Sign(Vec2, &'static str, Tone),
    /// A small Clawd.
    Small(Pose),
}

/// How small, beside the big one.
const SMALL: f32 = 0.42;

fn block(x: f32, y: f32, w: f32, h: f32, tone: Tone) -> Thing {
    Thing::Block(Rect::from_min_size(pos2(x, y), vec2(w, h)), tone)
}

/// The pose in a state at `t` seconds, and all that belongs to it.
fn act(mood: Mood, t: f32) -> (Pose, Vec<Thing>) {
    let mut p = STILL;
    let mut things = Vec::new();
    let wave = |speed: f32| (t * speed).sin();
    let sign = |x: f32, y: f32, text, tone| Thing::Sign(vec2(x, y), text, tone);
    p.shut = t % 4.3 > 4.15;
    match mood {
        Mood::Idle => {}
        // Asleep.
        Mood::Offline => {
            p = Pose { at: vec2(0.0, 2.0), shut: true, feet: [1.0; 4], high: 0.85, ..p };
            things.extend([sign(9.0, -10.0, "z", Tone::Dim), sign(11.5, -14.0, "Z", Tone::Dim)]);
        }
        // A small one walks to and fro, and Clawd looks after it.
        Mood::Background => {
            let at = (t * 0.7).sin() * 10.0;
            p.eyes = vec2(at * 0.14, 1.0);
            things.push(Thing::Small(Pose { at: vec2(at, 5.0), ..STILL }.walk(t * 2.0)));
        }
        // Taps a foot and counts.
        Mood::Waiting => {
            p.eyes.y = -1.0;
            p.feet[3] = if (t * 2.5).fract() < 0.4 { 0.7 } else { 0.0 };
            for n in 0..(t * 2.0) as usize % 4 {
                things.push(block(n as f32 * 3.0 - 3.5, -14.0, 1.0, 1.0, Tone::Text));
            }
        }
        Mood::Thinking => {
            p.eyes = vec2(wave(0.9).signum(), -1.0);
            p.arms[1] = 2.5;
            things.push(sign(0.0, -15.0, STAR[(t * 6.0) as usize % STAR.len()], Tone::Body));
        }
        // Types, and the words appear.
        Mood::Writing => {
            let key = (t * 9.0) as usize;
            p.arms = [if key.is_multiple_of(2) { 0.0 } else { -1.5 }, if key.is_multiple_of(2) { -1.5 } else { 0.0 }];
            p.eyes.y = 1.0;
            things.push(block(-9.5, 0.5, 19.0, 1.0, Tone::Dim));
            let mut x = -9.0;
            for n in 0..key % 9 {
                let wide = [2.0, 1.0, 3.0, 1.0][n % 4];
                things.push(block(x, -14.0, wide, 1.0, Tone::Text));
                x += wide + 0.7;
            }
        }
        // Holds a page and follows its lines.
        Mood::Reading => {
            let line = (t * 0.9) as usize % 3;
            p.eyes = vec2(0.6 + (t * 0.9).fract(), line as f32 * 0.8 - 0.8);
            p.arms[1] = 1.0;
            things.push(block(8.0, -11.0, 6.0, 9.0, Tone::Text));
            for n in 0..3 {
                let tone = if n == line { Tone::Body } else { Tone::Dim };
                things.push(block(9.0, n as f32 * 2.4 - 9.6, 4.0, 1.0, tone));
            }
        }
        // One line goes, another comes.
        Mood::Editing => {
            let done = (t * 0.6).fract();
            p.arms[1] = 2.0 + wave(14.0);
            p.eyes = vec2(done * 2.0 - 1.0, -1.0);
            things.push(block(-9.0 + 18.0 * done, -17.0, 18.0 * (1.0 - done), 1.0, Tone::Bad));
            things.push(block(-9.0, -14.0, 18.0 * done, 1.0, Tone::Good));
            things.push(block(-9.0 + 18.0 * done, -14.5, 1.0, 2.0, Tone::Text));
        }
        Mood::Running => {
            p = p.walk(t * 3.0);
            p.eyes.x = 1.5;
            for n in 0..3 {
                let x = 11.0 - (t * 22.0 + n as f32 * 8.3) % 25.0;
                things.push(block(x, 0.6, 3.0, 0.6, Tone::Dim));
            }
        }
        // Small ones work around it.
        Mood::Agents => {
            p.eyes.x = wave(1.5).signum() * 1.5;
            for (n, x) in [-10.0, 0.0, 10.0].into_iter().enumerate() {
                let hop = (t * 5.0 + n as f32 * 1.3).sin().max(0.0) * 3.0;
                things.push(Thing::Small(Pose { at: vec2(x, 6.0), ..STILL }.jump(hop)));
            }
        }
        // A hammer.
        Mood::Working => {
            let (down, y) = ((t * 2.0).fract() < 0.35, if (t * 2.0).fract() < 0.35 { -3.0 } else { -11.0 });
            p.arms[1] = if down { -0.5 } else { 4.0 };
            p.eyes = vec2(1.0, if down { 1.0 } else { -0.5 });
            things.push(block(9.0, y + 1.0, 1.0, 5.0, Tone::Dim));
            things.push(block(7.5, y - 1.0, 5.0, 2.0, Tone::Text));
            if down {
                things.push(sign(12.5, -7.0, "*", Tone::Warn));
            }
        }
        // Something presses it together.
        Mood::Compacting => {
            p.high = 0.7 + 0.3 * wave(3.5);
            p.shut = p.high < 0.6;
            let top = -2.0 - 8.0 * p.high;
            things.push(block(-9.0, top - 1.5, 18.0, 1.0, Tone::Text));
            things.push(block(-1.0, top - 5.5, 2.0, 4.0, Tone::Dim));
        }
        // Shakes its head.
        Mood::Retrying => {
            p.at.x = wave(12.0).signum();
            p.shut = true;
            if (t * 2.0).fract() < 0.6 {
                things.push(sign(0.0, -14.5, "x", Tone::Bad));
            }
        }
        // Hops and waves.
        Mood::Asking => {
            let hop = (t % 2.4 * 7.0).sin().max(0.0) * if t % 2.4 < 0.9 { 2.5 } else { 0.0 };
            p = p.jump(hop);
            p.arms[1] = 4.0 + 1.5 * wave(9.0);
            things.push(sign(0.0, -15.0 - hop, "?", Tone::Warn));
        }
        // Sits, and the time runs.
        Mood::Limit => {
            p.at.y = 2.0;
            p.feet = [1.0; 4];
            p.eyes.y = -1.0;
            let left = 1.0 - (t / 12.0).fract();
            things.push(block(-8.0, -14.0, 16.0, 1.0, Tone::Dim));
            things.push(block(-8.0, -14.0, 16.0 * left, 1.0, Tone::Warn));
        }
    }
    (p, things)
}

/// At rest Clawd plays when it feels like it: once in so many seconds, perhaps, and for so long.
const SLOT: f32 = 16.0;
const PLAY: std::ops::Range<f32> = 6.0..12.0;

/// Which game it is in this stretch of time, and since when.
pub fn game(t: f32) -> Option<(u32, f32)> {
    let slot = (t / SLOT) as u32;
    let mine = noise(slot, 7) < 0.6;
    (mine && PLAY.contains(&(t % SLOT))).then(|| ((noise(slot, 8) * 4.0) as u32, t % SLOT - PLAY.start))
}

fn play(game: u32, t: f32) -> (Pose, Vec<Thing>) {
    let mut p = STILL;
    let long = PLAY.end - PLAY.start;
    // It ends where it began.
    let there = (t / long * TAU).sin();
    match game {
        // A ball of wool goes from paw to paw.
        0 => {
            let ball = (t * 2.6).sin() * 9.5;
            p.eyes = vec2(ball * 0.15, 1.5);
            p.arms = [if ball < -7.5 { -2.0 } else { 0.0 }, if ball > 7.5 { -2.0 } else { 0.0 }];
            let hop = (t * 5.2).cos().abs() * 1.5;
            (
                p,
                vec![
                    block(ball - 1.5, 1.0 - hop, 3.0, 3.0, Tone::Good),
                    block(ball - 0.5, 2.0 - hop, 1.0, 1.0, Tone::Dim),
                ],
            )
        }
        // Runs to and fro.
        1 => {
            p.at.x = there * 5.0;
            p.eyes.x = (t / long * TAU).cos().signum() * 1.5;
            (p.walk(t * 2.5), Vec::new())
        }
        // Jumps for joy.
        2 => {
            let high = (t * 5.0).sin().max(0.0) * 5.0;
            p.arms = [high * 0.6; 2];
            (p.jump(high), Vec::new())
        }
        // A nap.
        _ => {
            p = Pose { at: vec2(0.0, 2.0), shut: true, feet: [1.0; 4], high: 0.87 + 0.05 * (t * 2.0).sin(), ..p };
            let z = |n: f32| Thing::Sign(vec2(9.0 + 2.5 * n, -10.0 - 4.0 * n), "z", Tone::Dim);
            (p, (0..(t * 1.2) as usize % 4).map(|n| z(n as f32)).collect())
        }
    }
}

/// How near the mouse has to come, and how far a paw reaches, in points.
const NEAR: f32 = 58.0;
const PAW: f32 = 8.0 * UNIT;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum Hunt {
    #[default]
    Home,
    Crouch,
    Leap(Vec2, Vec2),
    Swat,
    Back,
}

/// The hunt for the mouse, as a cat hunts the dot of a laser. In points, from where Clawd stands at rest.
#[derive(Debug, Clone, Copy, Default)]
struct Cat {
    now: Hunt,
    /// Seconds in `now`.
    since: f32,
    at: Vec2,
    /// The mouse is to the right.
    right: bool,
    /// How often it has struck, until it has enough for now.
    struck: u32,
}

impl Cat {
    fn turn(&mut self, now: Hunt) {
        (self.now, self.since) = (now, 0.0);
    }

    /// `mouse` from the middle of the body at rest; `None`: it is not there. `room`: how far Clawd may go.
    fn step(&mut self, seconds: f32, mouse: Option<Vec2>, room: Rect) {
        self.since += seconds;
        let near = mouse.filter(|m| m.length() < NEAR);
        if near.is_none() && self.now == Hunt::Home {
            self.struck = 0;
        }
        if let Some(m) = mouse {
            self.right = m.x > self.at.x;
        }
        let paw = self.at + vec2(if self.right { PAW } else { -PAW }, 0.0);
        match self.now {
            Hunt::Home if near.is_some() && self.struck < 6 => self.turn(Hunt::Crouch),
            Hunt::Crouch if self.since > 0.35 => match mouse {
                // It lands beside the mouse, to reach it with a paw.
                Some(m) => {
                    let to = m - vec2(if self.right { PAW } else { -PAW }, 0.0);
                    self.turn(Hunt::Leap(self.at, room.clamp(to.to_pos2()).to_vec2()));
                }
                None => self.turn(Hunt::Back),
            },
            Hunt::Leap(from, to) => {
                let s = (self.since / 0.22).min(1.0);
                self.at = from + (to - from) * s - vec2(0.0, 16.0 * (s * TAU / 2.0).sin());
                if s >= 1.0 {
                    self.at = to;
                    self.turn(Hunt::Swat);
                }
            }
            Hunt::Swat if self.since > 0.6 => {
                self.struck += 1;
                match mouse {
                    Some(m) if self.struck < 6 => {
                        self.turn(if (m - paw).length() > 14.0 { Hunt::Crouch } else { Hunt::Swat });
                    }
                    _ => self.turn(Hunt::Back),
                }
            }
            Hunt::Back => {
                let step = 90.0 * seconds;
                if self.at.length() <= step {
                    self.at = Vec2::ZERO;
                    self.turn(Hunt::Home);
                } else {
                    self.at -= self.at.normalized() * step;
                }
            }
            _ => {}
        }
    }

    /// `None`: at home.
    fn pose(&self) -> Option<Pose> {
        let side = if self.right { 1.0 } else { -1.0 };
        let mut p = Pose { at: self.at / UNIT, eyes: vec2(1.5 * side, 0.0), ..STILL };
        match self.now {
            Hunt::Home => return None,
            // Low, and it wiggles before the leap.
            Hunt::Crouch => {
                p.high = 0.7;
                p.at.x += 0.5 * (self.since * 40.0).sin().signum();
            }
            Hunt::Leap(..) => {
                p.arms = [2.5; 2];
                p.feet = [0.5; 4];
            }
            Hunt::Swat => {
                let hit = if (self.since * 7.0).fract() < 0.5 { 3.5 } else { -1.0 };
                p.arms[usize::from(self.right)] = hit;
                p.arms[usize::from(!self.right)] = 0.5 * hit;
                p.high = 0.9;
            }
            Hunt::Back => {
                p.eyes.x = if self.at.x > 0.0 { -1.5 } else { 1.5 };
                p = p.walk(self.since * 3.0);
            }
        }
        Some(p)
    }
}

/// When the picture of a state changes next. `None`: never by itself.
fn pause(mood: Mood, t: f32) -> Option<Duration> {
    let seconds = match mood {
        Mood::Offline => return None,
        // Until it plays, or blinks.
        Mood::Idle if game(t).is_none() && t % 4.3 < 4.15 => {
            let game = if t % SLOT < PLAY.start { PLAY.start - t % SLOT } else { SLOT };
            (4.16 - t % 4.3).min(game)
        }
        _ => 1.0 / RATE,
    };
    Some(Duration::from_secs_f32(seconds.max(0.01)))
}

/// As `jarvis::show`: gives the place, which is always the same, wherever Clawd is just now.
pub fn show(ui: &mut Ui, mood: Mood, more: &str, light: f32) -> Rect {
    let t = ui.input(|i| i.time % 7200.0) as f32;
    let all = ui.available_rect_before_wrap();
    ui.expand_to_include_rect(all);
    let high = PLACE.y.min(all.height());
    let place = Rect::from_min_size(pos2(all.left(), all.center().y - high / 2.0), vec2(PLACE.x, high));
    jarvis::words(ui, mood, more, light, place, all);
    // While it is on its way from the start, its place is empty.
    if light < 1.0 {
        return place;
    }
    let focused = ui.input(|i| i.focused);
    let still = matches!(mood, Mood::Idle | Mood::Offline);
    // At rest behind other windows it need not move at all.
    if let Some(pause) = pause(mood, t).filter(|_| !still || focused) {
        ui.ctx().request_repaint_after(pause);
    }
    let paint = ui.painter().clone();
    if let Some(season) = season::now() {
        season.draw(&paint, place, 9.0, t, 1.0);
        if focused {
            ui.ctx().request_repaint_after(Duration::from_secs_f32(season.step));
        }
    }

    let feet = place.center() + vec2(0.0, FEET * UNIT);
    let body = feet - vec2(0.0, 6.0 * UNIT);
    let mouse = ui.input(|i| i.pointer.hover_pos());
    let id = ui.scope_id().with("cat");
    let mut cat: Cat = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    // Asleep it does not see the mouse, and nothing that lies over the panel is a place to jump to.
    let seen =
        mouse.filter(|m| mood != Mood::Offline && all.contains(*m) && ui.ctx().layer_id_at(*m) == Some(ui.layer_id()));
    let room = Rect::from_min_max(
        (all.min - body).to_pos2() + vec2(9.0, 5.0) * UNIT,
        (all.max - body).to_pos2() - vec2(9.0, 6.0) * UNIT,
    );
    cat.step(ui.input(|i| i.stable_dt).min(0.1), seen.map(|m| m - body), room);
    ui.data_mut(|d| d.insert_temp(id, cat));

    let id = egui::Id::unique(("clawd", ui.ctx().viewport_id()));
    let life = ui.data_mut(|d| d.get_temp_mut_or_default::<Arc<Mutex<Life>>>(id).clone());
    let mut life = life.lock().unwrap_or_else(|e| e.into_inner());
    life.states.go(mood, t);
    // Also on the way to a state in which nothing moves.
    if life.moves() {
        ui.ctx().request_repaint_after(Duration::from_secs_f32(if focused { 1.0 } else { 2.0 } / (2.0 * RATE)));
    }
    let eyes = mouse.map_or(Vec2::ZERO, |m| (m - body) / 90.0);
    if let Some(pose) = cat.pose() {
        ui.ctx().request_repaint();
        stand(&paint, feet, UNIT, mood, (&pose, &[]), 1.0);
    } else if let Some((pose, things, awake)) = life.scene(t, Some(eyes)).filter(|_| !theme::flat_clawd()) {
        show_solid(&paint, feet, UNIT, &pose, &things, (awake, 1.0));
    } else {
        let (mut pose, things) = scene(mood, t);
        if mood == Mood::Idle && game(t).is_none() {
            pose.eyes = eyes;
        }
        stand(&paint, feet, UNIT, mood, (&pose, &things), 1.0);
    }
    place
}

const NAME: &str = "C L A U D E   H U D";

/// The size of the big one in `room`, and where its feet are in the middle.
fn big(room: Rect) -> (f32, Pos2) {
    let unit = (room.width() / 60.0).min(room.height() / 36.0).clamp(4.0, 16.0);
    (unit, room.center() + vec2(0.0, 4.0 * unit))
}

/// The start at `t` (0 to 1): how far to the right of the middle it is, 1 is outside, and how it stands.
fn walk_in(t: f32) -> (f32, Pose) {
    let mut p = STILL;
    if t < 0.55 {
        p.eyes.x = -1.5;
        // It slows down at the end.
        let left = 1.0 - t / 0.55;
        return (left.powf(1.4), p.walk(t * 9.0));
    }
    // Looks at you, blinks, and waves.
    p.shut = (0.64..0.69).contains(&t);
    if (0.72..0.95).contains(&t) {
        p.arms[1] = 4.0 + 1.5 * ((t - 0.72) * 55.0).sin();
    }
    (0.0, p)
}

/// The picture of the start. `stays`: it does not fade at the end, as `land` goes on with it.
pub fn start(ui: &Ui, t: f32, stays: bool) {
    let room = ui.max_rect();
    let fade = ((1.0 - t) / 0.12).clamp(0.0, 1.0);
    let light = if stays { 1.0 } else { fade };
    fall(ui, ui.painter(), light);
    let (unit, feet) = big(room);
    let (off, pose) = walk_in(t);
    let at = feet + vec2(off * (room.width() / 2.0 + 10.0 * unit), 0.0);
    stand(ui.painter(), at, unit, Mood::Idle, (&pose, &[]), light);
    let letters = ((t - 0.55) / 0.012).max(0.0) as usize;
    let font = FontId::monospace(unit * 1.8);
    // All of it has its place from the first letter on.
    let wide = ui.painter().layout_no_wrap(NAME.into(), font.clone(), theme::accent()).size().x;
    let shown: String = NAME.chars().take(letters).collect();
    let at = feet + vec2(-wide / 2.0, 4.0 * unit);
    ui.painter().text(at, Align2::LEFT_TOP, shown, font, theme::accent().gamma_multiply(fade));
}

/// Over the whole window.
fn fall(ui: &Ui, paint: &Painter, light: f32) {
    if let Some(season) = season::now() {
        let t = ui.input(|i| i.time % 7200.0) as f32;
        season.draw(paint, ui.ctx().content_rect(), 14.0, t, light);
    }
}

/// How far it is on its way, 0 to 1, how high it jumps, 0 to 1, and how it stands.
fn jump_down(t: f32) -> (f32, f32, Pose) {
    let mut p = STILL;
    p.eyes = vec2(-1.5, 1.0);
    // Low before the jump, and again as it lands.
    let (from, to) = (0.2, 0.85);
    let s = ((t - from) / (to - from)).clamp(0.0, 1.0);
    if s <= 0.0 {
        p.high = 1.0 - 0.35 * (t / from);
    } else if s < 1.0 {
        p.feet = [0.5; 4];
        p.arms = [2.5; 2];
    } else {
        p.high = 0.65 + 0.35 * (t - to) / (1.0 - to);
    }
    (s, (s * TAU / 2.0).sin(), p)
}

/// After `start`: it jumps into its place in the side panel, over the main screen. Without a place it only fades.
pub fn land(ui: &Ui, paint: &Painter, room: Rect, t: f32, place: Option<Rect>) {
    fall(ui, paint, 1.0 - t);
    let (unit, from) = big(room);
    let Some(place) = place else {
        return stand(paint, from, unit, Mood::Idle, (&walk_in(1.0).1, &[]), 1.0 - (t / 0.5).min(1.0));
    };
    let to = place.center() + vec2(0.0, FEET * UNIT);
    let (s, high, pose) = jump_down(t);
    let at = from + (to - from) * s - vec2(0.0, high * room.height() * 0.18);
    stand(paint, at, unit + (UNIT - unit) * s, Mood::Idle, (&pose, &[]), 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_the_one_of_claude() {
        // Each character as its four pixels: up left, up right, down left, down right.
        let four = |c| match c {
            ' ' => [false, false, false, false],
            '▐' => [false, true, false, true],
            '▛' => [true, true, true, false],
            '█' => [true, true, true, true],
            '▝' => [false, true, false, false],
            '▜' => [true, true, false, true],
            '▀' => [true, true, false, false],
            c => panic!("{c}"),
        };
        let all = blocks(&STILL);
        for (row, line) in DRAWN.iter().enumerate() {
            for (column, c) in line.chars().enumerate() {
                for (n, theirs) in four(c).into_iter().enumerate() {
                    let (x, y) = (column * 2 + n % 2, row * 2 + n / 2);
                    let at = pos2(x as f32 - 9.0, y as f32 * 2.0 - 9.0);
                    let ours = all.iter().rfind(|b| b.0.contains(at)).is_some_and(|b| b.1 != Part::Eye);
                    assert_eq!(ours, theirs, "pixel {x} {y}");
                }
            }
        }
    }

    #[test]
    fn it_moves_differently_in_every_state() {
        let times = [0.3, 0.9, 1.45, 2.2, 3.1];
        for (n, mood) in Mood::ALL.into_iter().enumerate() {
            let moves = times.windows(2).any(|t| act(mood, t[0]) != act(mood, t[1]));
            assert_eq!(moves, !matches!(mood, Mood::Offline | Mood::Idle), "{mood:?}");
            for other in &Mood::ALL[..n] {
                assert_ne!(times.map(|t| act(mood, t)), times.map(|t| act(*other, t)), "{mood:?} {other:?}");
            }
            // All of it stays in its place.
            let place = Rect::from_center_size(pos2(0.0, -FEET), PLACE / UNIT);
            for t in (0..400).map(|n| n as f32 * 0.05) {
                let (pose, things) = act(mood, t);
                let own = blocks(&pose).into_iter().map(|b| b.0);
                let with = things.iter().map(|t| match t {
                    Thing::Block(r, _) => *r,
                    Thing::Sign(at, ..) => Rect::from_center_size(at.to_pos2(), vec2(2.5, 4.0)),
                    Thing::Small(p) => Rect::from_center_size(p.at.to_pos2(), vec2(17.0, 1.0) * SMALL),
                });
                for r in own.chain(with) {
                    assert!(place.contains_rect(r), "{mood:?} at {t}: {r:?}");
                }
            }
        }
    }

    #[test]
    fn in_3d_it_stays_in_its_place_too() {
        let place = Rect::from_min_size(Pos2::ZERO, PLACE);
        for mood in Mood::ALL {
            for t in (0..400).map(|n| n as f32 * 0.05) {
                let (pose, things) = act(mood, t);
                let mut mesh = Mesh::default();
                let feet = place.center() + vec2(0.0, FEET * UNIT);
                let signs = solid(&mut mesh, (feet, UNIT, 1.0), &pose, &held(mood, &things), (1.0, 1.0));
                assert!(mesh.is_valid() && mesh.vertices.len() < 65_536);
                let all = mesh.vertices.iter().map(|v| v.pos).chain(signs.iter().map(|s| s.0));
                for at in all {
                    assert!(place.expand(4.0).contains(at), "{mood:?} at {t}: {at:?}");
                }
            }
        }
    }

    #[test]
    fn it_plays_now_and_then_and_costs_nothing_between() {
        let seen: Vec<_> = (0..7200).map(|t| game(t as f32).map(|g| g.0)).collect();
        assert!((0..4).all(|g| seen.contains(&Some(g))), "each game has its turn");
        let share = seen.iter().flatten().count() as f32 / 7200.0;
        assert!((0.1..0.4).contains(&share), "{share}");
        for t in (0..7200).map(|t| t as f32 + 0.5) {
            let wait = pause(Mood::Idle, t).unwrap().as_secs_f32();
            assert!(game(t).is_some() || game(t + wait - 0.05).is_none(), "it would miss a game at {t}");
        }
        let waits = |t: f32| pause(Mood::Idle, t).unwrap().as_secs_f32();
        assert!(waits(0.1) > 4.0 && pause(Mood::Offline, 1.0).is_none());
    }

    #[test]
    fn it_hunts_the_mouse_and_goes_home() {
        let room = Rect::from_min_max(pos2(-20.0, -30.0), pos2(150.0, 30.0));
        let mut cat = Cat::default();
        let run = |cat: &mut Cat, seconds: f32, mouse: Option<Vec2>| {
            let mut seen = Vec::new();
            for _ in 0..(seconds * 60.0) as u32 {
                cat.step(1.0 / 60.0, mouse, room);
                seen.push(std::mem::discriminant(&cat.now));
                assert!(room.expand(17.0).contains(cat.at.to_pos2()), "{cat:?}");
            }
            seen
        };
        let is = |h: Hunt| std::mem::discriminant(&h);
        run(&mut cat, 2.0, Some(vec2(130.0, 0.0)));
        assert_eq!(cat.now, Hunt::Home, "too far away");
        let seen = run(&mut cat, 1.0, Some(vec2(50.0, -10.0)));
        assert!(seen.contains(&is(Hunt::Crouch)) && seen.contains(&is(Hunt::Leap(Vec2::ZERO, Vec2::ZERO))));
        assert_eq!(cat.now, Hunt::Swat);
        assert_eq!(cat.at, vec2(50.0 - PAW, -10.0), "beside the mouse");
        // It goes after the mouse, also farther away.
        run(&mut cat, 1.5, Some(vec2(120.0, 10.0)));
        assert_eq!(cat.at, vec2(120.0 - PAW, 10.0));
        // Without the mouse it goes home.
        run(&mut cat, 4.0, None);
        assert_eq!((cat.now, cat.at), (Hunt::Home, Vec2::ZERO));
        // A mouse that lies there gets boring, until it has been away.
        run(&mut cat, 20.0, Some(vec2(40.0, 0.0)));
        assert_eq!(cat.now, Hunt::Home);
        run(&mut cat, 0.1, None);
        run(&mut cat, 0.2, Some(vec2(40.0, 0.0)));
        assert_eq!(cat.now, Hunt::Crouch);
    }

    #[test]
    fn the_start_goes_from_the_edge_to_its_place_without_a_jump_between() {
        assert_eq!(walk_in(0.0).0, 1.0);
        assert_eq!(walk_in(0.56).0, 0.0);
        assert_eq!((jump_down(0.0).0, jump_down(1.0).0), (0.0, 1.0));
        assert_eq!((jump_down(1.0).1.abs() < 0.001, jump_down(1.0).2.high), (true, 1.0));
        for t in (0..100).map(|t| t as f32 / 100.0) {
            assert!(walk_in(t).0 >= walk_in(t + 0.01).0 && jump_down(t).0 <= jump_down(t + 0.01).0);
        }
    }
}
