//! The woman of "Night City": a netrunner with long hair, drawn by code. In 3D her face is a surface with depth that is lit
//! and turns; flat she is an illustration of the same lines. `x` to the right, `y` down, `z` to who looks; 1 is half her place.

use crate::{
    jarvis::Mood,
    vector::{Drawing, shine},
};
use egui::{Color32, Pos2, Vec2, vec2};

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let n = ((x - from) / (to - from)).clamp(0.0, 1.0);
    n * n * (3.0 - 2.0 * n)
}

fn noise(a: u32, b: u32) -> f32 {
    let n = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA6B);
    let n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    ((n ^ (n >> 13)) & 0xFFFF) as f32 / 65535.0
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn clear(c: Color32, a: f32) -> Color32 {
    c.gamma_multiply(a.clamp(0.0, 1.0))
}

/// A smooth line through these points, with `steps` pieces between two of them.
fn spline(p: &[[f32; 2]], steps: usize) -> Vec<[f32; 2]> {
    let last = p.len() - 1;
    let mut all = Vec::with_capacity(last * steps + 1);
    for i in 0..last {
        let [a, b, c, d] = [p[i.saturating_sub(1)], p[i], p[i + 1], p[(i + 2).min(last)]];
        for n in 0..steps {
            let t = n as f32 / steps as f32;
            all.push(std::array::from_fn(|k| {
                0.5 * (2.0 * b[k]
                    + (c[k] - a[k]) * t
                    + (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]) * t * t
                    + (3.0 * b[k] - a[k] - 3.0 * c[k] + d[k]) * t * t * t)
            }));
        }
    }
    all.push(p[last]);
    all
}

/// Below this many points to half her place, single hairs are too fine to tell apart.
const SMALL: f32 = 90.0;

/// Half the width of her face at each height: a full forehead, soft cheeks and a small chin.
const OUTLINE: [[f32; 2]; 12] = [
    [-0.64, 0.0],
    [-0.6, 0.19],
    [-0.48, 0.31],
    [-0.28, 0.365],
    [-0.08, 0.365],
    [0.07, 0.345],
    [0.2, 0.3],
    [0.29, 0.236],
    [0.36, 0.174],
    [0.405, 0.116],
    [0.431, 0.064],
    [0.442, 0.0],
];
const CHIN: f32 = 0.442;
const CROWN: f32 = -0.64;

fn half_width(y: f32) -> f32 {
    let all = spline(&OUTLINE, 6);
    let n = all.partition_point(|p| p[0] < y).clamp(1, all.len() - 1);
    let (a, b) = (all[n - 1], all[n]);
    a[1] + (b[1] - a[1]) * ((y - a[0]) / (b[0] - a[0]).max(1e-6)).clamp(0.0, 1.0)
}

/// How far her nose stands out of her face: a narrow bridge that grows to a small round tip, and its two wings.
fn nose_relief(x: f32, y: f32) -> f32 {
    let bump = |cx: f32, cy: f32, sx: f32, sy: f32| (-((x - cx) / sx).powi(2) - ((y - cy) / sy).powi(2)).exp();
    let along = smooth(-0.1, 0.16, y) * (1.0 - smooth(0.165, 0.225, y));
    let wide = 0.032 + 0.016 * smooth(0.0, 0.16, y);
    0.042 * along * (-(x / wide).powi(2)).exp()
        + 0.03 * bump(0.0, 0.165, 0.036, 0.032)
        + 0.013 * (bump(0.045, 0.182, 0.024, 0.023) + bump(-0.045, 0.182, 0.024, 0.023))
}

/// How far the skin comes to the front.
fn depth(x: f32, y: f32) -> f32 {
    let bump = |cx: f32, cy: f32, sx: f32, sy: f32| (-((x - cx) / sx).powi(2) - ((y - cy) / sy).powi(2)).exp();
    let round = (1.0 - (x / 0.43).powi(2) - ((y + 0.06) / 0.7).powi(2)).max(0.0).sqrt();
    let nose = nose_relief(x, y);
    let eyes = bump(0.17, -0.02, 0.095, 0.065) + bump(-0.17, -0.02, 0.095, 0.065);
    let cheeks = bump(0.23, 0.1, 0.11, 0.1) + bump(-0.23, 0.1, 0.11, 0.1);
    let lips = bump(0.0, 0.305, 0.09, 0.04);
    0.4 * round + nose - 0.045 * eyes
        + 0.022 * cheeks
        + 0.032 * lips
        + 0.026 * bump(0.0, 0.395, 0.085, 0.045)
        + 0.012 * bump(0.0, -0.13, 0.25, 0.05)
}

/// How she is seen.
#[derive(Clone, Copy)]
pub struct View {
    pub middle: Pos2,
    pub size: f32,
    /// To the right and down, from -1 to 1.
    pub turn: Vec2,
    pub gaze: Vec2,
    /// The eyes and the mouth, 0 to 1.
    pub open: f32,
    pub mouth: f32,
    pub flat: bool,
    /// For her hair.
    pub t: f32,
}

impl View {
    /// `much`: how much of the turn of her head this part takes.
    fn turned(&self, [x, y, z]: [f32; 3], much: f32) -> [f32; 3] {
        if self.flat {
            return [x + 0.025 * much * self.turn.x, y + 0.015 * much * self.turn.y, z];
        }
        let (sin, cos) = (self.turn.x * 0.36 * much).sin_cos();
        let (x, z) = (x * cos + z * sin, z * cos - x * sin);
        let (down, level) = (self.turn.y * 0.2 * much).sin_cos();
        let y = y - 0.15;
        [x, 0.15 + y * level + z * down, z * level - y * down]
    }

    fn see(&self, v: [f32; 3], much: f32) -> Pos2 {
        let [x, y, z] = self.turned(v, much);
        // Less height from her brows to the top of her head.
        let y = y.max(-0.12) + 0.87 * (y + 0.12).min(0.0);
        let near = if self.flat { 1.0 } else { 1.0 / (1.0 - 0.1 * z) };
        self.middle + vec2(x, y) * near * self.size
    }

    /// A point on her skin, `above` it.
    fn skin(&self, x: f32, y: f32, above: f32) -> Pos2 {
        self.see([x, y, depth(x, y) + above], 1.0)
    }
}

/// The colour of her skin at a point, with the light on it.
fn skin_color(view: &View, x: f32, y: f32) -> Color32 {
    let (fair, warm, shade) = (rgb(236, 194, 170), rgb(194, 136, 118), rgb(100, 58, 76));
    // Under the hair and at the sides it is darker.
    let side = (x.abs() / half_width(y).max(0.05)).min(1.0);
    let under_hair = 1.0 - smooth(-0.43, -0.25, y - 0.5 * x.abs() * x.abs());
    if view.flat {
        let mut c = fair.lerp_to_gamma(warm, 0.7 * smooth(0.6, 1.0, side) + 0.25 * smooth(0.25, 0.5, y));
        c = c.lerp_to_gamma(shade, 0.35 * under_hair);
        return c.lerp_to_gamma(rgb(255, 70, 190), 0.3 * smooth(0.88, 1.0, side) * f32::from(x > 0.0));
    }
    let e = 0.012;
    // The light takes her nose flatter than it is: a hard shadow beside it looks like a stripe.
    let lit = |x: f32, y: f32| depth(x, y) - 0.6 * nose_relief(x, y);
    let (dx, dy) = ((lit(x + e, y) - lit(x - e, y)) / (2.0 * e), (lit(x, y + e) - lit(x, y - e)) / (2.0 * e));
    let n = view.turned([-dx, -dy, 1.0], 1.0);
    // The turn moves the point it turns around, not a direction.
    let o = view.turned([0.0, 0.0, 0.0], 1.0);
    let n: [f32; 3] = std::array::from_fn(|k| n[k] - o[k]);
    let long = n.iter().map(|k| k * k).sum::<f32>().sqrt().max(1e-6);
    let [nx, ny, nz] = n.map(|k| k / long);
    // From above, a little from the left.
    let key = (-0.34 * nx - 0.5 * ny + 0.8 * nz).max(0.0);
    let light = (0.3 + 0.8 * key).min(1.0);
    let c = shade.lerp_to_gamma(warm, smooth(0.35, 0.7, light)).lerp_to_gamma(fair, smooth(0.65, 0.97, light));
    let c = c.lerp_to_gamma(shade, 0.35 * under_hair);
    // Neon from both sides.
    let rim = (1.0 - nz).clamp(0.0, 1.0).powf(1.5) * smooth(0.5, 0.92, side);
    c.lerp_to_gamma(rgb(255, 60, 180), (1.6 * rim * smooth(0.0, 0.5, nx)).min(0.85))
        .lerp_to_gamma(rgb(60, 220, 255), (1.5 * rim * smooth(0.0, 0.5, -nx)).min(0.75))
}

struct Pen<'a> {
    d: &'a mut Drawing,
    view: View,
    /// The points that are less turned into light than the rest, and how much they are.
    kept: Vec<(std::ops::Range<usize>, f32)>,
}

