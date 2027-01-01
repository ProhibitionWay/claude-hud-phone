//! Jarvis as light in space: a bright knot, sweeps and rings of circuits, each with its own axis, way and speed. Around him,
//! not all the way, a shell of plates one sees through. He shows with his speed what Claude does, the shell with a movement of
//! its own for each. When Claude does something else, each part goes on from where it is (`Life`; `docs/JARVIS.md`).

use crate::{
    jarvis::{Mood, look},
    solid::{Plate, Pose, Space, Vec3, chance, dot, plus, round, shell, times, unit},
    vector::{Drawing, shine},
};
use egui::{Color32, vec2};

/// How far out the shell is, and he at most.
const SHELL: f32 = 0.9;

/// His light: from a deep orange to nearly white.
fn gold(heat: f32) -> Color32 {
    let heat = heat.clamp(0.0, 1.0) * 2.0;
    let (deep, warm, hot) =
        (Color32::from_rgb(190, 62, 8), Color32::from_rgb(255, 148, 38), Color32::from_rgb(255, 236, 178));
    if heat < 1.0 { deep.lerp_to_gamma(warm, heat) } else { warm.lerp_to_gamma(hot, heat - 1.0) }
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let n = ((at - from) / (to - from)).clamp(0.0, 1.0);
    n * n * (3.0 - 2.0 * n)
}

/// How bright a place is that a light went by: its head is at `head`, its tail as long as `long`.
fn tail(turn: f32, head: f32, long: f32) -> f32 {
    (1.0 - (head - turn).rem_euclid(1.0) / long).max(0.0).powf(1.5)
}

/// How he is in a state. Between two of them all of it is mixed.
#[derive(Clone, Copy)]
struct Act {
    /// How fast his rings turn, and the shell.
    speed: f32,
    spin: f32,
    /// How fast his pieces go out and come back.
    pulse: f32,
    strength: f32,
    /// How much he has this colour instead of his own.
    tint: (Color32, f32),
    size: f32,
    /// Where his middle is.
    at: egui::Vec2,
    /// How much of his pieces is out of place.
    torn: f32,
    /// Of the shell.
    color: Color32,
}

impl Act {
    fn mixed(self, to: Act, turns: f32, lights: f32) -> Act {
        let mix = |a: f32, b: f32, part: f32| a + (b - a) * part;
        // One without a colour of his own must not pass through a wrong one.
        let tint = match (self.tint.1 > 0.0, to.tint.1 > 0.0) {
            (true, true) => self.tint.0.lerp_to_gamma(to.tint.0, lights),
            (true, false) => self.tint.0,
            _ => to.tint.0,
        };
        Act {
            speed: mix(self.speed, to.speed, turns),
            spin: mix(self.spin, to.spin, turns),
            pulse: mix(self.pulse, to.pulse, turns),
            strength: mix(self.strength, to.strength, lights),
            tint: (tint, mix(self.tint.1, to.tint.1, lights)),
            size: mix(self.size, to.size, lights),
            at: self.at + (to.at - self.at) * lights,
            torn: mix(self.torn, to.torn, lights),
            color: self.color.lerp_to_gamma(to.color, lights),
        }
    }
}

struct Him {
    act: Act,
    /// How far his rings have turned.
    turn: f64,
    pulse: f64,
    /// How much of him is there at the start of the app, from 0 to 1. `WHOLE` afterwards.
    made: f32,
}

/// Each part of him has been there forever.
const WHOLE: f32 = f32::INFINITY;

