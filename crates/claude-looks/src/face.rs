//! The face of the look "Night City", in the place of Jarvis: a woman of light, of few flat pieces as an early hologram, who
//! shows what Claude does. At the start her lines come together, and with the side panel open they then fly into her place.

use crate::{
    jarvis::{self, Mood, comet},
    theme,
    vector::{Drawing, on_circle, shine},
};
use egui::{Color32, Mesh, Pos2, Rect, Vec2, pos2, vec2};

/// Lines from top to bottom, in the side panel and at the start.
const LINES: usize = 50;
const MANY: usize = 92;
/// Top and bottom of what is drawn; 1 is the edge of her place.
const TOP: f32 = -0.94;
const BOTTOM: f32 = 1.0;

/// Always the same number from 0 to 1 for the same two.
fn noise(a: u32, b: u32) -> f32 {
    let n = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA6B);
    let n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    ((n ^ (n >> 13)) & 0xFFFF) as f32 / 65535.0
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let n = ((x - from) / (to - from)).clamp(0.0, 1.0);
    n * n * (3.0 - 2.0 * n)
}

/// How she holds her head and what she does with it.
#[derive(Clone, Copy)]
struct Pose {
    /// To the right and down, from -1 to 1.
    turn: Vec2,
    /// Where the eyes look, in the same way.
    gaze: Vec2,
    /// The eyes, 0 to 1, and the mouth.
    open: f32,
    mouth: f32,
    light: f32,
}

const AHEAD: Pose = Pose { turn: Vec2::ZERO, gaze: Vec2::ZERO, open: 1.0, mouth: 0.0, light: 1.0 };

/// The right half of her, `x` to the side, `y` down, `z` to the front; the left one is the same. First the points in the
/// middle, then the others.
const POINTS: [[f32; 3]; 58] = [
    // 0: from the forehead down to the chin.
    [0.0, -0.74, 0.14],
    [0.0, -0.42, 0.34],
    [0.0, -0.2, 0.36],
    [0.0, -0.08, 0.35],
    [0.0, 0.12, 0.47],
    [0.0, 0.17, 0.39],
    [0.0, 0.262, 0.41],
    [0.0, 0.31, 0.4],
    [0.0, 0.37, 0.405],
    [0.0, 0.43, 0.35],
    [0.0, 0.54, 0.35],
    [0.0, 0.6, 0.25],
    // 12: forehead and brow.
    [0.2, -0.68, 0.08],
    [0.2, -0.4, 0.28],
    [0.085, -0.205, 0.34],
    [0.2, -0.255, 0.29],
    [0.325, -0.2, 0.13],
    [0.36, -0.42, 0.0],
    // 18: around the eye.
    [0.065, -0.085, 0.27],
    [0.165, -0.15, 0.27],
    [0.27, -0.095, 0.18],
    [0.165, -0.04, 0.27],
    // 22: nose, cheek, jaw.
    [0.05, 0.13, 0.36],
    [0.16, 0.06, 0.33],
    [0.28, 0.04, 0.24],
    [0.38, -0.05, 0.0],
    [0.365, 0.18, -0.02],
    [0.28, 0.37, 0.08],
    [0.17, 0.22, 0.3],
    // 29: mouth and chin.
    [0.115, 0.296, 0.32],
    [0.04, 0.255, 0.405],
    [0.13, 0.515, 0.25],
    [0.055, 0.585, 0.26],
    [0.24, 0.28, 0.21],
    // 34: hair, from the crown along the outside to the tips, and back along the face.
    [0.0, -0.9, -0.05],
    [0.24, -0.84, -0.1],
    [0.42, -0.62, -0.15],
    [0.505, -0.3, -0.2],
    [0.52, 0.05, -0.2],
    [0.56, 0.4, -0.18],
    [0.5, 0.74, -0.1],
    [0.36, 0.84, 0.0],
    [0.29, 0.55, 0.06],
    [0.34, 0.2, 0.1],
    [0.355, -0.1, 0.16],
    [0.285, -0.39, 0.24],
    [0.0, -0.6, 0.25],
    [0.4, -0.4, 0.06],
    [0.45, 0.1, 0.04],
    [0.43, 0.5, 0.04],
    // 50: neck and shoulders.
    [0.0, 0.56, 0.06],
    [0.14, 0.48, 0.0],
    [0.13, 0.78, 0.02],
    [0.0, 0.8, 0.12],
    [0.34, 0.95, -0.05],
    [0.0, 0.96, 0.08],
    [0.13, 0.62, 0.06],
    [0.18, -0.545, 0.25],
];
/// So many of them are in the middle at the start of the list.
const HAIR: usize = 34;