impl Pen<'_> {
    /// A line of changing width, with soft edges: where, how wide (in her parts), which colour.
    fn ribbon(&mut self, points: &[(Pos2, f32, Color32)]) {
        if points.len() < 2 {
            return;
        }
        let soft = self.d.soft();
        let last = points.len() - 1;
        let mut all = Vec::with_capacity(points.len() * 4);
        for (n, &(p, wide, color)) in points.iter().enumerate() {
            let way = (points[(n + 1).min(last)].0 - points[n.saturating_sub(1)].0).normalized().rot90();
            let wide = wide * self.view.size;
            let (inside, outside) = ((wide - soft).max(0.0) / 2.0, (wide + soft) / 2.0);
            let color = color.gamma_multiply((wide / soft).min(1.0));
            for (off, s) in [(-outside, 0.0), (-inside, 1.0), (inside, 1.0), (outside, 0.0)] {
                all.push((p + way * off, color.gamma_multiply(s)));
            }
        }
        self.d.sheet(4, all.into_iter());
    }

    /// What lies between two lines of as many points, in `rows` steps from one to the other, with a soft rim.
    fn between(&mut self, a: &[Pos2], b: &[Pos2], rows: usize, color: impl Fn(usize, f32) -> Color32) {
        let n = a.len();
        let all: Vec<_> = (0..=rows)
            .flat_map(|r| {
                let f = r as f32 / rows as f32;
                (0..n).map(move |k| (r, f, k))
            })
            .map(|(_, f, k)| (a[k] + (b[k] - a[k]) * f, color(k, f)))
            .collect();
        self.d.sheet(n, all.into_iter());
        for (line, f) in [(a, 0.0), (b, 1.0)] {
            let edge: Vec<_> = (0..n).map(|k| (line[k], self.d.soft() / self.view.size, color(k, f))).collect();
            self.ribbon(&edge);
        }
    }

    /// Light or shade that gets less to the outside.
    fn soft_spot(&mut self, x: f32, y: f32, (wide, high): (f32, f32), color: Color32) {
        const ROUND: usize = 24;
        let points: Vec<_> = [0.0, 0.45, 0.75, 1.0]
            .into_iter()
            .flat_map(|r: f32| {
                (0..=ROUND).map(move |n| {
                    let (sin, cos) = (n as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
                    (r, x + cos * wide * r, y + sin * high * r)
                })
            })
            .map(|(r, x, y)| (self.view.skin(x, y, 0.004), clear(color, (1.0 - r * r).powi(2))))
            .collect();
        self.d.sheet(ROUND + 1, points.into_iter());
    }

    /// A line on her skin.
    fn on_skin(&mut self, points: &[[f32; 2]], wide: f32, color: Color32) {
        let all = spline(points, 8);
        let last = (all.len() - 1) as f32;
        let all: Vec<_> = (all.iter().enumerate())
            .map(|(n, p)| {
                let end = (std::f32::consts::PI * n as f32 / last).sin().max(0.0).powf(0.45);
                (self.view.skin(p[0], p[1], 0.012), wide * end, color)
            })
            .collect();
        self.ribbon(&all);
    }
}

/// How deep a lock of hair is where it is, and how much of the turn it takes.
fn lock_point(x: f32, y: f32, layer: f32) -> ([f32; 3], f32) {
    // It hangs free below her chin, and stays with her shoulders there.
    let free = smooth(0.3, 0.9, y);
    let z = if layer < 0.0 { layer } else { depth(x.clamp(-0.34, 0.34), y.clamp(-0.55, 0.3)) * 0.72 + layer };
    // Her hair lies close: beyond her face and above her head it keeps only a part of what was laid out.
    let x = x.signum() * (x.abs().min(0.25) + 0.8 * (x.abs() - 0.25).max(0.0));
    let y = y.max(-0.3) + 0.87 * (y + 0.3).min(0.0);
    ([x, y, z], 1.0 - 0.72 * free)
}

fn hair_color(along: f32, y: f32, own: f32) -> Color32 {
    let (root, mid, tip) = (rgb(34, 10, 52), rgb(112, 30, 118), rgb(236, 62, 170));
    let c = root.lerp_to_gamma(mid, smooth(0.05, 0.55, along)).lerp_to_gamma(tip, smooth(0.5, 1.0, along));
    // A band of shine round her head.
    let shine = (1.0 - ((y + 0.47) / 0.085).abs()).max(0.0) * 0.5 + (1.0 - ((y - 0.34) / 0.12).abs()).max(0.0) * 0.22;
    c.lerp_to_gamma(rgb(255, 178, 236), shine * own)
}

/// One lock: `path` is its middle, `wide` its width at the widest. `n` gives it its own shade, sway and strands.
fn lock(pen: &mut Pen, path: &[[f32; 2]], wide: f32, layer: f32, n: u32, strands: u32, dim: f32) {
    let wide = wide * 0.89;
    let line = spline(path, 12);
    let last = (line.len() - 1) as f32;
    let view = pen.view;
    let at = |k: usize, side: f32| {
        let along = k as f32 / last;
        let [x, y] = line[k];
        let sway = (view.t * 1.3 + y * 3.4 + noise(n, 3) * 6.0).sin() * 0.014 * smooth(-0.2, 0.9, y);
        let before = line[k.saturating_sub(1)];
        let after = line[(k + 1).min(line.len() - 1)];
        let way = vec2(after[0] - before[0], after[1] - before[1]).normalized().rot90();
        // Full in the middle, fine at the tip.
        let full = (0.35 + 0.65 * smooth(0.0, 0.3, along)) * (1.0 - smooth(0.62, 1.0, along) * 0.94);
        let (v, much) =
            lock_point(x + sway + way.x * side * wide * full / 2.0, y + way.y * side * wide * full / 2.0, layer);
        (view.see(v, much), along, y, full)
    };
    let cross: &[(f32, f32)] = &[(-1.0, 0.72), (-0.5, 0.95), (0.0, 1.08), (0.5, 0.92), (1.0, 0.68)];
    let shade = |side: f32, by: f32, k: usize| {
        let (p, along, y, _) = at(k, side);
        let c = hair_color(along, y, by);
        (p, clear(Color32::BLACK.lerp_to_gamma(c, by.min(1.0) * dim), smooth(-0.02, 0.16, along)))
    };
    let all: Vec<_> = (0..line.len())
        .flat_map(|k| {
            let soft = pen.d.soft();
            let (first, _) = shade(-1.0, 0.72, k);
            let (end, _) = shade(1.0, 0.68, k);
            let out = (first - end).normalized() * soft;
            let mut row = vec![(first + out, Color32::TRANSPARENT)];
            row.extend(cross.iter().map(|&(side, by)| shade(side, by, k)));
            row.push((end - out, Color32::TRANSPARENT));
            row
        })
        .collect();
    pen.d.sheet(cross.len() + 2, all.into_iter());
    // Single hairs of light and of dark on it.
    let strands = if view.size < SMALL { strands * 4 / 5 } else { strands * 8 / 5 };
    for s in 0..strands {
        let side = -0.85 + 1.7 * (s as f32 + noise(n, s + 20) * 0.6) / strands as f32;
        let (from, to) = (noise(n, s + 40) * 0.25, 0.75 + noise(n, s + 60) * 0.3);
        let bright = noise(n, s + 80);
        let points: Vec<_> = (0..line.len())
            .filter(|k| (from..=to).contains(&(*k as f32 / last)))
            .map(|k| {
                let (p, along, y, full) = at(k, side * (1.0 + 0.15 * (k as f32 / last * 9.0 + bright * 6.0).sin()));
                let end = (std::f32::consts::PI * ((along - from) / (to - from).max(0.01)).clamp(0.0, 1.0)).sin();
                let c = if bright > 0.4 {
                    hair_color(along, y, 1.0).lerp_to_gamma(rgb(255, 170, 240), 0.35)
                } else {
                    rgb(24, 6, 38)
                };
                (p, 0.0045 * full, clear(c, end.max(0.0) * 0.85 * dim))
            })
            .collect();
        pen.ribbon(&points);
    }
}

/// Fine hairs that flow between two guide lines, so that no part of her hair is one flat patch.
fn flow(pen: &mut Pen, from: &[[f32; 2]], to: &[[f32; 2]], layer: f32, count: u32, seed: u32, strong: f32) {
    let view = pen.view;
    let count = if view.size < SMALL { count / 2 } else { count };
    for n in 0..count {
        let f = (n as f32 + noise(seed + n, 91)) / count as f32;
        let mix: Vec<[f32; 2]> =
            from.iter().zip(to).map(|(a, b)| std::array::from_fn(|k| a[k] + (b[k] - a[k]) * f)).collect();
        let line = spline(&mix, 6);
        let last = (line.len() - 1) as f32;
        let (start, end) = (noise(seed + n, 92) * 0.25, 0.7 + 0.3 * noise(seed + n, 93));
        let bright = noise(seed + n, 94);
        let points: Vec<_> = (line.iter().enumerate())
            .filter(|(k, _)| (start..=end).contains(&(*k as f32 / last)))
            .map(|(k, p)| {
                let along = k as f32 / last;
                let wave = (along * 11.0 + bright * 7.0).sin() * 0.007 * along;
                let sway = (view.t * 1.3 + p[1] * 3.4 + bright * 6.0).sin() * 0.012 * smooth(-0.2, 0.9, p[1]);
                let (v, much) = lock_point(p[0] + wave + sway, p[1], layer);
                let fade = (std::f32::consts::PI * ((along - start) / (end - start)).clamp(0.0, 1.0)).sin().max(0.0);
                let c = if bright > 0.35 {
                    hair_color(along, p[1], 1.0).lerp_to_gamma(rgb(255, 170, 240), 0.5 * (bright - 0.35))
                } else {
                    rgb(26, 7, 42)
                };
                (view.see(v, much), 0.0036, clear(c, fade * strong))
            })
            .collect();
        pen.ribbon(&points);
    }
}