impl Him {
    fn draw(&self, d: &mut Drawing, all: &Space) {
        let act = &self.act;
        let space = Space { middle: all.middle + act.at * all.size, size: all.size * act.size };
        // Exact also after days: only the part of a whole turn counts.
        let turned = |by: f32| (self.turn * f64::from(by)).fract() as f32;
        let wave = |by: f32, from: f32| (self.pulse * f64::from(by) + f64::from(from)).sin() as f32;
        let lit = |heat: f32, strength: f32| {
            let tint = act.tint.0.lerp_to_gamma(Color32::WHITE, 0.35 * heat);
            shine(gold(heat).lerp_to_gamma(tint, act.tint.1), strength * act.strength)
        };
        // While he powers up: the same for a part that is there since so long. It comes as a white flash.
        let new = |since: f32, heat: f32, strength: f32| {
            let flash = 1.0 - smooth(0.02, 0.14, since);
            lit(heat + 0.7 * flash, strength * smooth(0.0, 0.04, since))
        };
        let grown = |since: f32| smooth(0.0, 0.3, since);
        let core = grown(self.made);
        // The knot in the middle: loops that go through each other.
        d.glow(space.middle, space.size * 0.6 * core, lit(0.35, 1.0), 0.5);
        d.glow(space.middle, space.size * 0.2 * core, lit(0.9, 1.0), 0.75);
        for n in 0..9_u32 {
            let way = if n % 2 == 0 { 1.0 } else { -1.0 };
            let pose = Pose::STILL
                .then(2, turned(way * (0.5 + 0.35 * chance(n))))
                .then(0, chance(n + 20) + turned(way * 0.23))
                .then(1, chance(n + 40) - turned(way * 0.31));
            let r = 0.075 + 0.016 * n as f32;
            let off = 0.03 * (chance(n + 60) - 0.5);
            let since = self.made - 0.02 * n as f32;
            space.arc(d, &pose, (r, off), (0.0, 0.8 * grown(since)), 0.014, |p| {
                new(since, 1.0 - 0.06 * n as f32, 0.9 * (0.25 + 0.75 * p))
            });
        }
        // Two sweeps against each other, bright at the head.
        for (r, tilt, side, speed, long) in [(0.35, 0.1, 0.13, 0.55, 0.62), (0.43, -0.16, 0.05, -0.42, 0.55)] {
            let pose =
                Pose::STILL.then(2, turned(speed)).then(0, tilt + turned(0.05)).then(1, side - turned(speed * 0.21));
            let since = self.made - if speed > 0.0 { 0.12 } else { 0.18 };
            let long = long * grown(since);
            let head = |p: f32| if speed > 0.0 { p } else { 1.0 - p };
            for (off, wide, strength) in [(0.0, 0.03, 0.95), (0.022, 0.012, 0.6), (-0.02, 0.012, 0.45)] {
                space.arc(d, &pose, (r, off), (0.0, long), wide, |p| {
                    new(since, 0.35 + 0.5 * head(p), strength * head(p).powf(1.3))
                });
            }
            space.arc(d, &pose, (r, 0.0), (0.0, long), 0.12, |p| new(since, 0.3, 0.14 * head(p)));
        }
        let jump = ((self.pulse * 9.0) as u32).wrapping_mul(77);
        // Rings of circuits. Each turns its own way, and so does its axis.
        let rings = [
            // Radius, how wide, pieces, axis: tilted and to the side, speed, speed of the axis.
            (0.665, 0.11, 130, 0.045, 0.05, 0.22, 0.016),
            (0.55, 0.06, 70, 0.2, -0.06, -0.34, -0.03),
            (0.48, 0.045, 48, -0.11, 0.21, 0.46, 0.038),
        ];
        for (k, (r, wide, pieces, tilt, side, speed, sways)) in rings.into_iter().enumerate() {
            // From the inner one to the outer one, each once around, while it comes out to its place.
            let since = self.made - 0.22 - 0.1 * (2 - k) as f32;
            let r = r * (0.75 + 0.25 * grown(since));
            let k = k as u32 * 1000 + 7;
            let sway = 0.035 * (self.turn * f64::from(sways * 25.0)).sin() as f32;
            let pose = Pose::STILL.then(2, turned(speed)).then(0, tilt + sway).then(1, side + turned(sways));
            for n in 0..pieces {
                let c = |m: u32| chance(k + n * 13 + m);
                let from = (n as f32 + 0.5 * c(0)) / pieces as f32;
                let long = (0.35 + 0.75 * c(1)) / pieces as f32;
                // Some go out and come back.
                let blink = 0.55 + 0.45 * wave(1.0 + 3.0 * c(2), 40.0 * c(3));
                let torn = if act.torn > 0.0 { act.torn * (chance((k + n).wrapping_add(jump)) - 0.5) } else { 0.0 };
                let at = r + wide * (c(4) - 0.5) + torn;
                let (off, step) = (wide * 0.9 * (c(5) - 0.5), wide * if c(6) < 0.5 { 0.45 } else { -0.45 });
                let color = new(since - 0.2 * from, 0.25 + 0.75 * c(7) * blink, 0.45 + 0.55 * blink);
                // Along the ring, a corner, and on: as the lines on a board.
                let mut points = vec![round(at, from, off), round(at, from + long, off)];
                match (c(8) * 4.0) as u32 {
                    0 => points.push(round(at + step, from + long, off)),
                    1 => points.extend([round(at, from + long, off + step), round(at, from + 1.5 * long, off + step)]),
                    2 => points.extend([round(at + step, from + long, off), round(at + step, from + 1.6 * long, off)]),
                    _ => {}
                }
                space.line(d, 0.015 + 0.015 * c(9), points.into_iter().map(|v| (pose.of(v), color)));
            }
            // What holds them together.
            for (off, strength) in [(-0.5, 0.5), (0.5, 0.32)] {
                space.arc(d, &pose, (r + off * wide, 0.0), (0.0, 1.0), 0.008, |p| new(since - 0.2 * p, 0.25, strength));
            }
            space.arc(d, &pose, (r, 0.0), (0.0, 1.0), wide * 2.4, |p| new(since - 0.2 * p, 0.3, 0.17));
        }
        // A piece of a ladder, the other way round again.
        let pose = Pose::STILL.then(2, -turned(0.13)).then(0, 0.03).then(1, -0.07 - turned(0.011));
        let since = self.made - 0.5;
        for (r, strength) in [(0.725, 0.6), (0.8, 0.8)] {
            space.arc(d, &pose, (r, 0.0), (0.0, 0.36), 0.01, |p| new(since - 0.2 * p, 0.45, strength));
        }
        for n in 0..=16_u32 {
            let turn = n as f32 / 16.0 * 0.36;
            let (from, to) = (0.725 - 0.03 * chance(n + 300), 0.8 + 0.04 * chance(n + 330));
            let ends = [round(from, turn, 0.0), round(to, turn, 0.0)].map(|v| pose.of(v));
            space.line(d, 0.011, ends.into_iter().map(|v| (v, new(since - 0.0125 * n as f32, 0.5, 0.75))));
        }
        // Lines of data that drift through him, all level.
        for n in 0..34_u32 {
            let c = |m: u32| chance(900 + n * 7 + m);
            let r = 0.18 + 0.36 * c(0);
            let way = if c(1) < 0.5 { 1.0 } else { -1.0 };
            let pose = Pose::STILL.then(0, 0.25).then(1, c(2) + turned(way * (0.12 + 0.2 * c(3))));
            let blink = (0.5 + 0.5 * wave(1.5 + 3.0 * c(4), 30.0 * c(5))).powi(2);
            space.arc(d, &pose, (r, 0.8 * (c(6) - 0.5)), (0.0, 0.03 + 0.07 * c(5)), 0.01, |_| {
                new(self.made - 0.45 - 0.01 * n as f32, 0.4, 0.15 + 0.6 * blink)
            });
        }
    }
}