/// The pieces, those behind first.
const PIECES: [[usize; 3]; 71] = [
    [50, 51, 56],
    [50, 56, 53],
    [56, 52, 53],
    [53, 52, 55],
    [52, 54, 55],
    [0, 12, 1],
    [12, 13, 1],
    [1, 13, 14],
    [1, 14, 2],
    [13, 15, 14],
    [13, 17, 15],
    [12, 17, 13],
    [17, 16, 15],
    [2, 14, 3],
    [14, 18, 3],
    [14, 15, 19],
    [14, 19, 18],
    [15, 20, 19],
    [15, 16, 20],
    [16, 25, 20],
    [17, 25, 16],
    [18, 19, 21],
    [19, 20, 21],
    [3, 18, 22],
    [3, 22, 4],
    [4, 22, 5],
    [18, 23, 22],
    [18, 21, 23],
    [21, 24, 23],
    [21, 20, 24],
    [20, 25, 24],
    [23, 24, 28],
    [24, 33, 28],
    [24, 26, 33],
    [24, 25, 26],
    [22, 23, 28],
    [5, 22, 30],
    [5, 30, 6],
    [22, 28, 29],
    [22, 29, 30],
    [33, 26, 27],
    [28, 33, 29],
    [33, 27, 31],
    [33, 31, 29],
    [6, 30, 7],
    [30, 29, 7],
    [7, 29, 8],
    [8, 29, 9],
    [9, 29, 31],
    [9, 31, 10],
    [10, 31, 32],
    [10, 32, 11],
    [34, 35, 46],
    [35, 57, 46],
    [35, 36, 57],
    [57, 36, 45],
    [36, 47, 45],
    [36, 37, 47],
    [45, 47, 44],
    [47, 37, 38],
    [47, 38, 48],
    [47, 48, 44],
    [44, 48, 43],
    [48, 38, 39],
    [48, 39, 49],
    [48, 49, 43],
    [43, 49, 42],
    [49, 39, 40],
    [49, 40, 41],
    [49, 41, 42],
    [45, 44, 17],
];
/// The first of the hair among them. The lips are a little lighter.
const LOCKS: usize = 52;
const LIPS: std::ops::Range<usize> = 44..47;

/// One flat piece on screen, in parts of her size.
struct Piece {
    at: [Pos2; 3],
    color: Color32,
}

impl Pose {
    /// Where a point of her is when she turns, and how far in front.
    fn place(&self, [x, y, z]: [f32; 3], side: f32) -> [f32; 3] {
        let ((sin, cos), (down, level)) = ((self.turn.x * 0.42).sin_cos(), (self.turn.y * 0.24).sin_cos());
        let (x, z) = (x * side * cos + z * sin, z * cos - x * side * sin);
        [x, y * level + z * down, z * level - y * down]
    }

    /// The point with this number; some go down when she opens her mouth.
    fn point(&self, n: usize, side: f32) -> [f32; 3] {
        let [x, y, z] = POINTS[n];
        let open = match n {
            8..=11 | 31 | 32 => 0.05 * self.mouth,
            29 => 0.012 * self.mouth,
            _ => 0.0,
        };
        self.place([x, y + open, z], side)
    }

