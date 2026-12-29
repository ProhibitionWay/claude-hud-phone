//! Draws the icon of the phone app: `cargo run -p claude-looks --example android_icon`.

use claude_looks::icon::drawn;
use std::{fs::File, path::Path};

fn save(file: &Path, side: u32, rgba: &[u8]) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let mut e = png::Encoder::new(File::create(file).unwrap(), side, side);
    e.set_color(png::ColorType::Rgba);
    e.write_header().unwrap().write_image_data(rgba).unwrap();
}

fn main() {
    let res = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../android/android/app/src/main/res");
    for (name, side) in [("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)] {
        save(&res.join(format!("mipmap-{name}/ic_launcher.png")), side, &drawn(side, true, ""));
    }
    // Android cuts its own shape out of 108 parts, and only the 66 in the middle are always seen.
    let (side, inner) = (432, 264);
    let (small, from) = (drawn(inner, true, ""), (side - inner) / 2);
    let mut all = vec![0; (side * side * 4) as usize];
    for y in 0..inner {
        let (to, of) = ((((y + from) * side + from) * 4) as usize, (y * inner * 4) as usize);
        let wide = (inner * 4) as usize;
        all[to..to + wide].copy_from_slice(&small[of..of + wide]);
    }
    save(&res.join("drawable-nodpi/icon.png"), side, &all);
}