/// How one plate is: how much of it is there, how full of light, and how far from its place.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    there: f32,
    light: f32,
    out: f32,
}

/// Draws the shell.
fn plates(d: &mut Drawing, space: &Space, color: Color32, all: &[(Pose, Look)]) {
    let hot = color.lerp_to_gamma(Color32::WHITE, 0.35);
    for (plate, (pose, look)) in shell().iter().zip(all) {
        let middle = pose.of(plate.middle);
        if look.there <= 0.02 {
            continue;
        }
        let (there, light) = (look.there.min(1.0), look.light.clamp(0.0, 1.0));
        let r = SHELL * (1.0 + look.out);
        // Smaller while it comes or goes.
        let part = 0.86 * (0.4 + 0.6 * there);
        let corner = |v: &Vec3, part: f32| times(plus(times(plate.middle, 1.0 - part), times(*v, part)), r);
        let seen = |v: Vec3, strength: f32| {
            let (at, near) = space.see(v);
            (at, shine(if light > 0.6 { hot } else { color }, strength * near * there))
        };
        let fill: Vec<_> = plate.corners.iter().map(|c| seen(pose.of(corner(c, part)), 0.03 + 0.42 * light)).collect();
        d.plate(seen(times(middle, r), 0.01 + 0.22 * light), &fill);
        let edge = shine(color, (0.34 + 0.66 * light) * there);
        let many = plate.corners.len();
        let ring = |part: f32| (0..=many).map(move |n| (pose.of(corner(&plate.corners[n % many], part)), edge));
        space.line(d, 0.016, ring(part));
        // Some have more on them.
        if chance(plate.n + 500) < 0.3 {
            space.line(d, 0.009, ring(part * 0.55).take(many / 2 + 1));
        }
    }
}

/// Not all the way round: open at one side, and with single ones missing at its edge.
fn partly(plate: &Plate) -> f32 {
    smooth(-0.12, 0.16, plate.middle[0] + 0.55 * (chance(plate.n) - 0.5))
}