    /// All pieces, with the light on each: from the left and above in her own colour, and from the right in another.
    fn pieces(&self, color: Color32, other: Color32) -> Vec<Piece> {
        let one = |(n, piece): (usize, &[usize; 3]), side: f32| {
            let [a, b, c] = piece.map(|p| self.point(p, side));
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let across = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let long = across.iter().map(|k| k * k).sum::<f32>().sqrt().max(1e-6) * across[2].signum();
            let [nx, ny, nz] = across.map(|k| k / long);
            let hair = n >= LOCKS;
            let main = (-0.42 * nx - 0.5 * ny + 0.76 * nz).max(0.0);
            let rim = (0.85 * nx - 0.12 * ny + 0.08 * nz).max(0.0);
            // Each lock a little different.
            let own = if hair { 0.62 + 0.3 * noise(n as u32, side as i32 as u32) } else { 1.0 };
            let low = 1.0 - smooth(0.55, 0.98, (a[1] + b[1] + c[1]) / 3.0);
            let base = if hair { 0.12 } else { 0.3 };
            let light = (base + 0.72 * main.powf(1.6)) * own * low + if LIPS.contains(&n) { 0.16 } else { 0.0 };
            // As in a hologram the colour runs over: hers, violet, then the other one.
            let violet =
                Color32::from_rgb(158, 96, 255).lerp_to_gamma(color, if self.light > 0.55 { 0.0 } else { 0.7 });
            let own = if hair { color.lerp_to_gamma(violet, 0.35) } else { color };
            let over = (1.25 * rim).min(1.0) * 1.7;
            let seen = own.lerp_to_gamma(violet, over.min(1.0)).lerp_to_gamma(other, (over - 1.0).clamp(0.0, 0.6));
            let seen = seen.lerp_to_gamma(Color32::WHITE, 0.5 * smooth(0.62, 1.0, light));
            let color = seen.gamma_multiply((light + 0.45 * rim * low).min(1.0) * self.light);
            Piece { at: [a, b, c].map(|p| pos2(p[0], p[1])), color }
        };
        PIECES.iter().enumerate().flat_map(|p| [one(p, -1.0), one(p, 1.0)]).collect()
    }

    /// The edges of the pieces, each once: from, to, and how strong.
    fn edges(&self) -> Vec<(Pos2, Pos2, f32)> {
        let mut all: Vec<(usize, usize)> =
            PIECES.iter().flat_map(|&[a, b, c]| [(a, b), (b, c), (c, a)]).map(|(a, b)| (a.min(b), a.max(b))).collect();
        all.sort_unstable();
        all.dedup();
        let both = all.into_iter().flat_map(|(a, b)| [(a, b, -1.0), (a, b, 1.0)]);
        both.map(|(a, b, side)| {
            let ([ax, ay, _], [bx, by, _]) = (self.point(a, side), self.point(b, side));
            let strong = if a >= HAIR { 0.3 } else { 0.2 };
            (pos2(ax, ay), pos2(bx, by), strong * (1.0 - smooth(0.5, 0.95, (ay + by) / 2.0)))
        })
        .collect()
    }
}

/// From where to where a piece reaches at a height.
fn across(at: &[Pos2; 3], y: f32) -> (f32, f32) {
    let mut all = (f32::MAX, f32::MIN);
    for (a, b) in [(at[0], at[1]), (at[1], at[2]), (at[2], at[0])] {
        let (a, b) = if a.y <= b.y { (a, b) } else { (b, a) };
        if (a.y..=b.y).contains(&y) {
            let x = a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y).max(1e-6);
            all = (all.0.min(x), all.1.max(x));
        }
    }
    all
}

/// What happens to a line: moved to the side, and how much of it is left.
type Line<'a> = &'a dyn Fn(usize, f32) -> (f32, f32);

