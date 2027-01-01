//! Clean shapes with soft edges, all in one mesh, so that light can run out along them and the whole can be bent.

use egui::{Color32, Mesh, Pos2, Vec2, pos2, vec2};
use std::f32::consts::TAU;

pub struct Drawing {
    pub mesh: Mesh,
    /// How wide an edge is: one pixel of the screen.
    soft: f32,
}

/// `turn` from the top, clockwise, 0 to 1.
pub fn on_circle(middle: Pos2, r: f32, turn: f32) -> Pos2 {
    let (sin, cos) = (turn * TAU).sin_cos();
    middle + vec2(sin, -cos) * r
}

/// From one side to the other: where, and how strong.
const FADING: [(f32, f32); 7] =
    [(-1.0, 0.0), (-0.66, 0.12), (-0.33, 0.45), (0.0, 1.0), (0.33, 0.45), (0.66, 0.12), (1.0, 0.0)];

/// Adds light to what is behind it instead of covering it.
pub fn shine(c: Color32, strength: f32) -> Color32 {
    let [r, g, b, _] = c.gamma_multiply(strength.clamp(0.0, 1.0)).to_array();
    Color32::from_rgba_premultiplied(r, g, b, 0)
}

impl Drawing {
    /// How wide one pixel of the screen is.
    pub fn soft(&self) -> f32 {
        self.soft
    }

    pub fn new(pixels_per_point: f32) -> Self {
        Self { mesh: Mesh::default(), soft: 1.0 / pixels_per_point }
    }

    /// Rows of `columns` points each, filled in between.
    pub fn sheet(&mut self, columns: usize, points: impl Iterator<Item = (Pos2, Color32)>) {
        let first = self.mesh.vertices.len();
        for (at, color) in points {
            self.mesh.colored_vertex(at, color);
        }
        let rows = (self.mesh.vertices.len() - first) / columns;
        for y in 1..rows {
            for x in 1..columns {
                let d = (first + y * columns + x) as u32;
                let (a, b, c) = (d - columns as u32 - 1, d - columns as u32, d - 1);
                self.mesh.add_triangle(a, b, c);
                self.mesh.add_triangle(b, c, d);
            }
        }
    }

    /// The soft edges of something so wide: how far from its middle, and how strong.
    fn edges(&self, wide: f32) -> [(f32, f32); 4] {
        let (inside, outside) = ((wide - self.soft).max(0.0) / 2.0, (wide + self.soft) / 2.0);
        let strong = (wide / self.soft).min(1.0);
        [(-outside, 0.0), (-inside, strong), (inside, strong), (outside, 0.0)]
    }

    /// Around `middle` from one turn to another, over these radii, each with its strength. `color` gets the turn.
    fn around(&mut self, middle: Pos2, radii: &[(f32, f32)], (from, to): (f32, f32), color: impl Fn(f32) -> Color32) {
        let most = radii.iter().fold(1.0_f32, |a, r| a.max(r.0));
        let steps = ((to - from).abs() * TAU * most / 2.5).ceil().clamp(4.0, 900.0) as usize;
        let mut turns: Vec<(f32, f32)> =
            (0..=steps).map(|n| (from + (to - from) * n as f32 / steps as f32, 1.0)).collect();
        if to - from < 0.9999 {
            let end = self.soft / (most * TAU);
            turns.insert(0, (from - end, 0.0));
            turns.push((to + end, 0.0));
        }
        let points = turns.iter().flat_map(|&(turn, end)| {
            let color = color(turn.clamp(from, to));
            radii.iter().map(move |&(r, s)| (on_circle(middle, r.max(0.0), turn), color.gamma_multiply(s * end)))
        });
        let points: Vec<_> = points.collect();
        self.sheet(radii.len(), points.into_iter());
    }

    /// Part of a ring, between these radii.
    pub fn arc(&mut self, middle: Pos2, (inner, outer): (f32, f32), turns: (f32, f32), color: impl Fn(f32) -> Color32) {
        let radii = self.edges(outer - inner).map(|(r, s)| ((inner + outer) / 2.0 + r, s));
        self.around(middle, &radii, turns, color);
    }

    /// Light along part of a ring, that gets less to both sides.
    pub fn halo(&mut self, middle: Pos2, r: f32, wide: f32, turns: (f32, f32), color: impl Fn(f32) -> Color32) {
        let radii = FADING.map(|(off, s)| (r + off * wide / 2.0, s));
        self.around(middle, &radii, turns, |turn| shine(color(turn), 1.0));
    }

    /// A square that stands on a corner.
    pub fn square(&mut self, middle: Pos2, r: f32, color: Color32) {
        let points = [vec2(-r, 0.0), vec2(0.0, r), vec2(r, 0.0)].map(|v| (middle.x + v.x, v.y));
        self.between(points.into_iter().map(|(x, half)| (x, middle.y - half, middle.y + half)), color);
    }

    /// A piece of one line of a picture: from the top down, from where to where, in which color.
    pub fn slat(&mut self, rows: [(Pos2, Pos2, Color32); 6]) {
        self.sheet(2, rows.into_iter().flat_map(|(a, b, color)| [(a, color), (b, color)]));
    }