/// The hair behind her: one mass that falls over her shoulders, with locks on it.
fn hair_behind(pen: &mut Pen) {
    let right = spline(
        &[
            [0.0, -0.79],
            [0.27, -0.73],
            [0.45, -0.53],
            [0.5, -0.22],
            [0.52, 0.1],
            [0.62, 0.4],
            [0.66, 0.68],
            [0.58, 0.96],
        ],
        10,
    );
    let view = pen.view;
    let side = |s: f32| -> Vec<Pos2> {
        right
            .iter()
            .map(|p| {
                let sway = (view.t * 1.1 + p[1] * 3.0 + s).sin() * 0.018 * smooth(0.0, 0.9, p[1]);
                let (v, much) = lock_point(s * p[0] + sway, p[1], -0.22);
                view.see(v, much)
            })
            .collect()
    };
    let (a, b) = (side(-1.0), side(1.0));
    let ys: Vec<f32> = right.iter().map(|p| p[1]).collect();
    pen.between(&a, &b, 14, |k, f| {
        let edge = (2.0 * f - 1.0).abs();
        let c = hair_color(smooth(-0.6, 1.1, ys[k]), ys[k], 0.4);
        Color32::BLACK.lerp_to_gamma(c, 0.38 + 0.42 * edge * edge)
    });
    for (n, s) in [-1.0_f32, 1.0].into_iter().enumerate() {
        let n = n as u32 * 10;
        let m = |p: &[[f32; 2]]| p.iter().map(|p| [s * p[0], p[1]]).collect::<Vec<_>>();
        let guide = m(&[[0.2, -0.62], [0.44, -0.32], [0.45, 0.05], [0.56, 0.4], [0.61, 0.7], [0.54, 0.95]]);
        let inner = m(&[[0.1, -0.5], [0.22, -0.12], [0.2, 0.28], [0.22, 0.55], [0.18, 0.78], [0.14, 0.93]]);
        flow(pen, &guide, &inner, -0.2, 16, 200 + n * 10, 0.5);
        lock(
            pen,
            &m(&[[0.1, -0.74], [0.38, -0.55], [0.47, -0.16], [0.46, 0.24], [0.59, 0.56], [0.54, 0.97]]),
            0.17,
            -0.18,
            n + 1,
            5,
            0.72,
        );
        lock(
            pen,
            &m(&[[0.18, -0.6], [0.4, -0.28], [0.35, 0.18], [0.46, 0.5], [0.4, 0.78], [0.48, 0.99]]),
            0.14,
            -0.14,
            n + 2,
            5,
            0.66,
        );
        lock(
            pen,
            &m(&[[0.28, -0.3], [0.31, 0.2], [0.25, 0.46], [0.32, 0.7], [0.26, 0.93]]),
            0.13,
            -0.1,
            n + 3,
            4,
            0.55,
        );
    }
}

/// Neck, shoulders and the high collar.
fn body(pen: &mut Pen) {
    let view = pen.view;
    let lines = |half: &[[f32; 2]], z: f32, much: f32| {
        let right = spline(half, 8);
        let see = |s: f32| right.iter().map(|p| view.see([s * p[0], p[1], z], much)).collect::<Vec<_>>();
        (see(-1.0), see(1.0), right)
    };
    let (a, b, neck) = lines(&[[0.125, 0.24], [0.105, 0.4], [0.115, 0.56], [0.17, 0.74], [0.2, 0.86]], 0.06, 0.45);
    pen.between(&a, &b, 10, |k, f| {
        let y = neck[k][1];
        let edge = (2.0 * f - 1.0).abs().powi(2);
        let (fair, shade) = (rgb(218, 170, 150), rgb(96, 54, 76));
        // The shadow of her chin lies on it.
        let c = fair.lerp_to_gamma(shade, (1.0 - smooth(0.4, 0.6, y - 0.06 * edge)).max(0.7 * edge));
        c.lerp_to_gamma(rgb(255, 60, 180), 0.5 * edge * f32::from(f > 0.5))
    });
    // Shoulders.
    let (a, b, all) = lines(&[[0.14, 0.615], [0.24, 0.7], [0.45, 0.78], [0.6, 0.9], [0.66, 0.995]], 0.02, 0.15);
    let low: Vec<Pos2> = all.iter().map(|p| view.see([-p[0], 0.995, 0.02], 0.15)).collect();
    let low_r: Vec<Pos2> = all.iter().map(|p| view.see([p[0], 0.995, 0.02], 0.15)).collect();
    let jacket =
        |k: usize, f: f32| rgb(52, 34, 74).lerp_to_gamma(rgb(14, 8, 24), f + 0.3 * k as f32 / all.len() as f32);
    pen.between(&a, &low, 6, jacket);
    pen.between(&b, &low_r, 6, jacket);
    let middle: Vec<Pos2> = [0.615, 0.995]
        .iter()
        .flat_map(|y| [view.see([-0.14, *y, 0.03], 0.15), view.see([0.14, *y, 0.03], 0.15)])
        .collect();
    pen.between(&middle[0..2], &middle[2..4], 6, |_, f| rgb(46, 28, 66).lerp_to_gamma(rgb(14, 8, 24), f));
    for s in [-1.0_f32, 1.0] {
        let p = |x: f32, y: f32, z: f32| view.see([s * x, y, z], 0.3);
        // The collar stands up beside her neck, open in front.
        let outer = spline(&[[0.135, 0.49], [0.2, 0.585], [0.235, 0.74], [0.17, 0.93]], 8);
        let inner = spline(&[[0.1, 0.59], [0.092, 0.68], [0.066, 0.8], [0.02, 0.9]], 8);
        let a: Vec<_> = outer.iter().map(|q| p(q[0], q[1], 0.1)).collect();
        let b: Vec<_> = inner.iter().map(|q| p(q[0], q[1], 0.17)).collect();
        pen.between(&a, &b, 5, |k, f| {
            let c = rgb(66, 44, 96).lerp_to_gamma(rgb(20, 12, 34), smooth(0.0, 1.0, k as f32 / 24.0));
            c.lerp_to_gamma(rgb(110, 76, 150), (1.0 - f) * 0.4)
        });
        let edge = |all: &[Pos2], wide: f32, color: Color32| all.iter().map(|q| (*q, wide, color)).collect::<Vec<_>>();
        pen.ribbon(&edge(&a, 0.014, rgb(248, 230, 50)));
        pen.ribbon(&edge(&b, 0.01, rgb(90, 230, 250)));
        // Seams and small lights on the shoulders.
        let seam = spline(&[[0.23, 0.8], [0.34, 0.86], [0.4, 0.99]], 8);
        let seam: Vec<_> = seam.iter().map(|q| (p(q[0], q[1], 0.06), 0.008, rgb(150, 60, 150))).collect();
        pen.ribbon(&seam);
        for (n, y) in [0.885, 0.915, 0.945].into_iter().enumerate() {
            let lit = 0.45 + 0.55 * (view.t * 2.0 - n as f32).sin().max(0.0);
            let x = 0.44 + 0.02 * n as f32;
            pen.ribbon(&[
                (p(x, y, 0.06), 0.012, clear(rgb(90, 230, 250), lit)),
                (p(x + 0.06, y + 0.01, 0.06), 0.012, clear(rgb(90, 230, 250), lit)),
            ]);
        }
    }
}

/// Her face, its far parts first.
fn face(pen: &mut Pen) {
    const ROWS: usize = 56;
    const COLUMNS: usize = 30;
    let view = pen.view;
    let soft = view.size.recip() * pen.d.soft();
    let mut points = Vec::new();
    for r in 0..=ROWS {
        let f = r as f32 / ROWS as f32;
        // Finer at the ends, where the outline bends.
        let y = CROWN + (CHIN - CROWN) * (0.5 - 0.5 * (f * std::f32::consts::PI).cos());
        let half = half_width(y);
        for c in 0..=COLUMNS + 2 {
            let u = ((c as f32 - 1.0) / COLUMNS as f32 * 2.0 - 1.0).clamp(-1.0, 1.0);
            // Finer at the sides.
            let x = half * (u * std::f32::consts::FRAC_PI_2).sin();
            let rim = c == 0 || c == COLUMNS + 2;
            let color = if rim { Color32::TRANSPARENT } else { skin_color(&view, x, y) };
            let x = if rim { x + soft * u.signum() } else { x };
            points.push((view.skin(x, y, 0.0), color));
        }
    }
    // From the side that is turned away.
    let wide = COLUMNS + 3;
    if view.turn.x > 0.0 {
        pen.d.sheet(wide, points.into_iter());
    } else {
        let flipped: Vec<_> = points.chunks(wide).flat_map(|row| row.iter().rev().copied()).collect();
        pen.d.sheet(wide, flipped.into_iter());
    }
}