/// How he is, `t` seconds after this state began.
fn act(mood: Mood, t: f32) -> Act {
    let wave = |speed: f32| 0.5 + 0.5 * (t * speed).sin();
    let as_ever = Act {
        speed: 0.5,
        spin: 0.0,
        pulse: 1.0,
        strength: 0.9,
        tint: (Color32::WHITE, 0.0),
        size: 1.0,
        at: vec2(0.0, 0.0),
        torn: 0.0,
        color: mood.color(),
    };
    let him = |speed: f32, strength: f32, spin: f32| Act { speed, strength, spin, ..as_ever };
    match mood {
        Mood::Offline => Act { pulse: 0.0, tint: (Color32::from_rgb(110, 125, 150), 1.0), ..him(0.0, 0.35, 0.0) },
        Mood::Idle => him(0.22, 0.85, 0.02),
        Mood::Background => him(0.3, 0.85, 0.02),
        Mood::Waiting => him(0.45, 0.7 + 0.3 * wave(3.0), 0.04),
        Mood::Thinking => him(1.25, 0.85 + 0.15 * wave(4.0), 0.0),
        Mood::Writing => him(0.6, 0.75 + 0.25 * wave(7.0), 0.03),
        Mood::Reading => him(0.35, 0.8, 0.0),
        Mood::Editing => him(0.4, 0.9, 0.03),
        Mood::Running => him(0.8, 1.0 - 0.25 * (t * 1.25).fract(), 0.03),
        Mood::Agents => him(0.5, 0.75 + 0.25 * wave(3.0), 0.0),
        Mood::Working => him(0.6, 0.9, 0.0),
        Mood::Compacting => {
            let (press, gone) = pressed(t);
            Act { size: 1.0 - 0.42 * press * (1.0 - gone), ..him(0.9, 0.8 + 0.2 * press, 0.06) }
        }
        Mood::Retrying => Act {
            tint: (mood.color(), 1.0),
            torn: 0.16,
            at: vec2(0.05 * (chance((t * 7.0) as u32 + 5) - 0.5), 0.0),
            ..him(0.5, 0.9, 0.02)
        },
        Mood::Asking => Act { size: 0.72, at: vec2(look(t).1 * 0.45, 0.0), ..him(0.45, 1.0, 0.0) },
        Mood::Limit => him(0.08, 0.5, 0.0),
    }
}

/// While he compacts: how much the shell presses, and how far that is over.
fn pressed(t: f32) -> (f32, f32) {
    let beat = (t * 0.5).fract();
    (smooth(0.1, 0.72, beat), smooth(0.82, 1.0, beat))
}

/// Which of the four parts of the shell a plate belongs to while agents work, and how near it is to the middle of that.
fn quarter(p: &Plate) -> (usize, f32) {
    let four = [[1.0, 1.0, 1.0], [-1.0, -1.0, 1.0], [-1.0, 1.0, -1.0], [1.0, -1.0, -1.0]];
    let near = four.map(|v| dot(p.middle, unit(v)));
    (0..4).map(|k| (k, near[k])).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or_default()
}

fn belt(p: &Plate) -> i32 {
    ((p.middle[1] + 1.0) * 2.5).min(4.0) as i32
}

/// How far a plate has gone from its place in the shell since this state began: around him, and over him. Both start at 0.
fn gone(mood: Mood, t: f32, p: &Plate) -> [f32; 2] {
    match mood {
        // Two halves turn against each other.
        Mood::Thinking => [if p.middle[1] > 0.0 { 0.11 } else { -0.11 } * t, 0.0],
        // The shell has come apart in four, and each goes its own way around him.
        Mood::Agents => match quarter(p).0 {
            0 => [t * 0.13, 0.0],
            1 => [-t * 0.1, 0.0],
            2 => [0.0, t * 0.09],
            _ => [0.0, -t * 0.12],
        },
        // Belts that turn step by step, each against the next, as in a clockwork.
        Mood::Working => {
            let step = (t * 1.1).floor() + smooth(0.0, 0.45, (t * 1.1).fract());
            [if belt(p) % 2 == 0 { step } else { -step } * 0.0625, 0.0]
        }
        _ => [0.0; 2],
    }
}