/// All her lines, and the eyes.
struct Her<'a> {
    middle: Pos2,
    size: f32,
    lines: usize,
    color: Color32,
    eyes: Color32,
    pose: Pose,
    line: Line<'a>,
}

impl Her<'_> {
    fn draw(&self, d: &mut Drawing) {
        let high = (BOTTOM - TOP) / self.lines as f32;
        let on = |x: f32, y: f32| self.middle + vec2(x, y) * self.size;
        let line_of = |y: f32| ((y - TOP) / high).floor().clamp(0.0, self.lines as f32 - 1.0) as usize;
        let lines: Vec<(f32, f32)> = (0..self.lines).map(|n| (self.line)(n, TOP + (n as f32 + 0.5) * high)).collect();
        // Light around her, as from a projector.
        let whole = lines.iter().map(|l| l.1.min(1.0)).sum::<f32>() / self.lines as f32 * self.pose.light;
        d.glow(self.middle, self.size * 0.95, self.color, 0.16 * whole);
        let other = theme::eye();
        for piece in self.pose.pieces(self.color, other) {
            let ys = piece.at.map(|p| p.y);
            let (top, bottom) = (ys[0].min(ys[1]).min(ys[2]), ys[0].max(ys[1]).max(ys[2]));
            for (n, &(off, left)) in lines.iter().enumerate().take(line_of(bottom) + 1).skip(line_of(top)) {
                if left <= 0.01 {
                    continue;
                }
                let from = TOP + n as f32 * high;
                // Each line is brighter in its middle, and one goes over into the next.
                let color = piece.color.lerp_to_gamma(Color32::WHITE, (0.7 * (left - 1.0)).clamp(0.0, 0.6));
                let mut ys = [from, from + high / 2.0, from + high, ys[0], ys[1], ys[2]];
                ys.iter_mut().for_each(|y| *y = y.clamp(from.max(top), (from + high).min(bottom)));
                ys.sort_unstable_by(f32::total_cmp);
                let rows = ys.map(|y| {
                    let strong = 1.0 - 0.38 * (2.0 * (y - from) / high - 1.0).abs();
                    let (a, b) = across(&piece.at, y);
                    (on(a + off, y), on(b + off, y), color.gamma_multiply(strong * left.min(1.0)))
                });
                d.slat(rows);
                // Out of line, its colours part.
                if off.abs() > 0.012 {
                    let to = vec2(-1.5 * off * self.size, 0.0);
                    d.slat(rows.map(|(a, b, _)| (a + to, b + to, shine(other, 0.12 * left.min(1.0)))));
                }
            }
        }
        // Fewer to be seen where she is small.
        let wire =
            self.color.lerp_to_gamma(Color32::WHITE, 0.55).gamma_multiply(if self.lines > LINES { 1.0 } else { 0.55 });
        for (a, b, strong) in self.pose.edges() {
            // In pieces, as they go with their lines.
            let parts = ((b.y - a.y).abs() / high).ceil().max(1.0) as usize;
            for k in 0..parts {
                let at = |k: usize| a + (b - a) * k as f32 / parts as f32;
                let (from, to) = (at(k), at(k + 1));
                let (off, left) = lines[line_of((from.y + to.y) / 2.0)];
                let color = wire.gamma_multiply(strong * left.min(1.0) * self.pose.light);
                d.line((on(from.x + off, from.y), on(to.x + off, to.y)), self.size * 0.009, (color, color));
            }
        }
        if self.pose.mouth > 0.05 {
            let [x, y, _] = self.pose.place([0.0, 0.32 + 0.02 * self.pose.mouth, 0.4], 1.0);
            let (off, left) = lines[line_of(y)];
            let (at, wide) = (on(x + off, y), 0.07 * self.size);
            let half = |k: f32| (1.0 - k * k).max(0.0).sqrt() * 0.026 * self.pose.mouth * self.size;
            let curve =
                (0..=16).map(|n| n as f32 / 8.0 - 1.0).map(|k| (at.x + k * wide, at.y - half(k), at.y + half(k)));
            d.between(curve, Color32::from_rgb(38, 8, 28).gamma_multiply(0.85 * left.min(1.0)));
        }
        for side in [-1.0, 1.0] {
            let [x, y, _] = self.eye_at(side);
            let (off, left) = lines[line_of(y)];
            self.eye(d, on(x + off, y), side, left.min(1.0) * self.pose.light);
        }
    }

    fn eye_at(&self, side: f32) -> [f32; 3] {
        self.pose.place([0.168, -0.09, 0.25], side)
    }

    /// Soft and calm: only light in the shape of an eye, with no white and no pupil.
    fn eye(&self, d: &mut Drawing, at: Pos2, side: f32, strong: f32) {
        let Pose { gaze, open, .. } = self.pose;
        if strong <= 0.01 {
            return;
        }
        let points = |from: f32, to: f32| (0..=24).map(move |n| from + (to - from) * n as f32 / 24.0);
        // The lower lid stays; closed, the upper one lies on it and both hang down in a soft bow.
        let x = |k: f32| at.x + (k * 0.085) * self.size;
        let low = |k: f32| at.y + (0.024 * (1.0 - k * k) - 0.008 * k * side) * self.size;
        let up = |k: f32| low(k) - 0.066 * open * (1.0 - k * k).powf(0.8) * self.size;
        let shape = |from: f32, to: f32| points(from, to).map(move |k| (x(k), up(k), low(k)));
        if open > 0.05 {
            d.glow(at, self.size * 0.15, self.eyes, 0.28 * strong * open);
            d.between(shape(-1.0, 1.0), self.eyes.gamma_multiply(0.5 * strong));
            let look = gaze.x * 0.4;
            let bright = self.eyes.lerp_to_gamma(Color32::WHITE, 0.45).gamma_multiply(0.85 * strong);
            d.between(shape((look - 0.42).max(-1.0), (look + 0.42).min(1.0)), bright);
        }
        let lid: Vec<Pos2> = points(-1.0, 1.0).map(|k| pos2(x(k), up(k))).collect();
        d.curve(&lid, self.size * 0.017, Color32::from_rgb(70, 14, 48).gamma_multiply(0.9 * strong));
    }
}