/// The shadows that give her face its form, as a painter lays them.
fn painted(pen: &mut Pen) {
    let shade = rgb(112, 58, 76);
    for s in [-1.0_f32, 1.0] {
        // The sockets of her eyes, her temples and the line of her jaw.
        pen.soft_spot(0.075 * s, -0.035, (0.045, 0.06), clear(shade, 0.34));
        pen.soft_spot(0.17 * s, -0.062, (0.12, 0.035), clear(shade, 0.3));
        pen.soft_spot(0.29 * s, -0.17, (0.08, 0.17), clear(shade, 0.22));
        pen.soft_spot(0.22 * s, 0.28, (0.065, 0.085), clear(shade, 0.22));
        // Light on her cheekbones.
        pen.soft_spot(0.2 * s, 0.065, (0.085, 0.045), clear(rgb(255, 238, 230), 0.34));
    }
    // What her hair throws on her forehead, and light on her chin and brow.
    for (x, y) in [(-0.27, -0.25), (-0.13, -0.37), (0.02, -0.33), (0.15, -0.26), (0.28, -0.17)] {
        pen.soft_spot(x, y, (0.12, 0.07), clear(shade, 0.26));
    }
    pen.soft_spot(0.0, -0.17, (0.1, 0.075), clear(rgb(255, 238, 230), 0.22));
    pen.soft_spot(0.0, 0.395, (0.055, 0.024), clear(rgb(255, 232, 224), 0.3));
}

/// One eye. `s`: -1 left of who looks, 1 right.
fn eye(pen: &mut Pen, s: f32, iris_color: Color32) {
    let view = pen.view;
    let (cx, cy) = (0.158 * s, -0.02);
    let open = view.open.clamp(0.0, 1.12);
    const N: usize = 24;
    const WIDE: f32 = 0.085;
    // `k` from the inner corner (-1) to the outer one (1), which is a little higher. Each lid has a shape of its
    // own: the upper one is highest a little inward of the middle, the lower one lowest a little outward.
    let x = |k: f32| cx + WIDE * k * s;
    let upper =
        spline(&[[-1.0, 0.009], [-0.7, -0.019], [-0.25, -0.037], [0.25, -0.038], [0.68, -0.025], [1.0, -0.004]], 12);
    let lower =
        spline(&[[-1.0, 0.009], [-0.68, 0.021], [-0.15, 0.029], [0.35, 0.027], [0.74, 0.015], [1.0, -0.004]], 12);
    let along = |line: &[[f32; 2]], k: f32| {
        let n = line.partition_point(|p| p[0] < k).clamp(1, line.len() - 1);
        let (a, b) = (line[n - 1], line[n]);
        a[1] + (b[1] - a[1]) * ((k - a[0]) / (b[0] - a[0]).max(1e-4)).clamp(0.0, 1.0)
    };
    let low = |k: f32| cy + along(&lower, k);
    // Closed, the upper lid lies just above the lower one.
    let up = |k: f32| {
        let shut = low(k) - 0.007 * (1.0 - k * k).max(0.0);
        shut + (cy + along(&upper, k) - shut) * open
    };
    let ks: Vec<f32> = (0..=N).map(|n| n as f32 / N as f32 * 2.0 - 1.0).collect();
    let on = |f: &dyn Fn(f32) -> f32| ks.iter().map(|k| view.skin(x(*k), f(*k), 0.01)).collect::<Vec<_>>();
    // Colour above it.
    pen.soft_spot(cx + 0.012 * s, cy - 0.038, (0.12, 0.052), clear(rgb(128, 60, 96), 0.42));
    if open > 0.06 {
        let (a, b) = (on(&up), on(&low));
        pen.between(&a, &b, 4, |k, f| {
            let side = (k as f32 / N as f32 * 2.0 - 1.0).abs();
            rgb(214, 200, 198).lerp_to_gamma(rgb(136, 96, 112), (1.0 - smooth(0.0, 0.5, f)).max(0.6 * side * side))
        });
        // The iris: upright pieces, each cut to what the lids leave.
        let (ix, iy) = (cx + view.gaze.x * 0.028, cy - 0.004 + view.gaze.y * 0.009);
        let round = |pen: &mut Pen, rx: f32, ry: f32, color: &dyn Fn(f32, f32) -> Color32| {
            const C: usize = 22;
            let mut top = Vec::new();
            let mut bottom = Vec::new();
            for n in 0..=C {
                let px = ix + rx * -((n as f32 / C as f32) * std::f32::consts::PI).cos();
                let h = ry * (1.0 - ((px - ix) / rx).powi(2)).max(0.0).sqrt();
                let k = ((px - cx) / (WIDE * s)).clamp(-1.0, 1.0);
                let (from, to) = ((iy - h).max(up(k)), (iy + h).min(low(k)));
                let to = to.max(from);
                top.push((px, from));
                bottom.push((px, to));
            }
            let a: Vec<_> = top.iter().map(|p| view.skin(p.0, p.1, 0.012)).collect();
            let b: Vec<_> = bottom.iter().map(|p| view.skin(p.0, p.1, 0.012)).collect();
            pen.between(&a, &b, 6, |k, f| {
                let y = top[k].1 + (bottom[k].1 - top[k].1) * f;
                color((top[k].0 - ix) / rx, (y - iy) / ry)
            });
        };
        let deep = iris_color.lerp_to_gamma(rgb(120, 60, 0), 0.6);
        round(pen, 0.037, 0.037, &|dx, dy| {
            let far = (dx * dx + dy * dy).sqrt();
            let c = deep.lerp_to_gamma(iris_color, smooth(-0.35, 0.65, dy));
            let c = c.lerp_to_gamma(Color32::WHITE, 0.55 * smooth(0.35, 0.8, dy) * (1.0 - smooth(0.6, 0.85, far)));
            // Fine rays from the middle.
            let c = c.lerp_to_gamma(deep, 0.35 * (dy.atan2(dx) * 13.0).sin().max(0.0) * smooth(0.35, 0.6, far));
            c.lerp_to_gamma(rgb(44, 22, 4), smooth(0.74, 0.98, far))
        });
        round(pen, 0.014, 0.015, &|_, _| rgb(20, 8, 6));
        // The light in it.
        for (dx, dy, r, a) in [(-0.011, -0.01, 0.0062, 0.95), (0.012, 0.011, 0.003, 0.6)] {
            let k = ((ix + dx - cx) / (WIDE * s)).clamp(-1.0, 1.0);
            if up(k) < iy + dy - r * 0.6 {
                let at = view.skin(ix + dx, iy + dy, 0.016);
                pen.d.disc(at, r * view.size, clear(Color32::WHITE, a));
            }
        }
        // The corner by the nose.
        pen.soft_spot(x(-0.88), cy + 0.01, (0.011, 0.008), clear(rgb(196, 112, 122), 0.8 * open.min(1.0)));
        pen.d.glow(view.skin(ix, iy, 0.02), 0.06 * view.size, iris_color, 0.22 * open.min(1.0));
    }
    // The lashes: a line above that gets fuller to the outside and ends in a short flick, fine ones on it, and a faint line below.
    let dark = rgb(44, 20, 32);
    let lid: Vec<_> =
        ks.iter().map(|k| (view.skin(x(*k), up(*k), 0.016), 0.0035 + 0.0072 * smooth(-1.0, 0.8, *k), dark)).collect();
    pen.ribbon(&lid);
    let (ex, ey) = (x(1.0), up(1.0));
    let wing = spline(&[[x(0.8), up(0.8)], [ex + 0.004 * s, ey - 0.002], [ex + 0.017 * s, ey - 0.012]], 6);
    let last = (wing.len() - 1) as f32;
    let wing: Vec<_> = wing
        .iter()
        .enumerate()
        .map(|(n, p)| (view.skin(p[0], p[1], 0.016), 0.01 * (1.0 - n as f32 / last), dark))
        .collect();
    pen.ribbon(&wing);
    for n in 0..11 {
        let k = -0.25 + 1.2 * n as f32 / 10.0;
        let (px, py) = (x(k), up(k));
        let long = (0.006 + 0.008 * smooth(-0.4, 0.9, k)) * open.max(0.35);
        let lean = (0.15 + 0.75 * k.max(0.0)) * s;
        let tip = view.skin(px + long * lean, py - long, 0.018);
        pen.ribbon(&[(view.skin(px, py, 0.018), 0.0032, dark), (tip, 0.0006, clear(dark, 0.7))]);
    }
    let under: Vec<_> = (ks.iter().enumerate())
        .map(|(n, k)| {
            (
                view.skin(x(*k), low(*k) + 0.002, 0.012),
                0.0045 * smooth(0.25, 0.9, n as f32 / N as f32),
                clear(dark, 0.6),
            )
        })
        .collect();
    pen.ribbon(&under);
    // The fold of the lid, and the brow.
    pen.on_skin(
        &[[x(-0.78), cy - 0.038], [x(-0.05), cy - 0.058], [x(0.9), cy - 0.043]],
        0.006,
        clear(rgb(140, 70, 120), 0.6),
    );
    let brow =
        spline(&[[x(-1.12), cy - 0.084], [x(-0.35), cy - 0.104], [x(0.55), cy - 0.117], [x(1.4), cy - 0.09]], 12);
    let last = (brow.len() - 1) as f32;
    let hair = rgb(62, 30, 50);
    let under: Vec<_> = (brow.iter().enumerate())
        .map(|(n, p)| {
            let f = n as f32 / last;
            (view.skin(p[0], p[1], 0.014), 0.016 * (1.0 - 0.75 * f), clear(hair, 0.45 * (1.0 - 0.4 * f)))
        })
        .collect();
    pen.ribbon(&under);
    // Each hair grows up and out.
    for n in 0..34 {
        let f = n as f32 / 34.0;
        let p = brow[(f * last) as usize];
        let off = (noise(n, 71) - 0.5) * 0.012 * (1.0 - f);
        let (long, up) = (0.022 + 0.008 * noise(n, 72), 0.016 * (1.0 - 1.4 * f));
        let from = view.skin(p[0], p[1] + off + up * 0.4, 0.016);
        let to = view.skin(p[0] + long * s, p[1] + off - up * 0.6, 0.016);
        pen.ribbon(&[(from, 0.0036, clear(hair, 0.85)), (to, 0.0012, clear(hair, 0.4))]);
    }
}

