//! Who shows what Claude does, and the colours, for `android/lib/look.dart`.

use claude_looks::{Lives as Life, Sign, figure, jarvis::Mood, theme};
use egui::Mesh;
use serde_json::{Map, Value};
use std::ffi::{CStr, CString, c_char};

/// As Dart takes a colour.
fn argb(c: egui::Color32) -> u32 {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    u32::from_be_bytes([a, r, g, b])
}

/// First how many numbers there are in all. Then twice, for what covers and for what only adds light: how many points and
/// corners, x and y of the points, their colours, and the corners of the triangles, two in one number. Then how many signs,
/// each with x, y, colour, how many letters, and those.
fn written(mesh: &Mesh, signs: &[Sign]) -> Vec<u32> {
    let mut all = vec![0];
    for light in [false, true] {
        let mut place = vec![u32::MAX; mesh.vertices.len()];
        let (mut points, mut colors, mut corners) = (Vec::new(), Vec::new(), Vec::new());
        for three in mesh.indices.as_chunks::<3>().0 {
            let of = |i: &u32| &mesh.vertices[*i as usize];
            let adds = three.iter().all(|i| of(i).color.a() == 0);
            let seen = three.iter().any(|i| of(i).color != egui::Color32::TRANSPARENT);
            if adds != light || !seen {
                continue;
            }
            for i in three {
                let place = &mut place[*i as usize];
                if *place == u32::MAX {
                    *place = colors.len() as u32;
                    let v = of(i);
                    points.extend([v.pos.x.to_bits(), v.pos.y.to_bits()]);
                    // Light has no strength of its own, only its colour.
                    colors.push(argb(v.color) | if light { 0xFF00_0000 } else { 0 });
                }
                corners.push(*place);
            }
        }
        // Corners are 16 bits in Dart. More never happens (`claude-looks`, tests).
        if colors.len() > 65_535 {
            (points, colors, corners) = Default::default();
        }
        all.extend([colors.len() as u32, corners.len() as u32]);
        all.extend(points);
        all.extend(colors);
        all.extend(corners.chunks(2).map(|two| two[0] | two.get(1).unwrap_or(&0) << 16));
    }
    all.push(signs.len() as u32);
    for (at, text, color) in signs {
        all.extend([at.x.to_bits(), at.y.to_bits(), argb(*color), text.chars().count() as u32]);
        all.extend(text.chars().map(u32::from));
    }
    all[0] = all.len() as u32;
    all
}

unsafe fn text<'a>(text: *const c_char) -> &'a str {
    if text.is_null() { "" } else { unsafe { CStr::from_ptr(text) }.to_str().unwrap_or_default() }
}

/// The colours of a look, as JSON. To be given back to `phone_free`.
///
/// # Safety
/// `look` ends with a zero.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phone_colors(look: *const c_char) -> *mut c_char {
    theme::set(theme::Look::read(unsafe { text(look) }));
    let all: Map<String, Value> = theme::palette().into_iter().map(|(name, c)| (name.into(), argb(c).into())).collect();
    CString::new(Value::Object(all).to_string()).unwrap_or_default().into_raw()
}

/// What the figures keep from picture to picture. To be given back to `phone_life_end`.
#[unsafe(no_mangle)]
pub extern "C" fn phone_life() -> *mut Life {
    Box::into_raw(Box::default())
}

/// # Safety
/// `life` is from `phone_life`, once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phone_life_end(life: *mut Life) {
    if !life.is_null() {
        drop(unsafe { Box::from_raw(life) });
    }
}

/// The picture at `t` seconds, as `written` tells. To be given back to `phone_drop`.
///
/// # Safety
/// `life` is from `phone_life` or null, and only this thread uses it. `look` and `mood` end with a zero.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phone_figure(
    life: *mut Life,
    look: *const c_char,
    mood: *const c_char,
    t: f32,
    size: f32,
    pixels: f32,
) -> *mut u32 {
    let name = unsafe { text(mood) };
    let mood = Mood::ALL.into_iter().find(|m| format!("{m:?}") == name).unwrap_or(Mood::Offline);
    // "flat" is Jarvis as he was before he was made of light in space.
    let look = unsafe { text(look) };
    theme::set_flat(look == "flat");
    // And "blocks" is Clawd as in the terminal.
    theme::set_flat_clawd(look == "blocks");
    // And "night-flat" is the woman of "Night City" as an illustration.
    theme::set_flat_cyber(look == "night-flat");
    let look = match look {
        "blocks" => theme::Look::Terminal,
        "night-flat" => theme::Look::Night,
        look => theme::Look::read(look),
    };
    let (mesh, signs) = figure(unsafe { life.as_mut() }, look, mood, t, size, pixels.max(0.5));
    Box::into_raw(written(&mesh, &signs).into_boxed_slice()).cast()
}

/// # Safety
/// `picture` is from `phone_figure`, once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phone_drop(picture: *mut u32) {
    if !picture.is_null() {
        let long = unsafe { *picture } as usize;
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(picture, long)) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_can_be_read_again() {
        let life = phone_life();
        for look in [c"jarvis", c"flat", c"terminal", c"blocks", c"night", c"night-flat"] {
            let raw = unsafe { phone_figure(life, look.as_ptr(), c"Asking".as_ptr(), 1.0, 116.0, 3.0) };
            let all = unsafe { std::slice::from_raw_parts(raw, *raw as usize) };
            let mut at = 1;
            for _ in 0..2 {
                let (points, corners) = (all[at] as usize, all[at + 1] as usize);
                let from = at + 2 + 3 * points;
                assert_eq!(corners % 3, 0);
                for i in 0..corners {
                    assert!(((all[from + i / 2] >> (16 * (i % 2))) & 0xFFFF) < points as u32);
                }
                at = from + corners.div_ceil(2);
            }
            let signs = all[at];
            at += 1;
            for _ in 0..signs {
                at += 4 + all[at + 3] as usize;
            }
            assert_eq!(at, all.len());
            unsafe { phone_drop(raw) };
            let colors = unsafe { phone_colors(look.as_ptr()) };
            let read: Value = serde_json::from_str(unsafe { CStr::from_ptr(colors) }.to_str().unwrap()).unwrap();
            assert!(read["accent"].as_u64().unwrap() >= 0xFF00_0000);
            unsafe { crate::phone_free(colors) };
        }
        unsafe { phone_life_end(life) };
    }
}