/// Lines that jump to the side, `strong` far: other ones in each moment.
fn torn(n: usize, step: u32, strong: f32, part: f32) -> f32 {
    let band = (n / 4) as u32;
    if noise(band, step) < part { (noise(band + 77, step) - 0.5) * 0.7 * strong } else { 0.0 }
}

/// Every some seconds the picture is bad for a moment.
fn burst(t: f32) -> bool {
    (t % 3.4) > 3.15
}

/// The picture at `t` seconds.
pub fn draw(mood: Mood, t: f32, place: Rect, pixels_per_point: f32) -> Drawing {
    let mut drawing = Drawing::new(pixels_per_point);
    let d = &mut drawing;
    let (m, size) = (place.center(), place.width() / 2.0 * 0.97);
    let color = mood.color();
    let lit = |strength: f32| color.gamma_multiply(strength);
    let part = |from: f32, to: f32| (size * from, size * to);
    let step = (t * 12.0) as u32;
    let wave = |speed: f32| (t * speed).sin();
    let edge = (m, size * 0.95, size * 0.045);
    let faint = |d: &mut Drawing| d.ring(m, size * 0.95, size * 0.012, lit(0.35));

    // Alive, but calm.
    let mut pose = Pose { turn: vec2(0.35 * wave(0.7), 0.12 * wave(1.1)), ..AHEAD };
    pose.gaze = pose.turn;
    // Half the time of a blink, every few seconds.
    let blink = |at: f32| 1.0 - (1.0 - (at - 0.12).abs() / 0.12).clamp(0.0, 1.0);
    pose.open = blink(t % 4.3);
    let mut tear = if burst(t) { 0.22 } else { 0.0 };
    let (mut missing, mut eyes, mut own) = (0.0, theme::eye(), theme::figure());
    match mood {
        // Still, but for a blink and a moment of bad reception.
        Mood::Idle => {
            let round = t % jarvis::REST;
            pose = Pose { open: blink(round - 0.2) * blink(round - 0.55), ..AHEAD };
            tear = if (0.9..1.25).contains(&round) { 0.26 } else { 0.0 };
        }
        // Her eyes follow a small light.
        Mood::Background => {
            let at = t * 0.2;
            let to = on_circle(Pos2::ZERO, 1.0, at).to_vec2();
            (pose.turn, pose.gaze) = (to * 0.35, to);
            faint(d);
            comet(d, edge, at, 0.2, at - 1.0, color);
            d.glow(on_circle(m, size * 0.95, at), size * 0.16, color, 0.7);
        }
        // Three lights chase each other.
        Mood::Waiting => {
            faint(d);
            for n in 0..3 {
                let at = t * 0.5 + n as f32 / 3.0;
                comet(d, edge, at, 0.22, at - 1.0, color);
            }
        }
        // She looks up, inside a broken ring that turns, and another against it.
        Mood::Thinking => {
            pose = Pose { turn: vec2(0.5 + 0.12 * wave(0.9), -0.75), gaze: vec2(0.6, -1.0), open: 0.62, ..pose };
            for n in 0..5 {
                let from = (n as f32 + t * 0.7) / 5.0;
                d.arc(m, part(0.93, 0.985), (from, from + 0.12), |_| lit(0.9));
            }
            for n in 0..3 {
                let from = (n as f32 - t * 0.9) / 3.0;
                d.arc(m, part(0.85, 0.875), (from, from + 0.2), |_| lit(0.55));
            }
        }
        // She speaks, and the sound goes out to both sides.
        Mood::Writing => {
            let loud = |t: f32| ((t * 11.0).sin() * (t * 4.3).sin()).abs();
            pose.mouth = loud(t);
            for n in 0..3 {
                let far = ((t * 1.1).fract() + n as f32) / 3.0;
                let strong = (4.0 * far).min(1.0) * (1.0 - far) * (0.35 + 0.65 * loud(t - far * 0.5));
                for turn in [0.25, 0.75] {
                    let r = 0.66 + 0.33 * far;
                    let turns = (turn - 0.035 - 0.03 * far, turn + 0.035 + 0.03 * far);
                    d.arc(m, part(r - 0.018, r + 0.018), turns, |_| lit(strong));
                }
            }
        }
        // Her eyes go along the lines, and a beam with them.
        Mood::Reading => {
            let way = (t * 0.55).fract();
            // Slowly there, quickly back.
            let x = if way < 0.85 { way / 0.85 } else { 1.0 - (way - 0.85) / 0.15 } * 2.0 - 1.0;
            pose = Pose { turn: vec2(0.3 * x, 0.35), gaze: vec2(x, 0.5), open: 0.8, ..pose };
            let half = (1.0 - (x * 0.8).powi(2)).sqrt() * 0.95;
            let beam = (m + vec2(x * 0.8, -half) * size, m + vec2(x * 0.8, half) * size);
            d.line_halo(beam, size * 0.3, lit(0.4));
            d.line(beam, size * 0.018, (lit(0.9), lit(0.9)));
            faint(d);
        }
        // Drawn below, over her.
        Mood::Editing | Mood::Working => pose.turn *= 0.4,
        // Rings go out from her.
        Mood::Running => {
            for n in 0..3 {
                let r = 0.45 + 0.55 * ((t * 1.1).fract() + n as f32) / 3.0;
                let strong = ((r - 0.45) / 0.15).clamp(0.0, 1.0) * ((1.0 - r) / 0.2).clamp(0.0, 1.0);
                d.halo(m, size * r, size * 0.16, (0.0, 1.0), |_| lit(0.4 * strong));
                d.ring(m, size * r, size * 0.03, lit(strong));
            }
        }
        // Small ones around her.
        Mood::Agents => {
            faint(d);
            for n in 0..4 {
                let at = on_circle(m, size * 0.92, n as f32 / 4.0 + t * 0.16);
                d.glow(at, size * 0.24, color, 0.5);
                d.square(at, size * 0.085, color);
                d.square(at, size * 0.04, Color32::from_rgb(20, 6, 16));
            }
        }
        // All goes in to her.
        Mood::Compacting => {
            pose = Pose { open: 0.35, light: 0.85 + 0.15 * wave(7.0), ..AHEAD };
            for n in 0..3 {
                let r = 0.4 + 0.58 * (n as f32 + 1.0 - (t * 1.1).fract()) / 3.0;
                let strong = ((r - 0.4) / 0.15).clamp(0.0, 1.0) * ((0.98 - r) / 0.1).clamp(0.0, 1.0);
                for k in 0..12 {
                    let from = k as f32 / 12.0 + (1.0 - r) * 0.25;
                    d.arc(m, part(r - 0.025, r + 0.025), (from, from + 0.05), |_| lit(strong));
                }
            }
        }
        // Hardly to be seen.
        Mood::Retrying => {
            (tear, missing) = (0.6, 0.22);
            (own, eyes) = (color, color);
        }
        // She looks at the owner, blinks, and glances at the question.
        Mood::Asking => {
            let (open, side) = jarvis::look(t);
            let side = side / 0.36;
            pose = Pose { turn: vec2(0.6 * side, 0.0), gaze: vec2(side, 0.0), open: 1.12 * open, ..AHEAD };
            tear = 0.0;
            eyes = color;
            // As around something that was found.
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let (corner, long) = (vec2(x * 0.84, y * 0.9), 0.2 + 0.03 * wave(4.0));
                for to in [vec2(-x * long, 0.0), vec2(0.0, -y * long)] {
                    let ends = (m + corner * size, m + (corner + to) * size);
                    d.line(ends, size * 0.035, (color, color));
                }
            }
        }
        // She rests, and a clock goes round.
        Mood::Limit => {
            pose = Pose { turn: vec2(0.0, 0.4), open: 0.0, light: 0.6, ..AHEAD };
            tear = 0.0;
            let at = t / 12.0;
            faint(d);
            d.arc(m, part(0.925, 0.985), (0.0, at.fract()), |_| lit(0.9));
            comet(d, edge, at, 0.08, at.floor(), color);
        }
        Mood::Offline => {
            pose = Pose { open: 0.0, light: 0.5, ..AHEAD };
            tear = 0.0;
            (own, eyes) = (color, color);
        }
    }
    // A line goes down and leaves her new behind it.
    let new = (mood == Mood::Editing).then(|| (t * 0.55).fract() * 2.5 - 1.2);
    let line = |n: usize, y: f32| {
        let gone = missing > 0.0 && noise(n as u32 / 2, step + 500) < missing;
        let seen = match new {
            Some(new) if y > new => 0.22,
            Some(new) => 1.0 + 0.7 * (1.0 - (new - y) / 0.35).max(0.0),
            None => 1.0,
        };
        (torn(n, step, tear, 0.4), if gone { 0.0 } else { seen })
    };
    let her = Her { middle: m, size: size * 0.94, lines: LINES, color: own, eyes, pose, line: &line };
    her.draw(d);
    if let Some(new) = new.filter(|n| n.abs() < 0.97) {
        let half = (1.0 - new * new).sqrt() * 0.95;
        let ends = (m + vec2(-half, new) * size, m + vec2(half, new) * size);
        d.line_halo(ends, size * 0.3, lit(0.5));
        d.line(ends, size * 0.035, (color, color));
    }
    if mood == Mood::Working {
        // An aim turns around one eye.
        let [x, y, _] = her.eye_at(1.0);
        let at = m + vec2(x, y) * her.size;
        for n in 0..3 {
            let from = (n as f32 + t * 0.8) / 3.0;
            d.arc(at, part(0.22, 0.265), (from, from + 0.23), |_| lit(0.95));
        }
        d.ring(at, size * 0.31, size * 0.012, lit(0.5));
        for n in 0..4 {
            let turn = n as f32 / 4.0 - t * 0.12;
            let ends = (on_circle(at, size * 0.31, turn), on_circle(at, size * 0.39, turn));
            d.line(ends, size * 0.022, (lit(0.9), lit(0.9)));
        }
    }
    drawing
}

