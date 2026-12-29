//! The app's picture, one for each look: a ring that powers a core, Clawd, or a plate with a cut corner. Drawn by code;
//! `build.rs` uses this file too, for the exe.

/// The core.
pub const EYE: [u8; 3] = [255, 130, 35];
/// Clawd, as in `theme.rs`.
const CLAWD: [f32; 3] = [215.0, 119.0, 87.0];

/// `size` x `size` pixels, RGBA. `look` as the settings write it; any other is the ring.
/// `open`: false is for the icon by the clock while the app is closed; then only the eye is lit.
pub fn drawn(size: u32, open: bool, look: &str) -> Vec<u8> {
    let paint = match look {
        "terminal" => clawd,
        "night" => plate,
        _ => ring,
    };
    (0..size * size).flat_map(|i| paint(size, i % size, i / size, open)).collect()
}

/// From the middle, 1 at the edge.
fn from_middle(size: u32, x: u32, y: u32) -> (f32, f32) {
    let half = size as f32 / 2.0;
    ((x as f32 + 0.5 - half) / half, (y as f32 + 0.5 - half) / half)
}

/// 1 for a distance inside, 0 outside, soft over one pixel.
fn side(size: u32, d: f32) -> f32 {
    (d * size as f32 / 2.0 + 0.5).clamp(0.0, 1.0)
}

/// Each color over the ones before it, that much of it. The first gives the shape.
fn mixed(light: &[(f32, [f32; 3])]) -> [u8; 4] {
    let mut color = [0.0; 3];
    for (much, c) in light {
        for (old, new) in color.iter_mut().zip(c) {
            *old += (new - *old) * much;
        }
    }
    let [r, g, b] = color.map(|c| c as u8);
    [r, g, b, (light[0].0 * 255.0) as u8]
}

fn ring(size: u32, x: u32, y: u32, open: bool) -> [u8; 4] {
    let (ring, part) =
        if open { ([80.0, 215.0, 255.0], [40.0, 150.0, 195.0]) } else { ([120.0; 3], [70.0, 75.0, 80.0]) };
    // Small icons need thicker lines and fewer parts to stay readable.
    let parts = if size < 32 { 6.0 } else { 10.0 };
    let (dx, dy) = from_middle(size, x, y);
    let r = dx.hypot(dy);
    let band = |from: f32, to: f32| side(size, r - from) * side(size, to - r);
    let turn = dy.atan2(dx) / std::f32::consts::TAU + 0.5;
    let place = (turn * parts).fract();
    let gap = side(size, (0.5 - (place - 0.5).abs() - 0.09) * r * 6.0 / parts);
    mixed(&[
        (band(-1.0, 0.98), [8.0, 20.0, 30.0]),
        (band(0.84, 0.95), ring),
        (band(0.50, 0.74) * gap, part),
        (band(-1.0, 0.36), EYE.map(f32::from)),
        (band(-1.0, 0.15), [255.0, 205.0, 140.0]),
    ])
}

/// Clawd of `clawd.rs` on 16 x 16 fields. Their edges lie between pixels, so that it is sharp in every size.
fn clawd(size: u32, x: u32, y: u32, open: bool) -> [u8; 4] {
    let down = |field: u32| (field * size + 8) / 16;
    // The right half as the left one: rounding would make it differ.
    let across = |field: u32| if field > 8 { size - down(16 - field) } else { down(field) };
    let within =
        |left, top, right, bottom| (across(left)..across(right)).contains(&x) && (down(top)..down(bottom)).contains(&y);
    let (skin, eyes) = if open { (CLAWD, [20.0; 3]) } else { ([120.0; 3], EYE.map(f32::from)) };
    let legs = [2, 4, 11, 13].into_iter().any(|left| within(left, 11, left + 1, 13));
    let body = within(2, 3, 14, 11) || within(0, 7, 16, 9) || legs;
    let eye = within(4, 5, 5, 7) || within(11, 5, 12, 7);
    mixed(&[(f32::from(u8::from(body)), skin), (f32::from(u8::from(eye)), eyes)])
}

/// Night City: red lines and a yellow core, both with the lower right corner cut off.
fn plate(size: u32, x: u32, y: u32, open: bool) -> [u8; 4] {
    let (dx, dy) = from_middle(size, x, y);
    // How far inside the edge.
    let deep = (1.0 - dx.abs()).min(1.0 - dy.abs()).min((1.4 - dx - dy) / std::f32::consts::SQRT_2);
    let from = |d: f32| side(size, deep - d);
    let line = if open { [255.0, 50.0, 75.0] } else { [120.0; 3] };
    mixed(&[
        (from(0.0), [14.0, 7.0, 16.0]),
        (from(0.07) * (1.0 - from(0.22)), line),
        (from(0.42), [248.0, 230.0, 50.0]),
    ])
}
