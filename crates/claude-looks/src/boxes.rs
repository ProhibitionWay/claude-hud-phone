//! Solid boxes in space, for Clawd in 3D: lit from above, with bevelled edges, all turned the same way. There is no depth
//! buffer, so what hides something else is drawn after it.

use crate::solid::{Pose, Vec3, dot, plus, times, unit};
use egui::{Color32, Mesh, Pos2, Vec2, pos2, vec2};

/// `[right, up, to who looks]`, in the pixels of Clawd, from between the feet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solid {
    pub min: Vec3,
    pub max: Vec3,
    pub color: Color32,
}

/// From where one looks: a little from above, and from the side of the arm that does the work.
#[derive(Clone, Copy)]
pub struct View {
    pose: Pose,
    /// Where the feet are on screen, and how big one pixel of Clawd is.
    feet: Pos2,
    unit: f32,
}

/// How far away the eye is.
const AWAY: f32 = 62.0;
/// Where the light comes from, as one sees it.
const LIGHT: Vec3 = [-0.4, 0.72, 0.56];

impl View {
    /// `side` and `above`: parts of a whole turn.
    pub fn new(feet: Pos2, unit: f32, (side, above): (f32, f32)) -> View {
        View { pose: Pose::STILL.then(1, side).then(0, above), feet, unit }
    }

    pub fn see(&self, v: Vec3) -> Pos2 {
        let v = self.pose.of(v);
        let near = self.unit / (1.0 - v[2] / AWAY);
        pos2(self.feet.x + v[0] * near, self.feet.y - v[1] * near)
    }

    /// How much light a side gets that looks this way: 1 for the front.
    fn lit(&self, normal: Vec3) -> f32 {
        let light = |v| dot(self.pose.of(v), LIGHT);
        1.0 + 0.6 * (light(normal) - light([0.0, 0.0, 1.0]))
    }

    /// Draws them all. `soft`: how wide one pixel of the screen is.
    pub fn draw(&self, mesh: &mut Mesh, all: &[Solid], soft: f32, light: f32) {
        let eye = self.pose.back([0.0, 0.0, AWAY]);
        for n in order(all, eye) {
            self.solid(mesh, &all[n], eye, soft, light);
        }
    }

    fn solid(&self, mesh: &mut Mesh, s: &Solid, eye: Vec3, soft: f32, light: f32) {
        let thin = (0..3).map(|k| s.max[k] - s.min[k]).fold(f32::MAX, f32::min);
        if thin <= 0.0 {
            return;
        }
        let bevel = (0.22 * thin).min(0.45);
        // Each corner is cut off: one point of it on each of its three sides.
        let point = |corner: [bool; 3], side: usize| -> Vec3 {
            std::array::from_fn(|k| {
                let cut = if k == side { 0.0 } else { bevel };
                if corner[k] { s.max[k] - cut } else { s.min[k] + cut }
            })
        };
        let way = |up: bool| if up { 1.0 } else { -1.0 };
        let mut faces: Vec<(Vec3, Vec<Vec3>)> = Vec::with_capacity(26);
        for side in 0..3 {
            let (a, b) = ((side + 1) % 3, (side + 2) % 3);
            for up in [false, true] {
                let at = |x: bool, y: bool| {
                    let mut corner = [up; 3];
                    (corner[a], corner[b]) = (x, y);
                    corner
                };
                let mut normal = [0.0; 3];
                normal[side] = way(up);
                let round = [(false, false), (true, false), (true, true), (false, true)];
                faces.push((normal, round.map(|(x, y)| point(at(x, y), side)).into()));
                // The edge between this side and the next, along the third.
                for next in [false, true] {
                    let mut normal = normal;
                    normal[a] = way(next);
                    let (from, to) = (at(next, false), at(next, true));
                    faces.push((unit(normal), vec![point(from, side), point(to, side), point(to, a), point(from, a)]));
                }
            }
        }
        for n in 0..8 {
            let corner = [n & 1 > 0, n & 2 > 0, n & 4 > 0];
            faces.push((unit(corner.map(way)), (0..3).map(|side| point(corner, side)).collect()));
        }
        let middle = (s.min[1] + s.max[1]) / 2.0;
        let mut seen: Vec<(Pos2, Color32)> = Vec::new();
        // The edges of the sides seen so far that no other one has met yet, and where two have met.
        let (mut open, mut inner): (Vec<Edge>, Vec<Edge>) = (Vec::new(), Vec::new());
        for (normal, points) in faces {
            if dot(normal, plus(eye, times(points[0], -1.0))) <= 0.0 {
                continue;
            }
            let first = mesh.vertices.len() as u32;
            for p in &points {
                // A little lighter to the top.
                let shade = self.lit(normal) + 0.05 * (p[1] - middle) / (s.max[1] - middle);
                let (at, color) = (self.see(*p), shaded(s.color, shade).gamma_multiply(light));
                mesh.colored_vertex(at, color);
                seen.push((at, color));
            }
            let own = &seen[seen.len() - points.len()..];
            for n in 0..own.len() {
                let (a, b) = (own[n], own[(n + 1) % own.len()]);
                match open.iter().position(|e| (e[0].0, e[1].0) == (a.0, b.0) || (e[0].0, e[1].0) == (b.0, a.0)) {
                    Some(at) => {
                        let [c, d] = open.swap_remove(at);
                        let (c, d) = if c.0 == a.0 { (c, d) } else { (d, c) };
                        inner.push([(a.0, a.1.lerp_to_gamma(c.1, 0.5)), (b.0, b.1.lerp_to_gamma(d.1, 0.5))]);
                    }
                    None => open.push([a, b]),
                }
            }
            for n in 2..points.len() as u32 {
                mesh.add_triangle(first, first + n - 1, first + n);
            }
        }
        inner.iter().for_each(|edge| blend(mesh, edge, soft));
        soften(mesh, outline(seen), soft);
    }
}

