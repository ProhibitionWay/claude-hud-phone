//! Lines of light in space: turned, seen a little from above, brighter in front than behind.

use crate::vector::{Drawing, shine};
use egui::{Color32, Pos2, pos2};
use std::{collections::HashMap, f32::consts::TAU, sync::OnceLock};

pub type Vec3 = [f32; 3];

pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn times(a: Vec3, by: f32) -> Vec3 {
    a.map(|n| n * by)
}

pub fn plus(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn unit(a: Vec3) -> Vec3 {
    times(a, 1.0 / dot(a, a).sqrt().max(1e-6))
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// How something is turned. All angles are parts of a whole turn.
#[derive(Clone, Copy)]
pub struct Pose([Vec3; 3]);

impl Pose {
    pub const STILL: Pose = Pose([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);

    /// Then also turned around this axis: 0 to the right, 1 up, 2 to who looks.
    pub fn then(self, axis: usize, turn: f32) -> Pose {
        let (sin, cos) = (turn.fract() * TAU).sin_cos();
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        let mut rows = self.0;
        for column in 0..3 {
            let (x, y) = (self.0[a][column], self.0[b][column]);
            rows[a][column] = x * cos - y * sin;
            rows[b][column] = x * sin + y * cos;
        }
        Pose(rows)
    }

    pub fn of(&self, v: Vec3) -> Vec3 {
        self.0.map(|row| dot(row, v))
    }

    /// Undoes `of`.
    pub fn back(&self, v: Vec3) -> Vec3 {
        std::array::from_fn(|k| (0..3).map(|row| self.0[row][k] * v[row]).sum())
    }
}

/// A number from 0 to 1 that is always the same for this `n`.
pub fn chance(n: u32) -> f32 {
    let n = (n ^ 0x9E37).wrapping_mul(0x85EB_CA6B);
    let n = (n ^ n >> 13).wrapping_mul(0xC2B2_AE35);
    ((n ^ n >> 16) & 0xFFFF) as f32 / 65_535.0
}

/// Where in the picture things in space are.
#[derive(Clone, Copy)]
pub struct Space {
    pub middle: Pos2,
    /// What is 1 long in space.
    pub size: f32,
}

impl Space {
    /// The place on screen, and how much light comes from there.
    pub fn see(&self, v: Vec3) -> (Pos2, f32) {
        let near = 1.0 / (1.0 - 0.2 * v[2]);
        let at = pos2(self.middle.x + v[0] * near * self.size, self.middle.y - v[1] * near * self.size);
        (at, 0.66 + 0.4 * v[2].clamp(-1.0, 1.0))
    }

    /// A line of light through these points, so wide, each in its colour.
    pub fn line(&self, d: &mut Drawing, wide: f32, points: impl Iterator<Item = (Vec3, Color32)>) {
        let seen: Vec<(Pos2, Color32)> = points
            .map(|(v, color)| {
                let (at, light) = self.see(v);
                (at, shine(color, light))
            })
            .collect();
        // Light around a line: small it looks the same with hard edges, and needs fewer points.
        if wide > 0.1 && self.size > 80.0 {
            d.path_halo(&seen, 1.6 * wide * self.size);
        } else {
            d.path(&seen, wide * self.size);
        }
    }

    /// Part of a circle around the third axis of `pose`; `at`: its radius, and how far along that axis.
    pub fn arc(
        &self,
        d: &mut Drawing,
        pose: &Pose,
        (r, off): (f32, f32),
        (from, to): (f32, f32),
        wide: f32,
        color: impl Fn(f32) -> Color32,
    ) {
        let steps = ((to - from).abs() * 72.0).ceil().max(2.0) as usize;
        let points = (0..=steps).map(|n| {
            let part = n as f32 / steps as f32;
            (pose.of(round(r, from + (to - from) * part, off)), color(part))
        });
        self.line(d, wide, points);
    }
}

/// On a circle around the third axis.
pub fn round(r: f32, turn: f32, off: f32) -> Vec3 {
    let (sin, cos) = (turn.fract() * TAU).sin_cos();
    [r * sin, r * cos, off]
}

/// One plate of the shell: six corners, twelve of them only five.
pub struct Plate {
    pub n: u32,
    pub middle: Vec3,
    pub corners: Vec<Vec3>,
}

/// A sphere of plates, as a football has them, only more: 92.
pub fn shell() -> &'static [Plate] {
    static SHELL: OnceLock<Vec<Plate>> = OnceLock::new();
    SHELL.get_or_init(|| {
        const PARTS: usize = 3;
        let g = (1.0 + 5.0_f32.sqrt()) / 2.0;
        // Twelve points as far from each other as they can be, and the triangles between neighbours.
        let points: Vec<Vec3> = (0..3)
            .flat_map(|k| {
                [(1.0, g), (1.0, -g), (-1.0, g), (-1.0, -g)].map(|(a, b)| {
                    let mut v = [0.0; 3];
                    (v[(k + 1) % 3], v[(k + 2) % 3]) = (a, b);
                    v
                })
            })
            .collect();
        let near = |a: usize, b: usize| {
            let way = plus(points[a], times(points[b], -1.0));
            dot(way, way) < 4.1
        };
        let mut ids: HashMap<[i32; 3], usize> = HashMap::new();
        let mut middles: Vec<Vec3> = Vec::new();
        let mut corners: Vec<Vec<Vec3>> = Vec::new();
        for a in 0..12 {
            for b in a + 1..12 {
                for c in b + 1..12 {
                    if !(near(a, b) && near(b, c) && near(a, c)) {
                        continue;
                    }
                    // Each triangle in smaller ones. A plate is around each of their points.
                    let at = |i: usize, j: usize| {
                        let k = PARTS - i - j;
                        let sum = plus(times(points[a], i as f32), times(points[b], j as f32));
                        unit(plus(sum, times(points[c], k as f32)))
                    };
                    let mut small = |three: [Vec3; 3]| {
                        let corner = unit(plus(plus(three[0], three[1]), three[2]));
                        for p in three {
                            let id = *ids.entry(p.map(|n| (n * 1000.0).round() as i32)).or_insert_with(|| {
                                middles.push(p);
                                corners.push(Vec::new());
                                middles.len() - 1
                            });
                            corners[id].push(corner);
                        }
                    };
                    for i in 0..PARTS {
                        for j in 0..PARTS - i {
                            small([at(i, j), at(i + 1, j), at(i, j + 1)]);
                            if i + j + 1 < PARTS {
                                small([at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)]);
                            }
                        }
                    }
                }
            }
        }
        let plates = middles.into_iter().zip(corners).enumerate().map(|(n, (middle, mut corners))| {
            let right = unit(cross(if middle[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }, middle));
            let up = cross(middle, right);
            corners.sort_by(|a, b| {
                let angle = |v: &Vec3| dot(*v, up).atan2(dot(*v, right));
                angle(a).total_cmp(&angle(b))
            });
            Plate { n: n as u32, middle, corners }
        });
        plates.collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shell_is_a_closed_sphere() {
        let all = shell();
        assert_eq!((all.len(), all.iter().filter(|p| p.corners.len() == 5).count()), (92, 12));
        assert!(all.iter().all(|p| p.corners.len() == 5 || p.corners.len() == 6));
        // The corners go round, one after the other.
        for p in all {
            let ways: Vec<f32> = (0..p.corners.len())
                .map(|n| {
                    let way = plus(p.corners[n], times(p.corners[(n + 1) % p.corners.len()], -1.0));
                    dot(way, way).sqrt()
                })
                .collect();
            assert!(ways.iter().all(|w| (0.15..0.35).contains(w)), "{ways:?}");
        }
    }
}