/// Her nose, painted: no outline down the bridge, only light and soft shade, the round of its wings and two nostrils.
fn nose(pen: &mut Pen) {
    let (shade, deep, light) = (rgb(150, 84, 92), rgb(96, 42, 56), rgb(255, 240, 232));
    let more = if pen.view.flat { 1.25 } else { 1.0 };
    // The sides of the bridge, from the inner end of each brow, and the light down its middle.
    for (s, a) in [(1.0, 0.24), (-1.0, 0.14)] {
        pen.soft_spot(s * 0.047, -0.035, (0.022, 0.05), clear(shade, a * more));
        pen.soft_spot(s * 0.035, 0.07, (0.017, 0.105), clear(shade, a * more));
    }
    pen.soft_spot(-0.004, 0.05, (0.013, 0.11), clear(light, 0.32));
    // The round tip, and the light on it.
    pen.soft_spot(0.0, 0.175, (0.033, 0.028), clear(rgb(232, 150, 140), 0.22));
    pen.soft_spot(-0.007, 0.16, (0.019, 0.017), clear(light, 0.62));
    // The shadow it throws.
    pen.soft_spot(0.006, 0.218, (0.054, 0.018), clear(shade, 0.3));
    for (s, a) in [(1.0_f32, 0.5), (-1.0, 0.36)] {
        // The wing, curving round to the nostril, with its own small light.
        pen.on_skin(
            &[[s * 0.044, 0.162], [s * 0.059, 0.173], [s * 0.065, 0.189], [s * 0.056, 0.202], [s * 0.04, 0.201]],
            0.0062,
            clear(shade, a * more),
        );
        pen.soft_spot(s * 0.046, 0.18, (0.015, 0.014), clear(light, 0.24));
        pen.on_skin(&[[s * 0.01, 0.204], [s * 0.023, 0.196], [s * 0.04, 0.2]], 0.0095, clear(deep, 0.88));
    }
    // Between the nostrils, and the hollow above the lip.
    pen.on_skin(&[[-0.016, 0.205], [0.0, 0.212], [0.016, 0.205]], 0.0045, clear(shade, 0.55 * more));
    pen.soft_spot(0.0, 0.242, (0.013, 0.028), clear(shade, 0.26));
    for s in [-1.0, 1.0] {
        pen.soft_spot(s * 0.02, 0.244, (0.007, 0.026), clear(light, 0.2));
    }
}

fn lips(pen: &mut Pen) {
    let view = pen.view;
    let open = view.mouth.clamp(0.0, 1.0) * 0.055;
    let y = 0.302;
    const WIDE: f32 = 0.088;
    const N: usize = 28;
    let ks: Vec<f32> = (0..=N).map(|n| n as f32 / N as f32 * 2.0 - 1.0).collect();
    let bow = |k: f32, p: f32| (1.0 - k * k).max(0.0).powf(p);
    // Where they meet, with the corners a little up.
    let seam = move |k: f32| y - 0.019 * k * k * k * k + 0.006 * bow(k, 1.0) - 0.006 * (-(k / 0.22).powi(2)).exp();
    let top = move |k: f32| {
        // Two small hills and the dip between them.
        let hills = 0.029 * bow(k, 0.9) - 0.009 * (-(k / 0.17).powi(2)).exp();
        seam(k) - hills.max(0.0)
    };
    let upper_low = move |k: f32| seam(k) - open * 0.25 * bow(k, 0.8);
    let lower_top = move |k: f32| seam(k) + open * 0.75 * bow(k, 0.8);
    let bottom = move |k: f32| lower_top(k) + 0.037 * bow(k, 0.75);
    let on = |f: &dyn Fn(f32) -> f32| ks.iter().map(|k| view.skin(WIDE * k, f(*k), 0.01)).collect::<Vec<_>>();
    pen.soft_spot(0.0, y + 0.06 + open * 0.75, (0.08, 0.026), clear(rgb(140, 66, 112), 0.4));
    if open > 0.004 {
        let (a, b) = (on(&upper_low), on(&lower_top));
        pen.between(&a, &b, 5, |_, f| rgb(60, 8, 38).lerp_to_gamma(rgb(150, 40, 76), smooth(0.55, 1.0, f)));
        // Her teeth.
        let teeth = move |k: f32| upper_low(k * 0.8) + (open * 0.28 * bow(k, 0.5));
        let (a, b): (Vec<_>, Vec<_>) = ks
            .iter()
            .map(|k| {
                (view.skin(WIDE * 0.8 * k, upper_low(k * 0.8), 0.011), view.skin(WIDE * 0.8 * k, teeth(*k), 0.011))
            })
            .unzip();
        pen.between(&a, &b, 2, |_, _| rgb(236, 226, 238));
    }
    let (rose, dark, gloss) = (rgb(178, 82, 96), rgb(122, 46, 68), rgb(232, 166, 166));
    let (a, b) = (on(&top), on(&upper_low));
    pen.between(&a, &b, 5, |_, f| rose.lerp_to_gamma(dark, 0.25 + 0.55 * f));
    let (a, b) = (on(&lower_top), on(&bottom));
    pen.between(&a, &b, 8, |n, f| {
        let k = n as f32 / N as f32 * 2.0 - 1.0;
        let c = dark.lerp_to_gamma(rose, smooth(0.0, 0.45, f));
        let c = c.lerp_to_gamma(gloss, 0.5 * (-((f - 0.52) / 0.2).powi(2) - ((k + 0.18) / 0.42).powi(2)).exp());
        c.lerp_to_gamma(rgb(166, 44, 104), smooth(0.75, 1.0, f))
    });
    let line: Vec<_> = ks
        .iter()
        .map(|k| (view.skin(WIDE * 1.04 * k, upper_low(*k), 0.014), 0.005 * bow(*k * 0.9, 0.3), rgb(96, 30, 52)))
        .collect();
    pen.ribbon(&line);
    // The light on the upper one, and in the corners.
    for s in [-1.0, 1.0] {
        pen.on_skin(
            &[[s * 0.011, y - 0.027], [s * 0.031, y - 0.025], [s * 0.058, y - 0.014]],
            0.004,
            clear(gloss, 0.4),
        );
    }
    pen.soft_spot(-0.02, lower_top(-0.2) + 0.015, (0.016, 0.006), clear(Color32::WHITE, 0.6));
}

/// What a netrunner has under her skin.
fn implants(pen: &mut Pen, light: Color32) {
    let view = pen.view;
    let dim = rgb(150, 84, 128);
    let seams: [&[[f32; 2]]; 3] = [
        &[[0.31, -0.11], [0.285, 0.03], [0.215, 0.115], [0.135, 0.13]],
        &[[0.285, 0.03], [0.29, 0.13], [0.235, 0.23], [0.145, 0.34]],
        &[[-0.33, 0.02], [-0.29, 0.16], [-0.2, 0.29]],
    ];
    for (n, seam) in seams.into_iter().enumerate() {
        pen.on_skin(seam, 0.007, clear(dim, 0.8));
        // A pulse of data runs along it.
        let line = spline(seam, 10);
        let head = (view.t * 0.45 + n as f32 * 0.37).fract() * 1.5 - 0.25;
        let last = (line.len() - 1) as f32;
        let all: Vec<_> = (line.iter().enumerate())
            .map(|(k, p)| {
                let near = (1.0 - (k as f32 / last - head).abs() / 0.28).max(0.0);
                (view.skin(p[0], p[1], 0.014), 0.0085, clear(light, 0.25 + 0.75 * near))
            })
            .collect();
        pen.ribbon(&all);
    }
    for (x, y) in [(0.135, 0.13), (0.145, 0.34), (-0.2, 0.29)] {
        let at = view.skin(x, y, 0.016);
        pen.d.disc(at, 0.007 * view.size, light);
        pen.d.glow(at, 0.028 * view.size, light, 0.3);
    }
}

