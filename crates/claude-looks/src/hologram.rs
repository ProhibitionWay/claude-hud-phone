//! Jarvis as light in space: a bright knot, sweeps and rings of circuits, each with its own axis, way and speed. Around him,
//! not all the way, a shell of plates one sees through. He shows with his speed what Claude does, the shell with a movement of
//! its own for each. All is calculated for each picture (`docs/JARVIS.md`).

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

struct Him {
    /// How far his rings have turned.
    turn: f32,
    strength: f32,
    /// All of it in this colour instead of his own.
    tint: Option<Color32>,
    size: f32,
    /// Where his middle is.
    at: egui::Vec2,
    /// How much of his pieces is out of place.
    torn: f32,
    t: f32,
}

impl Him {
    fn new(t: f32, speed: f32, strength: f32) -> Him {
        Him { turn: t * speed, strength, tint: None, size: 1.0, at: vec2(0.0, 0.0), torn: 0.0, t }
    }

    fn draw(&self, d: &mut Drawing, all: &Space) {
        let space = Space { middle: all.middle + self.at * all.size, size: all.size * self.size };
        let (turn, t) = (self.turn, self.t);
        let lit = |heat: f32, strength: f32| {
            let color = match self.tint {
                Some(tint) => tint.lerp_to_gamma(Color32::WHITE, 0.35 * heat),
                None => gold(heat),
            };
            shine(color, strength * self.strength)
        };
        // The knot in the middle: loops that go through each other.
        d.glow(space.middle, space.size * 0.6, lit(0.35, 1.0), 0.5);
        d.glow(space.middle, space.size * 0.2, lit(0.9, 1.0), 0.75);
        for n in 0..9_u32 {
            let way = if n % 2 == 0 { 1.0 } else { -1.0 };
            let pose = Pose::STILL
                .then(2, turn * way * (0.5 + 0.35 * chance(n)))
                .then(0, chance(n + 20) + turn * way * 0.23)
                .then(1, chance(n + 40) - turn * way * 0.31);
            let r = 0.075 + 0.016 * n as f32;
            let off = 0.03 * (chance(n + 60) - 0.5);
            space.arc(d, &pose, (r, off), (0.0, 0.8), 0.014, |p| lit(1.0 - 0.06 * n as f32, 0.9 * (0.25 + 0.75 * p)));
        }
        // Two sweeps against each other, bright at the head.
        for (r, tilt, side, speed, long) in [(0.35, 0.1, 0.13, 0.55, 0.62), (0.43, -0.16, 0.05, -0.42, 0.55)] {
            let pose =
                Pose::STILL.then(2, turn * speed).then(0, tilt + turn * 0.05).then(1, side - turn * speed * 0.21);
            let head = |p: f32| if speed > 0.0 { p } else { 1.0 - p };
            for (off, wide, strength) in [(0.0, 0.03, 0.95), (0.022, 0.012, 0.6), (-0.02, 0.012, 0.45)] {
                space.arc(d, &pose, (r, off), (0.0, long), wide, |p| {
                    lit(0.35 + 0.5 * head(p), strength * head(p).powf(1.3))
                });
            }
            space.arc(d, &pose, (r, 0.0), (0.0, long), 0.12, |p| lit(0.3, 0.14 * head(p)));
        }
        // Rings of circuits. Each turns its own way, and so does its axis.
        let rings = [
            // Radius, how wide, pieces, axis: tilted and to the side, speed, speed of the axis.
            (0.665, 0.11, 130, 0.045, 0.05, 0.22, 0.016),
            (0.55, 0.06, 70, 0.2, -0.06, -0.34, -0.03),
            (0.48, 0.045, 48, -0.11, 0.21, 0.46, 0.038),
        ];
        for (k, (r, wide, pieces, tilt, side, speed, sways)) in rings.into_iter().enumerate() {
            let k = k as u32 * 1000 + 7;
            let sway = 0.035 * (turn * sways * 25.0).sin();
            let pose = Pose::STILL.then(2, turn * speed).then(0, tilt + sway).then(1, side + turn * sways);
            for n in 0..pieces {
                let c = |m: u32| chance(k + n * 13 + m);
                let from = (n as f32 + 0.5 * c(0)) / pieces as f32;
                let long = (0.35 + 0.75 * c(1)) / pieces as f32;
                // Some go out and come back.
                let blink = 0.55 + 0.45 * (t * (1.0 + 3.0 * c(2)) + 40.0 * c(3)).sin();
                let torn =
                    if self.torn > 0.0 { self.torn * (chance(k + n + (t * 9.0) as u32 * 77) - 0.5) } else { 0.0 };
                let at = r + wide * (c(4) - 0.5) + torn;
                let (off, step) = (wide * 0.9 * (c(5) - 0.5), wide * if c(6) < 0.5 { 0.45 } else { -0.45 });
                let color = lit(0.25 + 0.75 * c(7) * blink, 0.45 + 0.55 * blink);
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
                space.arc(d, &pose, (r + off * wide, 0.0), (0.0, 1.0), 0.008, |_| lit(0.25, strength));
            }
            space.arc(d, &pose, (r, 0.0), (0.0, 1.0), wide * 2.4, |_| lit(0.3, 0.17));
        }
        // A piece of a ladder, the other way round again.
        let pose = Pose::STILL.then(2, -turn * 0.13).then(0, 0.03).then(1, -0.07 - turn * 0.011);
        for (r, strength) in [(0.725, 0.6), (0.8, 0.8)] {
            space.arc(d, &pose, (r, 0.0), (0.0, 0.36), 0.01, |_| lit(0.45, strength));
        }
        for n in 0..=16_u32 {
            let turn = n as f32 / 16.0 * 0.36;
            let (from, to) = (0.725 - 0.03 * chance(n + 300), 0.8 + 0.04 * chance(n + 330));
            let ends = [round(from, turn, 0.0), round(to, turn, 0.0)].map(|v| pose.of(v));
            space.line(d, 0.011, ends.into_iter().map(|v| (v, lit(0.5, 0.75))));
        }
        // Lines of data that drift through him, all level.
        for n in 0..34_u32 {
            let c = |m: u32| chance(900 + n * 7 + m);
            let r = 0.18 + 0.36 * c(0);
            let way = if c(1) < 0.5 { 1.0 } else { -1.0 };
            let pose = Pose::STILL.then(0, 0.25).then(1, c(2) + turn * way * (0.12 + 0.2 * c(3)));
            let blink = (0.5 + 0.5 * (t * (1.5 + 3.0 * c(4)) + 30.0 * c(5)).sin()).powi(2);
            space.arc(d, &pose, (r, 0.8 * (c(6) - 0.5)), (0.0, 0.03 + 0.07 * c(5)), 0.01, |_| {
                lit(0.4, 0.15 + 0.6 * blink)
            });
        }
    }
}