    pub fn ring(&mut self, middle: Pos2, r: f32, wide: f32, color: Color32) {
        self.arc(middle, (r - wide / 2.0, r + wide / 2.0), (0.0, 1.0), |_| color);
    }

    pub fn disc(&mut self, middle: Pos2, r: f32, color: Color32) {
        let soft = self.soft / 2.0;
        self.around(middle, &[(0.0, 1.0), ((r - soft).max(0.0), 1.0), (r + soft, 0.0)], (0.0, 1.0), |_| color);
    }

    /// Light around a point that gets less to the outside.
    pub fn glow(&mut self, middle: Pos2, r: f32, color: Color32, strength: f32) {
        let radii: [_; 7] = std::array::from_fn(|n| (r * n as f32 / 6.0, (1.0 - n as f32 / 6.0).powi(2)));
        self.around(middle, &radii, (0.0, 1.0), |_| shine(color, strength));
    }

    /// A straight line, that may change its color on the way.
    pub fn line(&mut self, (from, to): (Pos2, Pos2), wide: f32, (start, end): (Color32, Color32)) {
        let way = to - from;
        if way.length() < 0.01 {
            return;
        }
        let (ahead, across): (Vec2, Vec2) = (way.normalized() * self.soft, way.normalized().rot90());
        let along = [(from - ahead, start, 0.0), (from, start, 1.0), (to, end, 1.0), (to + ahead, end, 0.0)];
        let edges = self.edges(wide);
        let points =
            along.into_iter().flat_map(|(p, c, s)| edges.map(|(off, e)| (p + across * off, c.gamma_multiply(s * e))));
        self.sheet(4, points);
    }

    /// Light along a straight line, that gets less to both sides.
    pub fn line_halo(&mut self, (from, to): (Pos2, Pos2), wide: f32, color: Color32) {
        let across = (to - from).normalized().rot90() * wide / 2.0;
        let color = shine(color, 1.0);
        let points =
            [from, to].into_iter().flat_map(|p| FADING.map(|(o, s)| (p + across * o, color.gamma_multiply(s))));
        self.sheet(FADING.len(), points);
    }

    /// What lies between two curves: for each `x` its top and bottom.
    pub fn between(&mut self, curves: impl Iterator<Item = (f32, f32, f32)>, color: Color32) {
        let soft = self.soft;
        let points = curves.flat_map(|(x, top, bottom)| {
            let (middle, half) = ((top + bottom) / 2.0, ((bottom - top) / 2.0).max(0.0));
            let (inside, outside) = ((half - soft / 2.0).max(0.0), if half > 0.0 { half + soft / 2.0 } else { 0.0 });
            let strong = (2.0 * half / soft).min(1.0);
            [(-outside, 0.0), (-inside, strong), (inside, strong), (outside, 0.0)]
                .map(|(y, s)| (pos2(x, middle + y), color.gamma_multiply(s)))
        });
        let points: Vec<_> = points.collect();
        self.sheet(4, points.into_iter());
    }

    /// A line through these points, that changes its colour on the way.
    pub fn path(&mut self, points: &[(Pos2, Color32)], wide: f32) {
        let edges = self.edges(wide);
        let last = points.len().saturating_sub(1);
        let all: Vec<_> = (points.iter().enumerate())
            .flat_map(|(n, (p, color))| {
                let way = (points[(n + 1).min(last)].0 - points[n.saturating_sub(1)].0).normalized().rot90();
                edges.map(|(off, s)| (*p + way * off, color.gamma_multiply(s)))
            })
            .collect();
        self.sheet(4, all.into_iter());
    }

    /// Light along these points, that gets less to both sides.
    pub fn path_halo(&mut self, points: &[(Pos2, Color32)], wide: f32) {
        let last = points.len().saturating_sub(1);
        let all: Vec<_> = (points.iter().enumerate())
            .flat_map(|(n, (p, color))| {
                let way = (points[(n + 1).min(last)].0 - points[n.saturating_sub(1)].0).normalized().rot90();
                FADING.map(|(off, s)| (*p + way * off * wide / 2.0, color.gamma_multiply(s)))
            })
            .collect();
        self.sheet(FADING.len(), all.into_iter());
    }

    /// What lies within these corners, and gets the colour of its middle there.
    pub fn plate(&mut self, middle: (Pos2, Color32), corners: &[(Pos2, Color32)]) {
        let first = self.mesh.vertices.len() as u32;
        for (at, color) in std::iter::once(&middle).chain(corners) {
            self.mesh.colored_vertex(*at, *color);
        }
        let many = corners.len() as u32;
        for n in 0..many {
            self.mesh.add_triangle(first, first + 1 + n, first + 1 + (n + 1) % many);
        }
    }

    /// A line through these points.
    pub fn curve(&mut self, points: &[Pos2], wide: f32, color: Color32) {
        let edges = self.edges(wide);
        let last = points.len().saturating_sub(1);
        let all = points.iter().enumerate().flat_map(|(n, p)| {
            let way = (points[(n + 1).min(last)] - points[n.saturating_sub(1)]).normalized().rot90();
            edges.map(|(off, s)| (*p + way * off, color.gamma_multiply(s)))
        });
        let all: Vec<_> = all.collect();
        self.sheet(4, all.into_iter());
    }
}