/// Her hair in front: the parting, the locks beside her face and the fringe across her forehead.
fn hair_front(pen: &mut Pen) {
    // The top of her head, down to where the fringe begins.
    let view = pen.view;
    let top = spline(
        &[[-0.45, -0.32], [-0.41, -0.57], [-0.22, -0.75], [0.04, -0.795], [0.27, -0.73], [0.43, -0.54], [0.45, -0.28]],
        10,
    );
    let under = spline(
        &[[-0.34, -0.12], [-0.315, -0.28], [-0.23, -0.35], [-0.12, -0.42], [0.06, -0.33], [0.26, -0.22], [0.355, -0.1]],
        10,
    );
    let see = |all: &[[f32; 2]]| {
        all.iter()
            .map(|p| {
                let (v, much) = lock_point(p[0], p[1], 0.07);
                view.see(v, much)
            })
            .collect::<Vec<_>>()
    };
    let (a, b) = (see(&top), see(&under));
    pen.between(&a, &b, 10, |k, f| {
        let y = top[k][1] + (under[k][1] - top[k][1]) * f;
        let across = k as f32 / (top.len() - 1) as f32;
        let c = hair_color(0.28 + 0.3 * (across - 0.4).abs() + 0.2 * f, y, 0.9);
        let streak = 0.82 + 0.18 * (across * 57.0 + f * 3.0).sin();
        Color32::BLACK.lerp_to_gamma(c, streak)
    });
    // Beside the face, on both sides.
    lock(
        pen,
        &[[-0.13, -0.7], [-0.36, -0.46], [-0.4, -0.1], [-0.355, 0.2], [-0.45, 0.48], [-0.34, 0.74], [-0.4, 0.97]],
        0.175,
        0.09,
        31,
        9,
        1.0,
    );
    lock(
        pen,
        &[[-0.2, -0.62], [-0.335, -0.33], [-0.325, 0.02], [-0.38, 0.28], [-0.27, 0.55], [-0.29, 0.8]],
        0.085,
        0.12,
        32,
        5,
        0.92,
    );
    lock(
        pen,
        &[[0.0, -0.75], [0.31, -0.6], [0.42, -0.28], [0.385, 0.08], [0.41, 0.36], [0.33, 0.62], [0.42, 0.97]],
        0.17,
        0.08,
        33,
        9,
        1.0,
    );
    lock(
        pen,
        &[[0.22, -0.6], [0.35, -0.34], [0.34, 0.0], [0.31, 0.22], [0.4, 0.5], [0.27, 0.8]],
        0.075,
        0.11,
        34,
        5,
        0.9,
    );
    // The fringe, swept from the parting to the side.
    lock(
        pen,
        &[[-0.13, -0.74], [-0.02, -0.51], [0.14, -0.31], [0.29, -0.17], [0.37, 0.01], [0.43, 0.17]],
        0.2,
        0.115,
        35,
        10,
        1.0,
    );
    lock(pen, &[[-0.12, -0.73], [-0.1, -0.47], [0.02, -0.29], [0.18, -0.18], [0.34, -0.1]], 0.13, 0.13, 36, 6, 0.93);
    lock(pen, &[[-0.14, -0.74], [-0.2, -0.47], [-0.28, -0.27], [-0.34, -0.08], [-0.4, 0.1]], 0.15, 0.125, 37, 7, 0.96);
    // From the parting down to each side, over the top of her head and where the locks meet.
    flow(
        pen,
        &[[-0.12, -0.78], [0.16, -0.75], [0.38, -0.59], [0.44, -0.3]],
        &[[-0.13, -0.73], [-0.02, -0.53], [0.15, -0.34], [0.33, -0.15]],
        0.135,
        26,
        400,
        0.6,
    );
    flow(
        pen,
        &[[-0.14, -0.78], [-0.32, -0.69], [-0.43, -0.5], [-0.45, -0.24]],
        &[[-0.13, -0.73], [-0.19, -0.52], [-0.27, -0.33], [-0.34, -0.13]],
        0.135,
        16,
        500,
        0.6,
    );
    // A streak of cyan.
    let streak = spline(
        &[[-0.15, -0.69], [-0.34, -0.45], [-0.375, -0.12], [-0.335, 0.18], [-0.42, 0.46], [-0.33, 0.72], [-0.36, 0.9]],
        10,
    );
    let last = (streak.len() - 1) as f32;
    for (off, wide, a) in [(0.0, 0.015, 0.8), (0.026, 0.005, 0.6)] {
        let all: Vec<_> = (streak.iter().enumerate())
            .map(|(n, p)| {
                let f = n as f32 / last;
                let sway = (view.t * 1.3 + p[1] * 3.4 + noise(31, 3) * 6.0).sin() * 0.014 * smooth(-0.2, 0.9, p[1]);
                let (v, much) = lock_point(p[0] + off + sway, p[1], 0.125);
                let end = (std::f32::consts::PI * f).sin().max(0.0).powf(0.6);
                (view.see(v, much), wide * end, clear(rgb(76, 232, 252), a * end))
            })
            .collect();
        pen.ribbon(&all);
    }
    // Loose hairs.
    for n in 0..14_u32 {
        let s = if n % 2 == 0 { -1.0 } else { 1.0 };
        let x = 0.28 + 0.12 * noise(n, 11);
        let path = spline(
            &[
                [s * 0.1, -0.77],
                [s * x, -0.5],
                [s * (x - 0.03), -0.05 + 0.3 * noise(n, 12)],
                [s * (x + 0.09 * (noise(n, 13) - 0.3)), 0.35 + 0.55 * noise(n, 14)],
            ],
            10,
        );
        let last = (path.len() - 1) as f32;
        let all: Vec<_> = (path.iter().enumerate())
            .map(|(k, p)| {
                let sway = (view.t * 1.6 + p[1] * 4.0 + n as f32).sin() * 0.018 * smooth(-0.3, 0.8, p[1]);
                let (v, much) = lock_point(p[0] + sway, p[1], 0.11);
                (
                    view.see(v, much),
                    0.0038,
                    clear(rgb(206, 96, 196), 0.6 * smooth(0.0, 0.25, k as f32 / last) * (1.0 - k as f32 / last * 0.8)),
                )
            })
            .collect();
        pen.ribbon(&all);
    }
}

/// One picture on her visor: what Claude does, its colour, the time for its movement, and how much of it there is while one
/// goes over into the next.
#[derive(Clone, Copy)]
pub struct Screen {
    pub mood: Mood,
    pub color: Color32,
    pub t: f32,
    pub strength: f32,
}

/// A see-through visor before her eyes, that shows what Claude does: `u` from side to side (-1 to 1), `v` from its top down.
fn visor(pen: &mut Pen, screens: &[Screen]) {
    let view = pen.view;
    // It lies round her head.
    let at = |u: f32, v: f32| {
        let x = u * 0.43;
        let y = -0.135 + v * (0.23 - 0.05 * u * u * u * u) + 0.025 * u * u * (1.0 - v);
        view.see([x, y, 0.53 - 0.2 * u * u], 1.0)
    };
    let dim = |mood| if mood == Mood::Offline { 0.35 } else { 1.0 };
    // The glass is one, of all their colours as much as each is there.
    let Some(first) = screens.first() else { return };
    let mut sum = first.strength;
    let (mut color, mut on) = (first.color, dim(first.mood));
    for s in &screens[1..] {
        sum += s.strength;
        let part = s.strength / sum.max(1e-6);
        color = color.lerp_to_gamma(s.color, part);
        on += (dim(s.mood) - on) * part;
    }
    let line = |pen: &mut Pen, from: (f32, f32), to: (f32, f32), wide: f32, color: Color32| {
        let points: Vec<_> = (0..=8)
            .map(|n| n as f32 / 8.0)
            .map(|f| (at(from.0 + (to.0 - from.0) * f, from.1 + (to.1 - from.1) * f), wide, color))
            .collect();
        pen.ribbon(&points);
    };
    // The glass: hardly there, darker to its edges.
    let us: Vec<f32> = (0..=24).map(|n| n as f32 / 12.0 - 1.0).collect();
    let top: Vec<_> = us.iter().map(|u| at(*u, 0.0)).collect();
    let low: Vec<_> = us.iter().map(|u| at(*u, 1.0)).collect();
    pen.between(&top, &low, 6, |k, f| {
        let side = (k as f32 / 12.0 - 1.0).abs();
        let a = 0.035 + 0.1 * side * side + 0.06 * (2.0 * f - 1.0) * (2.0 * f - 1.0);
        clear(color, a * on)
    });
    for (v, wide) in [(0.0, 0.007), (1.0, 0.004)] {
        let rim: Vec<_> = us.iter().map(|u| (at(*u, v), wide, clear(color, on))).collect();
        pen.ribbon(&rim);
    }
    for s in [-1.0, 1.0] {
        line(pen, (s, 0.0), (s, 1.0), 0.012, clear(color, on));
    }
    for &Screen { mood, color, t, strength } in screens {
        let first = pen.d.mesh.vertices.len();
        picture(pen, mood, color, t);
        for v in &mut pen.d.mesh.vertices[first..] {
            v.color = v.color.gamma_multiply(strength);
        }
    }
}

