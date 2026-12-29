//! What falls over the start of Claude Code for some days, like the snow at the end of the year. Anthropic sends it to each
//! Claude with its dates, colours and speed, and Claude keeps it in `.claude.json`. We only read it there, so it comes and
//! goes here as it does in the terminal.

use egui::{self, Color32, FontId, Painter, Rect, Vec2};
use serde_json::Value;
use std::{
    path::PathBuf,
    sync::Mutex,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    /// How many there are on 1000 characters of the screen.
    density: f32,
    /// Lines in a second.
    speed: f32,
    /// Columns to each side.
    sway: f32,
    color: Color32,
    /// Without one it is a small dot.
    glyph: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Season {
    /// Seconds since 1970.
    from: u64,
    to: u64,
    /// Seconds from one picture to the next.
    pub step: f32,
    layers: Vec<Layer>,
}

static NOW: Mutex<Option<Season>> = Mutex::new(None);

/// What falls today, if anything.
pub fn now() -> Option<Season> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    NOW.lock().ok()?.clone().filter(|s| s.is_on(now))
}

/// Reads it now, and again whenever Claude has written the file. Claude gets news from Anthropic by itself.
pub fn watch() {
    thread::spawn(|| {
        let mut read = None;
        loop {
            let changed = file().and_then(|f| f.metadata().ok()?.modified().ok());
            if changed.is_some() && changed != read {
                // While Claude writes it, it may be cut off: then the next time.
                let all = file().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok());
                if let (Some(all), Ok(mut now)) = (all, NOW.lock()) {
                    *now = Season::find(&all);
                    read = changed;
                }
            }
            thread::sleep(Duration::from_secs(600));
        }
    });
}

fn file() -> Option<PathBuf> {
    let own = std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from);
    Some(own.or_else(std::env::home_dir)?.join(".claude.json"))
}

impl Season {
    /// By its form: its name says nothing and may be another one next time.
    pub fn find(all: &Value) -> Option<Season> {
        let kept = ["cachedGrowthBookFeatures", "cachedFeatureFlags"].map(|k| all[k].as_object());
        let mut found: Vec<Season> =
            kept.into_iter().flatten().flat_map(|o| o.values()).filter_map(Season::read).collect();
        // Of more than one the last.
        found.sort_by_key(|s| s.from);
        found.pop()
    }

    fn read(v: &Value) -> Option<Season> {
        let number = |v: &Value| v.as_f64().map(|n| n as f32).filter(|n| (0.0..=100.0).contains(n));
        let layer = |v: &Value| {
            Some(Layer {
                density: number(&v["density"])?,
                speed: number(&v["speed"])?,
                sway: number(&v["sway"]).unwrap_or_default(),
                color: Color32::from_hex(v["dark"].as_str()?).ok()?,
                glyph: v["glyph"].as_str().map(|g| g.chars().take(2).collect()),
            })
        };
        let layers: Vec<_> = v["layers"].as_array()?.iter().take(8).filter_map(layer).collect();
        let step = v["frameMs"].as_f64().unwrap_or(160.0).clamp(33.0, 2000.0) as f32 / 1000.0;
        let season = Season { from: seconds(v["from"].as_str()?)?, to: seconds(v["to"].as_str()?)?, step, layers };
        (!season.layers.is_empty()).then_some(season)
    }

    fn is_on(&self, now: u64) -> bool {
        (self.from..self.to).contains(&now)
    }

    /// The column, the line and the layer of each at `t` seconds.
    fn flakes(&self, columns: f32, rows: f32, t: f32) -> Vec<(f32, f32, &Layer)> {
        // It moves in steps, as in the terminal.
        let t = (t / self.step).floor() * self.step;
        let mut all = Vec::new();
        for (n, layer) in self.layers.iter().enumerate() {
            // In a small place at least one of each.
            let many = (layer.density * columns * rows / 1000.0).round().clamp(1.0, 400.0) as u32;
            for i in 0..many {
                let own = |what| noise(i * 8 + n as u32, what);
                let y = (own(0) * rows + t * layer.speed).rem_euclid(rows);
                let x = own(1) * columns + layer.sway * (t * 0.7 + own(2) * 6.3).sin();
                all.push((x.rem_euclid(columns), y, layer));
            }
        }
        all
    }