/// How a plate is whose middle is `at` now.
fn plate_look(mood: Mood, t: f32, p: &Plate, at: Vec3) -> Look {
    let is = |there: f32, light: f32, out: f32| Look { there, light, out };
    match mood {
        // Only a few plates, that hang still around his embers.
        Mood::Offline => is(partly(p) * 0.8, 0.0, 0.0),
        // Now and then a light runs over it.
        Mood::Idle => {
            let light = (t % 6.0) / 1.6 * 2.4 - 1.2;
            let near = 1.0 - ((at[0] + at[1] * 0.4 - light).abs() / 0.3).min(1.0);
            is(partly(p), 0.06 + 0.4 * near, 0.0)
        }
        // One bright piece on its way around him.
        Mood::Background => {
            let there = Pose::STILL.then(1, t * 0.16).then(2, 0.07).of([0.0, 0.0, 1.0]);
            let near = smooth(0.72, 0.97, dot(at, there));
            is(partly(p).max(near), 0.03 + 0.97 * near, 0.09 * near)
        }
        // Waves from the top to the bottom.
        Mood::Waiting => {
            let wave = tail(-at[1] * 0.5, -t * 0.55, 0.75);
            is(partly(p), 0.9 * wave, 0.05 * wave)
        }
        // Thoughts light up all over.
        Mood::Thinking => {
            let beat = t * 1.7 + 7.0 * chance(p.n + 70);
            let new = chance(p.n * 31 + beat as u32);
            let light = if new < 0.3 { 1.0 - beat.fract() } else { 0.0 };
            is(partly(p).max(light), 0.05 + 0.95 * light, 0.05 + 0.04 * light)
        }
        // A belt that moves as a voice does.
        Mood::Writing => {
            let x = at[0] * 3.0;
            let loud = ((x * 1.9 + t * 7.0).sin() * (x * 0.8 - t * 3.3).sin()).abs();
            // The higher, the louder it has to be.
            let light = smooth(0.0, 0.35, 0.15 + 0.9 * loud - at[1].abs());
            is(partly(p).max(light), 0.85 * light, 0.1 * loud * light)
        }
        // A narrow light searches all around him, and what it has seen stays lit for a while.
        Mood::Reading => {
            let light = tail(at[0].atan2(at[2]) / std::f32::consts::TAU, t * 0.33, 0.45);
            is(partly(p).max(light * 1.4), light, 0.0)
        }
        // The shell is made anew, plate by plate from below, each from far out into its place.
        Mood::Editing => {
            let way = made(t);
            let since = way - at[1] - 0.25 * chance(p.n + 90);
            let there = smooth(0.0, 0.3, since) * smooth(1.85, 1.5, way);
            is(there, smooth(0.9, 0.1, since), 0.14 * (1.0 - smooth(0.0, 0.4, since)))
        }
        // He strikes, and each time the shell gives way and comes back, from the front to the back.
        Mood::Running => {
            let since = ((t * 1.25).fract() - 0.32 - 0.16 * (1.0 - at[2])).rem_euclid(1.0);
            let hit = (1.0 - since / 0.45).max(0.0) * smooth(0.0, 0.06, since);
            is(partly(p).max(0.7 * hit), 0.04 + 0.9 * hit, 0.13 * hit)
        }
        Mood::Agents => {
            let (k, near) = quarter(p);
            let light = 0.5 + 0.5 * (t * 3.0 + 1.6 * k as f32).sin();
            is(smooth(0.8, 0.86, near), 0.25 + 0.65 * light * smooth(0.85, 1.0, near), 0.06)
        }
        Mood::Working => {
            let moves = 1.0 - smooth(0.3, 0.6, (t * 1.1).fract());
            let tooth = if belt(p) % 2 == 0 { 0.12 } else { 0.45 };
            is(partly(p).max(if belt(p) == 2 { 0.9 } else { 0.0 }), tooth + 0.4 * moves * tooth, 0.0)
        }
        // The shell closes and presses all together.
        Mood::Compacting => {
            let beat = (t * 0.5).fract();
            let (press, gone) = pressed(t);
            let there = partly(p).max(smooth(0.0, 0.35, beat)) * (1.0 - gone).max(partly(p) * smooth(0.9, 1.0, beat));
            is(there, 0.05 + 0.75 * press * (1.0 - gone), -0.38 * press * (1.0 - gone))
        }
        // Torn: plates jump out of place and go out, other ones each time.
        Mood::Retrying => {
            let c = chance(p.n * 17 + (t * 7.0) as u32 * 101);
            is(
                if c < 0.35 { 0.0 } else { partly(p).max((c - 0.8) * 5.0) },
                (c - 0.75) * 4.0,
                if c > 0.85 { 0.13 } else { 0.0 },
            )
        }
        // The shell opens in front as an eye does: he looks at the owner, blinks, and glances at the question.
        Mood::Asking => {
            let (open, side) = look(t);
            let near = dot(at, unit([side * 1.3, 0.0, 1.0]));
            let wide = 0.96 - 0.4 * open;
            let rim = 1.0 - ((near - wide + 0.12).abs() / 0.24).min(1.0);
            let beat = 0.5 + 0.5 * (t * 4.2).sin();
            is(smooth(wide + 0.04, wide - 0.05, near), 0.1 + rim * (0.6 + 0.4 * beat), 0.05 * rim)
        }
        // A clock: the shell fills up, once around.
        Mood::Limit => {
            let now = (t / 12.0).fract();
            let turn = (at[0].atan2(at[1]) / std::f32::consts::TAU).rem_euclid(1.0);
            let light = if turn < now { 0.35 + 0.6 * tail(turn, now, 0.12) } else { 0.0 };
            is(if at[2].abs() < 0.8 { 1.0 } else { 0.0 }, light, 0.0)
        }
    }
}