/// What is on the glass for one state.
fn picture(pen: &mut Pen, mood: Mood, color: Color32, t: f32) {
    let view = pen.view;
    // It lies round her head.
    let at = |u: f32, v: f32| {
        let x = u * 0.43;
        let y = -0.135 + v * (0.23 - 0.05 * u * u * u * u) + 0.025 * u * u * (1.0 - v);
        view.see([x, y, 0.53 - 0.2 * u * u], 1.0)
    };
    let line = |pen: &mut Pen, from: (f32, f32), to: (f32, f32), wide: f32, color: Color32| {
        let points: Vec<_> = (0..=8)
            .map(|n| n as f32 / 8.0)
            .map(|f| (at(from.0 + (to.0 - from.0) * f, from.1 + (to.1 - from.1) * f), wide, color))
            .collect();
        pen.ribbon(&points);
    };
    let block = |pen: &mut Pen, (a, b): (f32, f32), (c, d): (f32, f32), color: Color32| {
        let top: Vec<_> = (0..=6).map(|n| at(a + (b - a) * n as f32 / 6.0, c)).collect();
        let low: Vec<_> = (0..=6).map(|n| at(a + (b - a) * n as f32 / 6.0, d)).collect();
        pen.between(&top, &low, 1, |_, _| color);
    };
    let white = color.lerp_to_gamma(Color32::WHITE, 0.6);
    let wave = |speed: f32| 0.5 + 0.5 * (t * speed).sin();
    match mood {
        // Off.
        Mood::Offline => {}
        // Now and then a light goes over the glass.
        Mood::Idle => {
            let u = (t % 6.0) / 1.4 * 2.6 - 1.3;
            if u.abs() < 0.9 {
                line(pen, (u + 0.08, 0.05), (u - 0.08, 0.95), 0.03, clear(white, 0.35));
            }
        }
        // A small ring turns at one side.
        Mood::Background => {
            let c = at(0.72, 0.5);
            let from = t * 0.5;
            pen.d.arc(c, (0.026 * view.size, 0.04 * view.size), (from, from + 0.7), |_| white);
        }
        // Three dots, one after the other.
        Mood::Waiting => {
            for n in 0..3 {
                let up = (t * 4.0 - n as f32 * 0.9).sin().max(0.0);
                let c = at(-0.22 + 0.22 * n as f32, 0.6 - 0.25 * up);
                pen.d.disc(c, (0.022 + 0.01 * up) * view.size, clear(white, 0.5 + 0.5 * up));
            }
        }
        // Points that find each other.
        Mood::Thinking => {
            let points: Vec<(f32, f32)> = (0..9_u32)
                .map(|n| {
                    let u = -0.84 + 0.21 * n as f32 + 0.05 * (t * (0.7 + noise(n, 1))).sin();
                    (u, 0.5 + 0.33 * (t * (0.9 + noise(n, 2)) + n as f32 * 2.1).sin())
                })
                .collect();
            for n in 0..8 {
                let lit = (t * 2.2 - n as f32 * 0.5).sin().max(0.0);
                line(pen, points[n], points[n + 1], 0.006, clear(white, 0.35 + 0.65 * lit));
                if n < 7 {
                    line(pen, points[n], points[n + 2], 0.0035, clear(color, 0.6));
                }
            }
            for &(u, v) in &points {
                pen.d.disc(at(u, v), 0.015 * view.size, white);
            }
        }
        // Her voice.
        Mood::Writing => {
            for n in 0..27 {
                let u = n as f32 / 15.0 - 0.867;
                let loud = ((t * 9.0 + n as f32 * 0.8).sin() * (t * 4.1 - n as f32 * 0.35).sin()).abs();
                let high = 0.07 + 0.38 * loud * (1.0 - u * u * 0.7);
                line(pen, (u, 0.5 - high), (u, 0.5 + high), 0.013, white);
            }
        }
        // Lines of a text go up, the one she reads is bright.
        Mood::Reading => {
            for n in 0..4_u32 {
                let v = (n as f32 / 4.0 - t * 0.55).rem_euclid(1.0) * 0.86 + 0.08;
                let row = n + ((t * 0.55 + (3 - n) as f32 / 4.0).floor() as u32) * 4;
                let read = (v - 0.5).abs() < 0.13;
                let c = if read { white } else { clear(color, 0.7) };
                let mut u = -0.8;
                for w in 0..6_u32 {
                    let wide = 0.08 + 0.2 * noise(row, w);
                    if u + wide > 0.82 {
                        break;
                    }
                    line(pen, (u, v), (u + wide, v), 0.012, c);
                    u += wide + 0.07;
                }
            }
        }
        // A line goes, another comes.
        Mood::Editing => {
            let done = (t * 0.6).fract();
            let (red, green) = (rgb(255, 84, 104), rgb(74, 238, 160));
            line(pen, (-0.62, 0.3), (-0.62 + 1.4 * (1.0 - done), 0.3), 0.024, red);
            line(pen, (-0.62, 0.72), (-0.62 + 1.4 * done, 0.72), 0.024, green);
            line(pen, (-0.82, 0.3), (-0.73, 0.3), 0.015, red);
            line(pen, (-0.82, 0.72), (-0.73, 0.72), 0.015, green);
            line(pen, (-0.775, 0.6), (-0.775, 0.84), 0.015, green);
            line(pen, (-0.62 + 1.4 * done, 0.58), (-0.62 + 1.4 * done, 0.86), 0.016, Color32::WHITE);
        }
        // A command line: the sign, and what runs past.
        Mood::Running => {
            line(pen, (-0.8, 0.22), (-0.66, 0.5), 0.028, white);
            line(pen, (-0.66, 0.5), (-0.8, 0.78), 0.028, white);
            if (t * 2.0).fract() < 0.6 {
                line(pen, (-0.56, 0.78), (-0.4, 0.78), 0.028, white);
            }
            for n in 0..14_u32 {
                let u = (noise(n, 4) - t * (0.35 + 0.3 * noise(n, 5))).rem_euclid(1.0) * 1.1 - 0.25;
                let v = 0.2 + 0.2 * (n % 4) as f32;
                line(pen, (u, v), ((u + 0.05 + 0.1 * noise(n, 6)).min(0.88), v), 0.011, clear(color, 0.85));
            }
        }
        // One of her sends out small ones.
        Mood::Agents => {
            let home = (0.0, 0.5);
            for (n, to) in [(-0.7, 0.28), (-0.38, 0.74), (0.38, 0.28), (0.7, 0.72)].into_iter().enumerate() {
                let go = (t * 0.8 + n as f32 * 0.23).fract();
                line(pen, home, to, 0.005, clear(color, 0.65));
                pen.d.disc(at(home.0 + (to.0 - home.0) * go, home.1 + (to.1 - home.1) * go), 0.012 * view.size, white);
                pen.d.square(at(to.0, to.1), 0.032 * view.size, white);
            }
            pen.d.square(at(home.0, home.1), 0.048 * view.size, white);
        }
        // Two wheels that work.
        Mood::Working => {
            for (u, v, r, way) in [(-0.16, 0.5, 0.06, 0.25_f32), (0.16, 0.5, 0.045, -0.35)] {
                let c = at(u, v);
                let r = r * view.size;
                pen.d.ring(c, r * 0.62, r * 0.3, white);
                for n in 0..8 {
                    let from = n as f32 / 8.0 + t * way;
                    pen.d.arc(c, (r * 0.7, r * 1.12), (from, from + 0.06), |_| white);
                }
            }
        }
        // Pressed together from both sides.
        Mood::Compacting => {
            for s in [-1.0, 1.0] {
                for n in 0..3 {
                    let far = 1.0 - (t * 0.9 + n as f32 / 3.0).fract();
                    let u = s * (0.12 + 0.7 * far);
                    let c = clear(white, 1.0 - 0.6 * far);
                    line(pen, (u + s * 0.1, 0.18), (u, 0.5), 0.022, c);
                    line(pen, (u, 0.5), (u + s * 0.1, 0.82), 0.022, c);
                }
            }
            block(pen, (-0.04, 0.04), (0.2, 0.8), white);
        }
        // The signal breaks up.
        Mood::Retrying => {
            let step = (t * 10.0) as u32;
            for n in 0..16_u32 {
                let u = noise(n, step) * 1.6 - 0.85;
                let v = noise(n + 31, step) * 0.76 + 0.12;
                block(pen, (u, (u + 0.04 + 0.2 * noise(n, step + 9)).min(0.9)), (v, v + 0.07), clear(color, 0.75));
            }
            line(pen, (-0.08, 0.2), (0.08, 0.8), 0.026, Color32::WHITE);
            line(pen, (0.08, 0.2), (-0.08, 0.8), 0.026, Color32::WHITE);
        }
        // A large question that beats, and arrows to it.
        Mood::Asking => {
            let beat = 0.55 + 0.45 * wave(5.0);
            let c = clear(white, beat);
            let hook = [(-0.075, 0.3), (-0.05, 0.16), (0.02, 0.12), (0.08, 0.24), (0.06, 0.4), (0.0, 0.5), (0.0, 0.64)];
            for pair in hook.windows(2) {
                line(pen, pair[0], pair[1], 0.028, c);
            }
            pen.d.disc(at(0.0, 0.84), 0.019 * view.size, c);
            for s in [-1.0, 1.0] {
                let u = s * (0.34 + 0.06 * wave(5.0));
                line(pen, (u + s * 0.16, 0.22), (u, 0.5), 0.022, c);
                line(pen, (u, 0.5), (u + s * 0.16, 0.78), 0.022, c);
            }
        }
        // What is left runs out.
        Mood::Limit => {
            let left = 1.0 - (t / 12.0).fract();
            block(pen, (-0.72, 0.72), (0.34, 0.66), clear(color, 0.25));
            block(pen, (-0.72, -0.72 + 1.44 * left), (0.34, 0.66), color);
            for s in [-1.0, 1.0] {
                line(pen, (s * 0.76, 0.22), (s * 0.76, 0.78), 0.018, white);
            }
        }
    }
}