/// The start at `t` (0 to 1): her lines come from both sides and stop where they belong, then she opens her eyes.
pub fn start(t: f32, middle: Pos2, size: f32, pixels_per_point: f32) -> Drawing {
    let mut drawing = Drawing::new(pixels_per_point);
    let d = &mut drawing;
    let color = theme::accent();
    // The frame around her, from the corners.
    let grown = smooth(0.0, 0.25, t);
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let corner = vec2(x * 0.92, y);
        for to in [vec2(-x * 0.24, 0.0), vec2(0.0, -y * 0.24)] {
            let ends = (middle + corner * size, middle + (corner + to * grown) * size);
            d.line(ends, size * 0.014, (color.gamma_multiply(grown), color.gamma_multiply(grown)));
        }
    }
    let step = (t * 26.0) as u32;
    let bad = if (0.7..0.8).contains(&t) { 0.3 } else { 0.0 };
    let line = |n: usize, y: f32| {
        let from = 0.05 + 0.32 * (BOTTOM - y) / (BOTTOM - TOP) + 0.12 * noise(n as u32, 5);
        let come = ((t - from) / 0.22).clamp(0.0, 1.0);
        let far = (1.0 - come).powi(3) * if noise(n as u32, 9) < 0.5 { -1.7 } else { 1.7 };
        // Bright as long as it is new.
        let new = 1.0 + 0.8 * (1.0 - (t - from - 0.2).max(0.0) / 0.1).clamp(0.0, 1.0);
        (far + torn(n, step, bad, 0.4), smooth(0.0, 0.5, come) * new)
    };
    let pose = Pose { open: smooth(0.62, 0.72, t), ..AHEAD };
    let (color, eyes) = (theme::figure(), theme::eye());
    Her { middle, size: size * 0.94, lines: MANY, color, eyes, pose, line: &line }.draw(d);
    // The moment she wakes up.
    let flash = (1.0 - (t - 0.72).abs() / 0.09).max(0.0);
    if flash > 0.0 {
        d.line_halo(
            (middle + vec2(-1.0, -0.1) * size, middle + vec2(1.0, -0.1) * size),
            size * 0.5,
            theme::eye().gamma_multiply(0.8 * flash),
        );
    }
    drawing
}

/// `t` from 0 to 1 on her way into her place: line by line, the lowest first, and torn on the way.
pub fn on_the_way(mesh: &mut Mesh, (middle, size): (Pos2, f32), place: Rect, t: f32) {
    for v in &mut mesh.vertices {
        let at = (v.pos - middle) / size;
        let line = ((at.y - TOP) / (BOTTOM - TOP) * 40.0).floor().clamp(0.0, 39.0);
        let wait = 0.4 * (1.0 - line / 39.0) + 0.1 * noise(line as u32, 3);
        let s = ((t - wait) / 0.5).clamp(0.0, 1.0);
        let s = s * s * s;
        let to = place.center() + at * place.width() / 2.0;
        let off = (noise(line as u32, (t * 24.0) as u32) - 0.5) * size * 0.5 * (s * (1.0 - s) * 4.0);
        v.pos += (to - v.pos) * s + vec2(off, 0.0);
        v.color = v.color.gamma_multiply(((1.0 - s) / 0.2).min(1.0));
    }
}