/// How high the shell is made already while he edits.
fn made(t: f32) -> f32 {
    (t * 0.36).fract() * 3.1 - 1.25
}

/// What only this state has besides him and the plates. `part`: how much of it is there.
fn more(d: &mut Drawing, space: &Space, mood: Mood, t: f32, part: f32) {
    let color = mood.color();
    match mood {
        Mood::Reading => {
            let pose = Pose::STILL.then(1, t * 0.33).then(0, 0.05).then(2, 0.04);
            let beam = (0..=24).map(|n| {
                let (sin, cos) = ((n as f32 / 24.0 - 0.5) * std::f32::consts::PI).sin_cos();
                (times(pose.of([0.0, sin, cos]), SHELL), color.gamma_multiply(part * cos.clamp(0.0, 1.0).sqrt()))
            });
            space.line(d, 0.03, beam);
        }
        Mood::Editing if (-0.95..0.95).contains(&made(t)) => {
            let way = made(t);
            let level = Pose::STILL.then(0, 0.25);
            let r = (1.0 - way * way).sqrt() * SHELL;
            space.arc(d, &level, (r, way * SHELL), (0.0, 1.0), 0.02, |_| color.gamma_multiply(part));
        }
        Mood::Running => {
            let r = 0.1 + 0.8 * ((t * 1.25).fract() / 0.4);
            if r < 0.95 {
                let color = shine(color, 0.45 * r * part);
                d.halo(space.middle, space.size * r, space.size * 0.22, (0.0, 1.0), |_| color);
            }
        }
        _ => {}
    }
}

/// How many seconds everything that turns takes to come to the new movement, and how many the light does.
const TURNS: f32 = 1.4;
const LIGHTS: f32 = 0.7;

/// A state he is in, or still comes from.
struct Layer {
    mood: Mood,
    since: f64,
    /// Whole turns, so that each plate takes the short way back to its place in the shell.
    whole: Vec<[f32; 2]>,
}

/// Jarvis from picture to picture. No part of him ever jumps when Claude does something else: his rings keep their place and
/// come to their new speed, and the plates go from the old movement, which goes on meanwhile, over into the new one.
#[derive(Default)]
pub struct Life {
    /// The `t` of the last picture.
    last: Option<f32>,
    clock: f64,
    turn: f64,
    spin: f64,
    pulse: f64,
    /// The last one is the state he is in.
    layers: Vec<Layer>,
}

impl Life {
    /// As if he had been in this state for `t` seconds.
    fn at(mood: Mood, t: f32) -> Life {
        let (act, long) = (act(mood, t), f64::from(t));
        let gone = |speed: f32| long * f64::from(speed);
        Life {
            last: Some(t),
            clock: long,
            turn: gone(act.speed),
            spin: gone(act.spin),
            pulse: gone(act.pulse),
            layers: vec![Layer { mood, since: 0.0, whole: vec![[0.0; 2]; shell().len()] }],
        }
    }

    /// Is he still on his way from one state to another?
    pub fn moves(&self) -> bool {
        self.layers.len() > 1
    }

    /// How long this state is there. Starts again after two hours: all movements fit into them.
    fn time(&self, layer: &Layer) -> f32 {
        ((self.clock - layer.since) % 7200.0) as f32
    }

    /// How much this one covers those before it.
    fn share(&self, n: usize, long: f32) -> f32 {
        if n == 0 { 1.0 } else { smooth(0.0, long, (self.clock - self.layers[n].since) as f32) }
    }

    fn act(&self) -> Option<Act> {
        let each = self.layers.iter().enumerate();
        let acts = each.map(|(n, l)| (act(l.mood, self.time(l)), self.share(n, TURNS), self.share(n, LIGHTS)));
        acts.reduce(|(all, ..), (new, turns, lights)| (all.mixed(new, turns, lights), 1.0, 1.0)).map(|(act, ..)| act)
    }

    /// How far each plate has gone from its place in the shell.
    fn gone(&self) -> Vec<[f32; 2]> {
        let mut all = vec![[0.0; 2]; shell().len()];
        for (n, layer) in self.layers.iter().enumerate() {
            let (t, share) = (self.time(layer), self.share(n, TURNS));
            for ((plate, whole), now) in shell().iter().zip(&layer.whole).zip(&mut all) {
                let to = gone(layer.mood, t, plate);
                for k in 0..2 {
                    now[k] += (to[k] + whole[k] - now[k]) * share;
                }
            }
        }
        all
    }