/// Half the width of all of her at a height, for the lines of the hologram.
fn silhouette(y: f32) -> f32 {
    const ALL: [[f32; 2]; 9] = [
        [-0.66, 0.0],
        [-0.61, 0.25],
        [-0.47, 0.41],
        [-0.22, 0.46],
        [0.1, 0.48],
        [0.4, 0.54],
        [0.68, 0.59],
        [0.85, 0.6],
        [1.0, 0.64],
    ];
    let n = ALL.partition_point(|p| p[0] < y).clamp(1, ALL.len() - 1);
    let (a, b) = (ALL[n - 1], ALL[n]);
    a[1] + (b[1] - a[1]) * ((y - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0)
}

/// Makes light of her: cooler, a little see-through, gone at her lower end, with the lines of a projector over her.
fn hologram(pen: &mut Pen, first: usize, light: Color32) {
    let view = pen.view;
    for (n, v) in pen.d.mesh.vertices.iter_mut().enumerate().skip(first) {
        let tint = pen.kept.iter().find(|k| k.0.contains(&n)).map_or(0.24, |k| k.1);
        let [r, g, b, a] = v.color.to_array();
        if a == 0 {
            continue;
        }
        let y = (v.pos.y - view.middle.y) / view.size;
        let bright = (0.3 * f32::from(r) + 0.55 * f32::from(g) + 0.15 * f32::from(b)) / f32::from(a);
        let holo = rgb(52, 16, 120).lerp_to_gamma(rgb(70, 196, 255), smooth(0.08, 0.6, bright));
        let holo = holo.lerp_to_gamma(rgb(226, 250, 255), smooth(0.6, 1.0, bright));
        let own = Color32::from_rgb(
            (u32::from(r) * 255 / u32::from(a)) as u8,
            (u32::from(g) * 255 / u32::from(a)) as u8,
            (u32::from(b) * 255 / u32::from(a)) as u8,
        );
        let seen = own.lerp_to_gamma(holo, tint);
        // Gone at the bottom, as from a projector below her.
        let there = f32::from(a) / 255.0 * (1.0 - 0.8 * smooth(0.62, 1.0, y));
        v.color = seen.gamma_multiply((if tint < 0.2 { 1.0 } else { 0.95 }) * there);
    }
    // Lines that go up slowly.
    let high = 0.034;
    let from = -0.82 + (view.t * 0.03).rem_euclid(high);
    for n in 0..54 {
        let y = from + n as f32 * high;
        let half = silhouette(y) * 0.96;
        if y > 1.0 || half <= 0.02 {
            continue;
        }
        let across = |dy: f32| [-half, 0.0, half].map(|x| view.middle + vec2(x, y + dy) * view.size);
        let (a, b) = (across(0.0), across(high * 0.28));
        pen.between(&a, &b, 1, |k, _| clear(rgb(8, 2, 20), if k == 1 { 0.11 } else { 0.0 }));
    }
    // A brighter one goes over her.
    let y = 1.0 - (view.t * 0.28).fract() * 2.2;
    if y > -0.75 {
        let half = silhouette(y);
        let ends = (view.middle + vec2(-half, y) * view.size, view.middle + vec2(half, y) * view.size);
        pen.d.line_halo(ends, 0.14 * view.size, clear(light, 0.22));
    }
    // The light she comes from.
    for n in 0..3_u32 {
        let r = 0.62 - 0.14 * n as f32;
        let edge: Vec<_> = (0..=40)
            .map(|k| {
                let (sin, cos) = (k as f32 / 40.0 * std::f32::consts::TAU).sin_cos();
                let at = view.middle + vec2(cos * r, 0.945 + sin * r * 0.07) * view.size;
                (at, 0.007, clear(light, (0.65 - 0.18 * n as f32) * (0.65 + 0.35 * sin)))
            })
            .collect();
        pen.ribbon(&edge);
    }
    // Specks of light that rise.
    for n in 0..14_u32 {
        let up = (noise(n, 91) + view.t * (0.03 + 0.05 * noise(n, 92))).fract();
        let x = (noise(n, 93) - 0.5) * 1.5;
        let at = view.middle + vec2(x, 0.95 - 1.7 * up) * view.size;
        pen.d.disc(at, (0.004 + 0.006 * noise(n, 94)) * view.size, shine(light, (1.0 - up) * 0.8));
    }
}

/// All of her, `iris` the colour of her eyes and implants. `screens`: what her visor shows; none: she wears none.
pub fn draw(d: &mut Drawing, view: View, iris: Color32, screens: &[Screen]) {
    let mut pen = Pen { d, view, kept: Vec::new() };
    let first = pen.d.mesh.vertices.len();
    hair_behind(&mut pen);
    body(&mut pen);
    let skin = pen.d.mesh.vertices.len();
    face(&mut pen);
    painted(&mut pen);
    for s in [-1.0, 1.0] {
        pen.soft_spot(0.215 * s, 0.115, (0.12, 0.075), clear(rgb(226, 90, 126), 0.22));
    }
    // Under her cheekbones.
    for s in [-1.0, 1.0] {
        pen.soft_spot(0.24 * s, 0.22, (0.07, 0.1), clear(rgb(120, 62, 106), 0.24));
    }
    nose(&mut pen);
    lips(&mut pen);
    // Her own eyes come first in the list: they stay as gold as they are.
    let end = pen.d.mesh.vertices.len();
    implants(&mut pen, iris);
    for s in [-1.0, 1.0] {
        eye(&mut pen, s, iris);
    }
    pen.kept.push((skin..end, 0.07));
    pen.kept.push((end..pen.d.mesh.vertices.len(), 0.04));
    hair_front(&mut pen);
    hologram(&mut pen, first, rgb(96, 220, 255));
    visor(&mut pen, screens);
    // Light from her eyes on the air.
    let at = view.skin(0.0, 0.0, 0.1);
    pen.d.glow(at, 0.9 * view.size, shine(rgb(150, 60, 220), 1.0), 0.05);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    #[test]
    fn a_picture_of_her_is_small_enough_for_the_phone_and_stays_in_her_place() {
        for flat in [false, true] {
            for (turn, mouth) in [(vec2(-1.0, -1.0), 0.0), (vec2(1.0, 1.0), 1.0), (Vec2::ZERO, 0.3)] {
                let mut d = Drawing::new(2.0);
                let view =
                    View { middle: pos2(0.0, 0.0), size: 100.0, turn, gaze: turn, open: 1.0, mouth, flat, t: 3.0 };
                for mood in Mood::ALL {
                    d = Drawing::new(2.0);
                    draw(
                        &mut d,
                        view,
                        rgb(248, 230, 50),
                        &[Screen { mood, color: rgb(110, 240, 250), t: 3.0, strength: 1.0 }],
                    );
                    assert!(d.mesh.vertices.len() < 60_000, "{}", d.mesh.vertices.len());
                }
                assert!(d.mesh.is_valid() && d.mesh.vertices.iter().all(|v| v.pos.is_finite()));
                assert!(d.mesh.vertices.len() < 60_000, "{}", d.mesh.vertices.len());
                let seen = d.mesh.vertices.iter().filter(|v| v.color.a() > 8);
                let out: Vec<_> = seen.filter(|v| v.pos.x.abs() > 101.0 || v.pos.y.abs() > 108.0).collect();
                assert!(out.is_empty(), "{:?}", out.first().map(|v| v.pos));
            }
        }
    }
}