    /// In `room`, with characters of the size `font`.
    pub fn draw(&self, paint: &Painter, room: Rect, font: f32, t: f32, light: f32) {
        let font = FontId::monospace(font);
        let cell = paint.layout_no_wrap("*".into(), font.clone(), Color32::WHITE).size();
        if light <= 0.0 || room.width() < cell.x || room.height() < cell.y {
            return;
        }
        let paint = paint.with_clip_rect(room.intersect(paint.clip_rect()));
        for (x, y, layer) in self.flakes(room.width() / cell.x, room.height() / cell.y, t) {
            let at = room.min + Vec2::new(x, y) * cell;
            let color = layer.color.gamma_multiply(light);
            match &layer.glyph {
                Some(glyph) => {
                    paint.text(at, egui::Align2::CENTER_CENTER, glyph, font.clone(), color);
                }
                None => {
                    // A dot of a braille character: two across and four down in each cell.
                    let grid = cell / Vec2::new(2.0, 4.0);
                    let dot = Vec2::new((x * 2.0).floor(), (y * 4.0).floor()) * grid;
                    paint.circle_filled(room.min + dot, cell.x * 0.13, color);
                }
            }
        }
    }
}

/// 0 to 1, always the same for the same numbers.
pub fn noise(a: u32, b: u32) -> f32 {
    let mut n = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13);
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    ((n ^ (n >> 15)) >> 8) as f32 / (1 << 24) as f32
}

/// `2026-12-22T18:00:00Z` as seconds since 1970.
fn seconds(text: &str) -> Option<u64> {
    let part = |from: usize, to: usize| text.get(from..to)?.parse::<u64>().ok();
    let (year, month, day) = (part(0, 4)?, part(5, 7)?, part(8, 10)?);
    if year < 1970 || !(1..=12).contains(&month) || !(1..=31).contains(&day) || !text.ends_with('Z') {
        return None;
    }
    // Years begin in March here, so that a leap day is the last one.
    let (y, m) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    let days = 365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + day - 1 - 719_468;
    Some(days * 86_400 + part(11, 13)? * 3600 + part(14, 16)? * 60 + part(17, 19)?)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use serde_json::json;

    /// As Claude 2.1.357 had it in December 2026.
    pub fn snow() -> Value {
        json!({"from": "2026-12-22T18:00:00Z", "to": "2026-12-30T17:00:00Z", "seconds": 60, "frameMs": 160, "layers": [
            {"density": 12, "speed": 0.85, "sway": 0.8, "light": "#b9c4d2", "dark": "#5c6068"},
            {"density": 2, "speed": 2, "sway": 2, "light": "#7d94b3", "dark": "#f2f5fa", "glyph": "✻"}]})
    }

    #[test]
    fn it_is_found_by_its_form_and_ends_with_its_date() {
        let of =
            |v: Value| Season::find(&json!({"cachedGrowthBookFeatures": {"a": true, "b": {"layers": 3}, "any": v}}));
        let season = of(snow()).unwrap();
        assert_eq!((season.layers.len(), season.step), (2, 0.16));
        assert_eq!(season.layers[1].glyph.as_deref(), Some("✻"));
        assert_eq!((season.from, season.to), (1_797_962_400, 1_798_650_000));
        assert!(!season.is_on(season.from - 1) && season.is_on(season.from) && !season.is_on(season.to));
        // Whatever else may come is no reason to fall over.
        for (key, odd) in
            [("layers", json!([])), ("layers", json!([{"density": 1e9}])), ("to", json!("soon")), ("from", json!(5))]
        {
            let mut v = snow();
            v[key] = odd;
            assert_eq!(of(v), None, "{key}");
        }
        assert!(Season::find(&json!({})).is_none() && Season::find(&json!([1])).is_none());
    }

    #[test]
    fn it_falls_and_stays_in_its_place() {
        let season = Season::read(&snow()).unwrap();
        let at = |t| season.flakes(100.0, 40.0, t).iter().map(|f| (f.0, f.1)).collect::<Vec<_>>();
        assert_eq!(at(1.0).len(), 48 + 8);
        for t in [0.0, 1.0, 7000.0] {
            assert!(at(t).iter().all(|f| (0.0..=100.0).contains(&f.0) && (0.0..=40.0).contains(&f.1)));
        }
        let down = at(1.0).iter().zip(at(1.5)).filter(|(a, b)| b.1 > a.1).count();
        assert!(down > 45, "{down} of 56 went down");
        assert_eq!(season.flakes(10.0, 5.0, 0.0).len(), 2, "a small place has one of each");
    }
}