    fn plates(&self) -> Vec<(Pose, Look)> {
        let spin = self.spin.fract() as f32;
        // Around him and over him, and all of it a little tilted.
        let pose = |[around, over]: [f32; 2]| {
            Pose::STILL.then(0, over).then(1, spin + around.fract()).then(0, 0.05).then(2, 0.04)
        };
        let layers: Vec<_> =
            self.layers.iter().enumerate().map(|(n, l)| (l.mood, self.time(l), self.share(n, LIGHTS))).collect();
        let each = shell().iter().zip(self.gone()).map(|(plate, gone)| {
            let pose = pose(gone);
            // Each state lights it where it is by now.
            let at = pose.of(plate.middle);
            let mut all = Look { there: 0.0, light: 0.0, out: 0.0 };
            for (mood, t, share) in &layers {
                let to = plate_look(*mood, *t, plate, at);
                let mix = |a: f32, b: f32| a + (b.clamp(-1.0, 1.0) - a) * share;
                all = Look {
                    there: mix(all.there, to.there),
                    light: mix(all.light, to.light.max(0.0)),
                    out: mix(all.out, to.out),
                };
            }
            (pose, all)
        });
        each.collect()
    }

    /// Goes on to the time `t`. While nobody saw him, and when `t` starts again, he stood still.
    fn go(&mut self, mood: Mood, t: f32) {
        let passed = self.last.map_or(0.0, |last| (t - last).clamp(0.0, 0.25));
        self.last = Some(t);
        self.clock += f64::from(passed);
        if self.layers.last().is_none_or(|l| l.mood != mood) {
            let whole = self.gone().into_iter().map(|gone| gone.map(f32::round)).collect();
            self.layers.push(Layer { mood, since: self.clock, whole });
        }
        // What is covered by now.
        let done = (0..self.layers.len()).rev().find(|n| self.share(*n, TURNS) >= 1.0).unwrap_or(0);
        self.layers.drain(..done);
        if let [only] = &mut self.layers[..] {
            only.whole.fill([0.0; 2]);
        }
        if let Some(act) = self.act() {
            let gone = |speed: f32| f64::from(passed * speed);
            self.turn += gone(act.speed);
            self.spin += gone(act.spin);
            self.pulse += gone(act.pulse);
        }
    }

    /// The next picture, at `t` seconds.
    pub fn draw(&mut self, mood: Mood, t: f32, orb: egui::Rect, pixels_per_point: f32) -> Drawing {
        self.go(mood, t);
        self.picture(orb, pixels_per_point)
    }

    fn picture(&self, orb: egui::Rect, pixels_per_point: f32) -> Drawing {
        let mut drawing = Drawing::new(pixels_per_point);
        let d = &mut drawing;
        let space = Space { middle: orb.center(), size: orb.width() / 2.0 };
        let Some(act) = self.act() else { return drawing };
        Him { act, turn: self.turn, pulse: self.pulse, made: WHOLE }.draw(d, &space);
        plates(d, &space, act.color, &self.plates());
        for (n, layer) in self.layers.iter().enumerate() {
            let covered = (n + 1..self.layers.len()).map(|n| 1.0 - self.share(n, LIGHTS));
            let part = self.share(n, LIGHTS) * covered.product::<f32>();
            if part > 0.0 {
                more(d, &space, layer.mood, self.time(layer), part);
            }
        }
        drawing
    }
}

/// The picture after `t` seconds in this state.
pub fn draw(mood: Mood, t: f32, orb: egui::Rect, pixels_per_point: f32) -> Drawing {
    Life::at(mood, t).picture(orb, pixels_per_point)
}

/// He powers up at the start of the app: from the core to the outside, and then the shell flies in, plate by plate. `made`
/// from 0 to 1. `home`: in how many seconds he is in his place, where `Life` begins with what this gives at 0.
pub fn start(made: f32, home: f32, (middle, size): (egui::Pos2, f32), pixels_per_point: f32) -> Drawing {
    let mut drawing = Drawing::new(pixels_per_point);
    let d = &mut drawing;
    let space = Space { middle, size };
    let (act, t) = (act(Mood::Idle, 0.0), -home);
    // Fast at first, until he has come to rest.
    let fast = (1.0 - made).clamp(0.0, 1.0).powi(2);
    let turned = |speed: f32, more: f32| f64::from(t * speed - more * fast);
    Him { act, turn: turned(act.speed, 1.3), pulse: turned(act.pulse, 0.0), made }.draw(d, &space);
    let mut life = Life::at(Mood::Idle, 0.0);
    (life.clock, life.spin) = (f64::from(t), turned(act.spin, 0.3));
    let mut all = life.plates();
    for (plate, (_, look)) in shell().iter().zip(&mut all) {
        // From below to above, but not in rows.
        let since = made - 0.45 - 0.13 * (plate.middle[1] + 1.0) - 0.06 * chance(plate.n + 90);
        look.there *= smooth(0.0, 0.1, since);
        look.light = look.light.max(1.0 - smooth(0.08, 0.3, since));
        look.out += 0.9 * (1.0 - smooth(-0.05, 0.22, since));
    }
    plates(d, &space, act.color, &all);
    // All of it is there: a wave of light goes out.
    let wave = (made - 0.84) / 0.3;
    if (0.0..1.0).contains(&wave) {
        let color = shine(act.color, 0.5 * (1.0 - wave).powi(2));
        d.halo(middle, size * (0.2 + 1.2 * wave), size * 0.25, (0.0, 1.0), |_| color);
    }
    drawing
}