/// Darker below 1, and whiter above it.
fn shaded(color: Color32, by: f32) -> Color32 {
    if by <= 1.0 {
        Color32::BLACK.lerp_to_gamma(color, by.max(0.0))
    } else {
        color.lerp_to_gamma(Color32::WHITE, (by - 1.0).min(1.0))
    }
}

/// What is drawn first, so that nothing covers what is in front of it.
fn order(all: &[Solid], eye: Vec3) -> Vec<usize> {
    // There is a level between them, with `a` on the far side and the eye on the other one.
    let behind = |a: &Solid, b: &Solid| {
        (0..3).any(|k| {
            (a.max[k] <= b.min[k] + 0.001 && eye[k] >= a.max[k]) || (a.min[k] >= b.max[k] - 0.001 && eye[k] <= a.min[k])
        })
    };
    let first = |a: usize, b: usize| behind(&all[a], &all[b]) && !behind(&all[b], &all[a]);
    let mut left: Vec<usize> = (0..all.len()).collect();
    let mut done = Vec::with_capacity(all.len());
    while !left.is_empty() {
        let next = left.iter().position(|b| left.iter().all(|a| a == b || !first(*a, *b))).unwrap_or(0);
        done.push(left.remove(next));
    }
    done
}

/// The points around all of these, one after the other.
fn outline(mut points: Vec<(Pos2, Color32)>) -> Vec<(Pos2, Color32)> {
    points.sort_by(|a, b| a.0.x.total_cmp(&b.0.x).then(a.0.y.total_cmp(&b.0.y)));
    points.dedup_by(|a, b| (a.0 - b.0).length() < 0.001);
    let half = |points: &mut dyn Iterator<Item = &(Pos2, Color32)>| {
        let mut all: Vec<(Pos2, Color32)> = Vec::new();
        for p in points {
            while let [.., a, b] = &all[..] {
                let (u, v) = (b.0 - a.0, p.0 - b.0);
                if u.x * v.y - u.y * v.x > 0.0 {
                    break;
                }
                all.pop();
            }
            all.push(*p);
        }
        all.pop();
        all
    };
    let mut all = half(&mut points.iter());
    all.extend(half(&mut points.iter().rev()));
    all
}

type Edge = [(Pos2, Color32); 2];

/// Where two sides meet: from the one colour to the other within two pixels, instead of in steps.
fn blend(mesh: &mut Mesh, [a, b]: &Edge, soft: f32) {
    let across = (b.0 - a.0).normalized().rot90() * soft;
    let first = mesh.vertices.len() as u32;
    for (at, color) in [a, b] {
        mesh.colored_vertex(*at - across, Color32::TRANSPARENT);
        mesh.colored_vertex(*at, *color);
        mesh.colored_vertex(*at + across, Color32::TRANSPARENT);
    }
    for n in [0, 1] {
        mesh.add_triangle(first + n, first + n + 1, first + n + 3);
        mesh.add_triangle(first + n + 1, first + n + 3, first + n + 4);
    }
}

/// A soft edge around it, one pixel wide.
fn soften(mesh: &mut Mesh, around: Vec<(Pos2, Color32)>, soft: f32) {
    let many = around.len();
    if many < 3 {
        return;
    }
    let first = mesh.vertices.len() as u32;
    let out = |way: Vec2| vec2(way.y, -way.x).normalized();
    for n in 0..many {
        let (before, (at, color), after) = (around[(n + many - 1) % many].0, around[n], around[(n + 1) % many].0);
        let (a, b) = (out(at - before), out(after - at));
        let way = (a + b) / (1.0 + a.dot(b)).max(0.3);
        mesh.colored_vertex(at, color);
        mesh.colored_vertex(at + way * soft, Color32::TRANSPARENT);
    }
    for n in 0..many as u32 {
        let (a, b) = (first + 2 * n, first + 2 * ((n + 1) % many as u32));
        mesh.add_triangle(a, a + 1, b);
        mesh.add_triangle(a + 1, b, b + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube(x: f32, y: f32, z: f32) -> Solid {
        Solid { min: [x, y, z], max: [x + 1.0, y + 1.0, z + 1.0], color: Color32::RED }
    }

    #[test]
    fn what_is_in_front_is_drawn_last() {
        let eye = [10.0, 10.0, 60.0];
        let all = [cube(0.0, 0.0, 5.0), cube(0.0, 0.0, 0.0), cube(0.0, 1.0, 0.0), cube(1.0, 0.0, 0.0)];
        let order = order(&all, eye);
        let at = |n: usize| order.iter().position(|o| *o == n).unwrap();
        assert!(at(1) < at(0) && at(1) < at(2) && at(1) < at(3), "{order:?}");
    }

    #[test]
    fn a_box_is_closed_and_has_a_soft_edge_outside() {
        let mut mesh = Mesh::default();
        View::new(Pos2::ZERO, 10.0, (-0.05, 0.03)).draw(&mut mesh, &[cube(0.0, 0.0, 0.0)], 1.0, 1.0);
        assert!(mesh.is_valid());
        let size = |clear: bool| {
            let mut all = egui::Rect::NOTHING;
            mesh.vertices.iter().filter(|v| (v.color.a() == 0) == clear).for_each(|v| all.extend_with(v.pos));
            all
        };
        assert!(size(true).contains_rect(size(false)) && size(true).width() < size(false).width() + 4.0);
    }
}