/// How one plate is: how much of it is there, how full of light, and how far from its place.
#[derive(Clone, Copy)]
struct Look {
    there: f32,
    light: f32,
    out: f32,
}

/// Draws the shell. `of` gets each plate and where its middle is now.
fn plates(
    d: &mut Drawing,
    space: &Space,
    color: Color32,
    pose: impl Fn(&Plate) -> Pose,
    of: impl Fn(&Plate, Vec3) -> Look,
) {
    let hot = color.lerp_to_gamma(Color32::WHITE, 0.35);
    for plate in shell() {
        let pose = pose(plate);
        let middle = pose.of(plate.middle);
        let look = of(plate, middle);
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

/// The picture at `t` seconds.
pub fn draw(mood: Mood, t: f32, orb: egui::Rect, pixels_per_point: f32) -> Drawing {
    let mut drawing = Drawing::new(pixels_per_point);
    let d = &mut drawing;
    let space = Space { middle: orb.center(), size: orb.width() / 2.0 };
    let color = mood.color();
    let wave = |speed: f32| 0.5 + 0.5 * (t * speed).sin();
    // The shell, a little tilted, after so many turns.
    let around = |turn: f32| Pose::STILL.then(1, turn).then(0, 0.05).then(2, 0.04);
    let is = |there: f32, light: f32, out: f32| Look { there, light, out };
    match mood {
        // Only a few plates, that hang still around his embers.
        Mood::Offline => {
            let mut him = Him::new(0.0, 0.0, 0.35);
            him.tint = Some(Color32::from_rgb(110, 125, 150));
            him.draw(d, &space);
            plates(d, &space, color, |_| around(0.07), |p, _| is(partly(p) * 0.8, 0.0, 0.0));
        }
        // It goes round slowly, and now and then a light runs over it.
        Mood::Idle => {
            Him::new(t, 0.22, 0.85).draw(d, &space);
            let light = (t % 6.0) / 1.6 * 2.4 - 1.2;
            plates(
                d,
                &space,
                color,
                |_| around(t * 0.02),
                |p, at| {
                    let near = 1.0 - ((at[0] + at[1] * 0.4 - light).abs() / 0.3).min(1.0);
                    is(partly(p), 0.06 + 0.4 * near, 0.0)
                },
            );
        }
        // One bright piece on its way around him.
        Mood::Background => {
            Him::new(t, 0.3, 0.85).draw(d, &space);
            let there = Pose::STILL.then(1, t * 0.16).then(2, 0.07).of([0.0, 0.0, 1.0]);
            plates(
                d,
                &space,
                color,
                |_| around(t * 0.02),
                |p, at| {
                    let near = smooth(0.72, 0.97, dot(at, there));
                    is(partly(p).max(near), 0.03 + 0.97 * near, 0.09 * near)
                },
            );
        }
        // Waves from the top to the bottom.
        Mood::Waiting => {
            Him::new(t, 0.45, 0.7 + 0.3 * wave(3.0)).draw(d, &space);
            plates(
                d,
                &space,
                color,
                |_| around(t * 0.04),
                |p, at| {
                    let wave = tail(-at[1] * 0.5, -t * 0.55, 0.75);
                    is(partly(p), 0.9 * wave, 0.05 * wave)
                },
            );
        }
        // Two halves turn against each other, and thoughts light up all over.
        Mood::Thinking => {
            Him::new(t, 1.25, 0.85 + 0.15 * wave(4.0)).draw(d, &space);
            let half = |p: &Plate| if p.middle[1] > 0.0 { 1.0 } else { -1.0 };
            plates(
                d,
                &space,
                color,
                |p| around(half(p) * t * 0.11 + 0.3 * half(p)),
                |p, _| {
                    let beat = t * 1.7 + 7.0 * chance(p.n + 70);
                    let new = chance(p.n * 31 + beat as u32);
                    let light = if new < 0.3 { 1.0 - beat.fract() } else { 0.0 };
                    is(partly(p).max(light), 0.05 + 0.95 * light, 0.05 * half(p) * p.middle[1].signum() + 0.04 * light)
                },
            );
        }
        // A belt that moves as a voice does.
        Mood::Writing => {
            Him::new(t, 0.6, 0.75 + 0.25 * wave(7.0)).draw(d, &space);
            plates(
                d,
                &space,
                color,
                |_| around(t * 0.03),
                |p, at| {
                    let x = at[0] * 3.0;
                    let loud = ((x * 1.9 + t * 7.0).sin() * (x * 0.8 - t * 3.3).sin()).abs();
                    // The higher, the louder it has to be.
                    let light = smooth(0.0, 0.35, 0.15 + 0.9 * loud - at[1].abs());
                    is(partly(p).max(light), 0.85 * light, 0.1 * loud * light)
                },
            );
        }
        // A narrow light searches all around him, and what it has seen stays lit for a while.
        Mood::Reading => {
            Him::new(t, 0.35, 0.8).draw(d, &space);
            let head = t * 0.33;
            plates(
                d,
                &space,
                color,
                |_| around(0.0),
                |p, at| {
                    let turn = at[0].atan2(at[2]) / std::f32::consts::TAU;
                    let light = tail(turn, head, 0.45);
                    is(partly(p).max(light * 1.4), light, 0.0)
                },
            );
            let pose = around(head);
            let beam = (0..=24).map(|n| {
                let (sin, cos) = ((n as f32 / 24.0 - 0.5) * std::f32::consts::PI).sin_cos();
                (times(pose.of([0.0, sin, cos]), SHELL), color.gamma_multiply(cos.clamp(0.0, 1.0).sqrt()))
            });
            space.line(d, 0.03, beam);
        }
        // The shell is made anew, plate by plate from below, each from far out into its place.
        Mood::Editing => {
            Him::new(t, 0.4, 0.9).draw(d, &space);
            let way = (t * 0.36).fract() * 3.1 - 1.25;
            plates(
                d,
                &space,
                color,
                |_| around(t * 0.03),
                |p, at| {
                    let since = way - at[1] - 0.25 * chance(p.n + 90);
                    let there = smooth(0.0, 0.3, since) * smooth(1.85, 1.5, way);
                    is(there, smooth(0.9, 0.1, since), 0.14 * (1.0 - smooth(0.0, 0.4, since)))
                },
            );
            if (-0.95..0.95).contains(&way) {
                let r = (1.0 - way * way).sqrt() * SHELL;
                let level = Pose::STILL.then(0, 0.25);
                space.arc(d, &level, (r, way * SHELL), (0.0, 1.0), 0.02, |_| color);
            }
        }
        // He strikes, and each time the shell gives way and comes back, from the front to the back.
        Mood::Running => {
            let beat = (t * 1.25).fract();
            Him::new(t, 0.8, 0.75 + 0.25 * (1.0 - beat)).draw(d, &space);
            let r = 0.1 + 0.8 * (beat / 0.4);
            if r < 0.95 {
                d.halo(space.middle, space.size * r, space.size * 0.22, (0.0, 1.0), |_| shine(color, 0.45 * r));
            }
            plates(
                d,
                &space,
                color,
                |_| around(t * 0.03),
                |p, at| {
                    let since = (beat - 0.32 - 0.16 * (1.0 - at[2])).rem_euclid(1.0);
                    let hit = (1.0 - since / 0.45).max(0.0) * smooth(0.0, 0.06, since);
                    is(partly(p).max(0.7 * hit), 0.04 + 0.9 * hit, 0.13 * hit)
                },
            );
        }
        // The shell has come apart in four, and each goes its own way around him.
        Mood::Agents => {
            Him::new(t, 0.5, 0.75 + 0.25 * wave(3.0)).draw(d, &space);
            let four = [[1.0, 1.0, 1.0], [-1.0, -1.0, 1.0], [-1.0, 1.0, -1.0], [1.0, -1.0, -1.0]].map(unit);
            let mine = |p: &Plate| {
                let near = |k: &usize| dot(p.middle, four[*k]);
                (0..4).max_by(|a, b| near(a).total_cmp(&near(b))).unwrap_or(0)
            };
            let pose = |p: &Plate| match mine(p) {
                0 => around(t * 0.13),
                1 => around(-t * 0.1),
                2 => Pose::STILL.then(0, t * 0.09).then(2, 0.1),
                _ => Pose::STILL.then(0, -t * 0.12).then(2, -0.1),
            };
            plates(d, &space, color, pose, |p, _| {
                let k = mine(p);
                let near = dot(p.middle, four[k]);
                let light = 0.5 + 0.5 * (t * 3.0 + 1.6 * k as f32).sin();
                is(smooth(0.8, 0.86, near), 0.25 + 0.65 * light * smooth(0.85, 1.0, near), 0.06)
            });
        }
        // Belts that turn step by step, each against the next, as in a clockwork.
        Mood::Working => {
            Him::new(t, 0.6, 0.9).draw(d, &space);
            let belt = |p: &Plate| ((p.middle[1] + 1.0) * 2.5).min(4.0) as i32;
            let step = (t * 1.1).floor() + smooth(0.0, 0.45, (t * 1.1).fract());
            let moves = 1.0 - smooth(0.3, 0.6, (t * 1.1).fract());
            let pose = |p: &Plate| around(if belt(p) % 2 == 0 { step } else { -step } * 0.0625);
            plates(d, &space, color, pose, |p, _| {
                let tooth = if belt(p) % 2 == 0 { 0.12 } else { 0.45 };
                is(partly(p).max(if belt(p) == 2 { 0.9 } else { 0.0 }), tooth + 0.4 * moves * tooth, 0.0)
            });
        }
        // The shell closes and presses all together.
        Mood::Compacting => {
            let beat = (t * 0.5).fract();
            let (press, gone) = (smooth(0.1, 0.72, beat), smooth(0.82, 1.0, beat));
            let mut him = Him::new(t, 0.9, 0.8 + 0.2 * press);
            him.size = 1.0 - 0.42 * press * (1.0 - gone);
            him.draw(d, &space);
            plates(
                d,
                &space,
                color,
                |_| around(t * 0.06),
                |p, _| {
                    let there =
                        partly(p).max(smooth(0.0, 0.35, beat)) * (1.0 - gone).max(partly(p) * smooth(0.9, 1.0, beat));
                    is(there, 0.05 + 0.75 * press * (1.0 - gone), -0.38 * press * (1.0 - gone))
                },
            );
        }
        // Torn: plates jump out of place and go out, other ones each time.
        Mood::Retrying => {
            let step = (t * 7.0) as u32;
            let mut him = Him::new(t, 0.5, 0.9);
            him.tint = Some(color);
            him.torn = 0.16;
            him.at = vec2(0.05 * (chance(step + 5) - 0.5), 0.0);
            him.draw(d, &space);
            plates(
                d,
                &space,
                color,
                |_| around(t * 0.02),
                |p, _| {
                    let c = chance(p.n * 17 + step * 101);
                    is(
                        if c < 0.35 { 0.0 } else { partly(p).max((c - 0.8) * 5.0) },
                        (c - 0.75) * 4.0,
                        if c > 0.85 { 0.13 } else { 0.0 },
                    )
                },
            );
        }
        // The shell opens in front as an eye does: he looks at the owner, blinks, and glances at the question.
        Mood::Asking => {
            let (open, side) = look(t);
            let mut him = Him::new(t, 0.45, 1.0);
            him.size = 0.72;
            him.at = vec2(side * 0.45, 0.0);
            him.draw(d, &space);
            let ahead = unit([side * 1.3, 0.0, 1.0]);
            let wide = 0.96 - 0.4 * open;
            plates(
                d,
                &space,
                color,
                |_| around(0.0),
                |_, at| {
                    let near = dot(at, ahead);
                    let rim = 1.0 - ((near - wide + 0.12).abs() / 0.24).min(1.0);
                    is(smooth(wide + 0.04, wide - 0.05, near), 0.1 + rim * (0.6 + 0.4 * wave(4.2)), 0.05 * rim)
                },
            );
        }
        // A clock: the shell fills up, once around.
        Mood::Limit => {
            Him::new(t, 0.08, 0.5).draw(d, &space);
            let now = (t / 12.0).fract();
            plates(
                d,
                &space,
                color,
                |_| around(0.0),
                |_, at| {
                    let turn = (at[0].atan2(at[1]) / std::f32::consts::TAU).rem_euclid(1.0);
                    let far = at[2].abs() < 0.8;
                    let light = if turn < now { 0.35 + 0.6 * tail(turn, now, 0.12) } else { 0.0 };
                    is(if far { 1.0 } else { 0.0 }, light, 0.0)
                },
            );
        }
    }
    drawing
}