#[cfg(test)]
mod tests {
    use super::*;

    fn orb() -> egui::Rect {
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::splat(116.0))
    }

    /// Goes through these states, each for so many pictures, 60 in a second, and looks at every step.
    fn walk(states: &[(Mood, usize)]) -> Life {
        let (mut life, mut t) = (Life::default(), 0.0);
        for (mood, pictures) in states {
            // The first picture of a new state is the last one of the old.
            if life.last.is_some() {
                let before = life.picture(orb(), 2.0).mesh;
                let after = life.draw(*mood, t, orb(), 2.0).mesh;
                assert!(before == after, "a jump to {mood:?}");
            }
            for _ in 0..*pictures {
                let (turn, before) = (life.turn, life.plates());
                t += 1.0 / 60.0;
                life.go(*mood, t);
                let turned = (life.turn - turn) * 60.0;
                assert!((-0.001..1.26).contains(&turned), "never faster than when he thinks, never back: {turned}");
                if before.is_empty() {
                    continue;
                }
                for ((plate, old), new) in shell().iter().zip(before).zip(life.plates()) {
                    let way = plus(new.0.of(plate.middle), times(old.0.of(plate.middle), -1.0));
                    assert!(dot(way, way).sqrt() < 0.12, "a plate jumps on the way to {mood:?}: {way:?}");
                }
            }
        }
        life
    }

    /// The one of the start and the one in the side panel, where that one begins.
    #[test]
    fn he_arrives_as_he_is_in_his_place() {
        let (big, small) =
            (start(2.0, 0.0, (orb().center(), 58.0), 2.0).mesh, Life::default().draw(Mood::Idle, 5.0, orb(), 2.0).mesh);
        assert_eq!((big.vertices.len(), &big.indices), (small.vertices.len(), &small.indices));
        assert!(big.vertices.iter().zip(&small.vertices).all(|(a, b)| a.pos.distance(b.pos) < 0.01));
    }

    #[test]
    fn he_powers_up_from_nothing() {
        let light = |made: f32| {
            let mesh = start(made, 2.0, (orb().center(), 250.0), 1.0).mesh;
            assert!(mesh.is_valid() && mesh.vertices.iter().all(|v| v.pos.is_finite()));
            mesh.vertices.iter().filter(|v| v.color != Color32::TRANSPARENT).count()
        };
        let steps: Vec<_> = [0.0, 0.2, 0.4, 0.6, 0.8].map(light).into();
        assert!(steps[0] < 100 && steps.is_sorted_by(|a, b| a < b), "{steps:?}");
    }

    #[test]
    fn he_goes_from_each_state_into_each_other_without_a_jump() {
        for from in Mood::ALL {
            for to in Mood::ALL.into_iter().filter(|to| *to != from) {
                let life = walk(&[(from, 170), (to, 90)]);
                assert!(!life.moves(), "{from:?} to {to:?} is over");
            }
        }
    }

    #[test]
    fn he_does_not_jump_when_the_states_change_quickly() {
        let mut states = Vec::new();
        for n in 0..120 {
            let mood = Mood::ALL[(chance(n + 3) * 14.99) as usize];
            if states.last().is_none_or(|(last, _)| *last != mood) {
                states.push((mood, 1 + (chance(n + 700) * 40.0) as usize));
            }
        }
        assert!(walk(&states).layers.len() < 90);
    }

    #[test]
    fn he_goes_on_from_where_he_was_after_a_pause() {
        let mut life = walk(&[(Mood::Thinking, 100)]);
        let turn = life.turn;
        // The clock of the app has started again, then nobody saw him for an hour.
        life.go(Mood::Thinking, 0.0);
        assert_eq!(life.turn, turn);
        life.go(Mood::Thinking, 3600.0);
        assert!(life.turn - turn < 0.4);
    }
}
