//! Pictures of the figures in motion, without a window: `cargo run --example preview -- clawd|jarvis|cyber|visors|cyberstart|changes <folder> [first] [last]`.
//! Each picture is one PNG, 30 in a second.

use claude_looks::{clawd, face, hologram, jarvis::Mood, netrunner, theme, vector::Drawing};
use egui::{Align2, Color32, Context, FontId, Mesh, Painter, Pos2, Rect, TextureId, Ui, epaint::Primitive, pos2, vec2};

/// What a screen does with a mesh.
struct Screen {
    size: [usize; 2],
    pixels: Vec<[f32; 4]>,
    font: ([usize; 2], Vec<Color32>),
}

impl Screen {
    fn texture(&mut self, delta: egui::epaint::ImageDelta) {
        let egui::ImageData::Color(image) = delta.image;
        let [wide, high] = image.resolution();
        let Some([x, y]) = delta.pos else {
            self.font = (image.resolution(), image.pixels().to_vec());
            return;
        };
        for row in 0..high {
            for column in 0..wide {
                self.font.1[(y + row) * self.font.0[0] + x + column] = image.pixels()[row * wide + column];
            }
        }
    }

    fn mesh(&mut self, mesh: &Mesh, clip: Rect, scale: f32) {
        let letters = mesh.texture_id == TextureId::default();
        for three in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = [0, 1, 2].map(|n| mesh.vertices[three[n] as usize]);
            let [pa, pb, pc] = [a, b, c].map(|v| v.pos * scale);
            let area = (pb - pa).x * (pc - pa).y - (pb - pa).y * (pc - pa).x;
            if area == 0.0 || [a, b, c].iter().all(|v| v.color == Color32::TRANSPARENT) {
                continue;
            }
            let bounds = Rect::from_points(&[pa, pb, pc]).intersect(clip * scale);
            let (from, to) = (bounds.min, bounds.max);
            for y in (from.y - 0.5).ceil().max(0.0) as usize..((to.y - 0.5).ceil().max(0.0) as usize).min(self.size[1])
            {
                for x in
                    (from.x - 0.5).ceil().max(0.0) as usize..((to.x - 0.5).ceil().max(0.0) as usize).min(self.size[0])
                {
                    let p = pos2(x as f32 + 0.5, y as f32 + 0.5);
                    let part = |u: Pos2, v: Pos2| ((v - u).x * (p - u).y - (v - u).y * (p - u).x) / area;
                    let (wa, wb, wc) = (part(pb, pc), part(pc, pa), part(pa, pb));
                    // A point on the edge of two triangles belongs to one of them.
                    let own = |w: f32, u: Pos2, v: Pos2| {
                        let way = (v - u) * area.signum();
                        w > 0.0 || (w == 0.0 && (way.y < 0.0 || (way.y == 0.0 && way.x > 0.0)))
                    };
                    if !(own(wa, pb, pc) && own(wb, pc, pa) && own(wc, pa, pb)) {
                        continue;
                    }
                    let mix = |f: fn(&egui::epaint::Vertex) -> [f32; 4]| -> [f32; 4] {
                        let (a, b, c) = (f(&a), f(&b), f(&c));
                        std::array::from_fn(|k| a[k] * wa + b[k] * wb + c[k] * wc)
                    };
                    let mut color = mix(|v| v.color.to_array().map(f32::from));
                    if letters {
                        let [u, v, ..] = mix(|v| [v.uv.x, v.uv.y, 0.0, 0.0]);
                        let [w, h] = self.font.0;
                        let (u, v) = ((u * w as f32) as usize, (v * h as f32) as usize);
                        let ink = self.font.1[v.min(h - 1) * w + u.min(w - 1)].to_array();
                        color = std::array::from_fn(|k| color[k] * f32::from(ink[k]) / 255.0);
                    }
                    let under = &mut self.pixels[y * self.size[0] + x];
                    *under = std::array::from_fn(|k| (color[k] + under[k] * (1.0 - color[3] / 255.0)).min(255.0));
                }
            }
        }
    }
}

/// One picture of what `paint` draws.
fn shoot(
    ctx: &Context,
    screen: &mut Screen,
    scale: f32,
    t: f32,
    file: Option<&std::path::Path>,
    paint: &dyn Fn(&mut Ui),
) {
    let size = vec2(screen.size[0] as f32, screen.size[1] as f32) / scale;
    let mut input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        time: Some(t.into()),
        ..Default::default()
    };
    input.viewports.entry(input.viewport_id).or_default().native_pixels_per_point = Some(scale);
    let mut out = ctx.run_ui(input, |ui| paint(ui));
    for delta in std::mem::take(&mut out.textures_delta.set).into_values().flatten() {
        screen.texture(delta);
    }
    let Some(file) = file else { return };
    screen.pixels.fill(theme::deep().to_array().map(f32::from));
    for p in ctx.tessellate(out.shapes, out.pixels_per_point) {
        if let Primitive::Mesh(mesh) = p.primitive {
            screen.mesh(&mesh, p.clip_rect, scale);
        }
    }
    let mut e = png::Encoder::new(
        std::io::BufWriter::new(std::fs::File::create(file).unwrap()),
        screen.size[0] as u32,
        screen.size[1] as u32,
    );
    e.set_color(png::ColorType::Rgb);
    e.set_compression(png::Compression::Fast);
    let bytes: Vec<u8> = screen.pixels.iter().flat_map(|p| [p[0] as u8, p[1] as u8, p[2] as u8]).collect();
    e.write_header().unwrap().write_image_data(&bytes).unwrap();
}

/// Clawd in all states, each flat as it is now and beside it in 3D.
fn states(paint: &Painter, t: f32, pixels: f32) {
    // As often as in the app.
    let t = (t * 15.0).floor() / 15.0;
    let games = [(0, "Plays: wool"), (1, "Plays: runs"), (2, "Plays: jumps"), (3, "Plays: nap")];
    let moods = Mood::ALL.map(|m| (Some(m), 0, m.name()));
    let all = moods.into_iter().chain(games.map(|(n, name)| (None, n, name)));
    for (n, (mood, game, name)) in all.enumerate() {
        let corner = pos2(8.0 + 236.0 * (n % 5) as f32, 8.0 + 144.0 * (n / 5) as f32);
        paint.rect_filled(Rect::from_min_size(corner, vec2(230.0, 138.0)), 4.0, theme::strip());
        paint.text(corner + vec2(115.0, 128.0), Align2::CENTER_CENTER, name, FontId::proportional(11.0), theme::dim());
        // A stretch of time in which it plays this game.
        let at = match mood {
            Some(Mood::Idle) => 0.5 + t % 5.0,
            Some(_) => t,
            None => {
                let begins =
                    (0..).map(|n| n as f32 * 16.0 + 6.01).find(|t| clawd::game(*t).is_some_and(|g| g.0 == game));
                begins.unwrap() + t % 5.9
            }
        };
        for (x, flat) in [(0.0, true), (116.0, false)] {
            theme::set_flat_clawd(flat);
            let place = Rect::from_min_size(corner + vec2(x, 4.0), vec2(114.0, 114.0));
            let (mesh, signs) = clawd::picture(mood.unwrap_or(Mood::Idle), at, place, pixels);
            paint.add(mesh);
            for (at, text, color) in signs {
                paint.text(at, Align2::CENTER_CENTER, text, FontId::monospace(17.0), color);
            }
        }
    }
}

/// The start, the way to the place in the side panel, and some time there. As `intro.rs` shows it.
fn start_of_clawd(ui: &mut Ui, t: f32, place: Rect) {
    let (begin, land) = (2.125, 0.9);
    if t < begin {
        clawd::start(ui, t / begin, true);
    } else if t < begin + land {
        clawd::land(ui, ui.painter(), ui.max_rect(), (t - begin) / land, Some(place));
    } else {
        let mood = [Mood::Idle, Mood::Thinking, Mood::Asking][(((t - begin - land) / 1.5) as usize).min(2)];
        let (mesh, signs) = clawd::picture(mood, t, place, ui.ctx().pixels_per_point());
        ui.painter().add(mesh);
        for (at, text, color) in signs {
            ui.painter().text(at, Align2::CENTER_CENTER, text, FontId::monospace(17.0), color);
        }
    }
}

/// Her start, her way to the side panel, and three states there at the size they have in the app.
fn start_of_cyber(ui: &mut Ui, t: f32, place: Rect) {
    let (begin, land) = (2.125, 0.9);
    let (room, pixels) = (ui.max_rect(), ui.ctx().pixels_per_point());
    let size = (room.height() * 0.36).min(room.width() * 0.42).clamp(40.0, 290.0);
    let middle = room.center() - vec2(0.0, size * 0.1);
    if t < begin + land {
        let mut mesh = face::start((t / begin).min(1.0), middle, size, pixels).mesh;
        if t >= begin {
            face::on_the_way(&mut mesh, (middle, size), place, (t - begin) / land);
        }
        ui.painter().add(mesh);
    }
    if t >= begin + 0.65 * land {
        let mood = [Mood::Idle, Mood::Thinking, Mood::Asking][(((t - begin - land).max(0.0) / 1.5) as usize).min(2)];
        ui.painter().add(face::draw(mood, t, place, pixels).mesh);
    }
}

/// CYBER and Clawd as Claude does one thing after another, as large as the window allows.
fn changes(ui: &mut Ui, t: f32, her: &mut face::Life, it: &mut clawd::Life) {
    const ALL: [Mood; 8] = [
        Mood::Idle,
        Mood::Thinking,
        Mood::Writing,
        Mood::Agents,
        Mood::Asking,
        Mood::Working,
        Mood::Limit,
        Mood::Reading,
    ];
    let mood = ALL[(t / 1.5) as usize % ALL.len()];
    let pixels = ui.ctx().pixels_per_point();
    theme::set(theme::Look::Night);
    let left = Rect::from_min_size(pos2(20.0, 20.0), vec2(460.0, 460.0));
    ui.painter().add(her.draw(mood, t, left, pixels).mesh);
    theme::set(theme::Look::Terminal);
    let right = Rect::from_min_size(pos2(520.0, 20.0), vec2(460.0, 470.0));
    let (mesh, signs) = it.picture(mood, t, right, pixels);
    ui.painter().add(mesh);
    for (at, text, color) in signs {
        ui.painter().text(at, Align2::CENTER_CENTER, text, FontId::monospace(40.0), color);
    }
    let name = FontId::proportional(18.0);
    ui.painter().text(pos2(500.0, 505.0), Align2::CENTER_CENTER, mood.name(), name, theme::text());
}

fn start_of_jarvis(ui: &mut Ui, t: f32, place: Rect, life: &std::cell::RefCell<hologram::Life>) {
    let (begin, land) = (2.125, 0.9);
    let (room, pixels) = (ui.max_rect(), ui.ctx().pixels_per_point());
    let size = (room.height() * 0.36).min(room.width() * 0.42).clamp(40.0, 290.0);
    let middle = room.center() - vec2(0.0, size * 0.1);
    // He lights up in his place while the last of the big one gets there.
    let home = begin + 0.65 * land - t;
    let way = ((t - begin) / land).clamp(0.0, 1.0);
    let mut mesh = hologram::start((t / begin / 0.88).min(1.3), home, (middle, size), pixels).mesh;
    if t < begin {
        let (now, fade) = (t / begin / 0.88, ((1.0 - t / begin) / 0.12).min(1.0));
        let font = FontId::proportional((size * 0.1).clamp(12.0, 28.0));
        let wide = font.size * 1.15;
        for (n, c) in "CLAUDE HUD".chars().enumerate() {
            let since = now - 0.6 - n as f32 * 0.02;
            if since >= 0.0 {
                let color = Color32::WHITE.lerp_to_gamma(theme::accent(), ((since - 0.02) / 0.06).clamp(0.0, 1.0));
                let at = middle + vec2(wide * (n as f32 - 4.5), size * 1.22);
                ui.painter().text(
                    at,
                    Align2::CENTER_CENTER,
                    c,
                    font.clone(),
                    color.gamma_multiply(fade * (since / 0.03).min(1.0)),
                );
            }
        }
    } else {
        let hole = place.center();
        let all = mesh.vertices.iter().map(|v| hole.distance(v.pos));
        let (near, far) = all.fold((f32::MAX, 1.0_f32), |(a, b), d| (a.min(d), b.max(d)));
        for v in &mut mesh.vertices {
            let to = (v.pos - middle) / size * place.width() / 2.0;
            let s = ((way - (hole.distance(v.pos) - near) / (far - near) * 0.45) / 0.55).clamp(0.0, 1.0).powi(3);
            let to = hole + egui::emath::Rot2::from_angle((1.0 - s) * 2.5) * to;
            v.pos += (to - v.pos) * s;
            v.color = v.color.gamma_multiply(((1.0 - s) / 0.2).min(1.0));
        }
    }
    if way < 1.0 {
        ui.painter().add(mesh);
    }
    let light = ((way - 0.65) / 0.35).clamp(0.0, 1.0);
    if light > 0.0 {
        let mood = if t < 4.6 { Mood::Idle } else { Mood::Thinking };
        let mut mesh = life.borrow_mut().draw(mood, t, place, pixels).mesh;
        mesh.vertices.iter_mut().for_each(|v| v.color = v.color.gamma_multiply(light));
        ui.painter().add(mesh);
    }
}

/// Her visor in every state.
fn visors(painter: &Painter, t: f32, pixels: f32) {
    for (n, mood) in Mood::ALL.into_iter().enumerate() {
        let corner = pos2(8.0 + 236.0 * (n % 5) as f32, 8.0 + 262.0 * (n / 5) as f32);
        painter.rect_filled(Rect::from_min_size(corner, vec2(230.0, 256.0)), 4.0, theme::deep());
        painter.text(
            corner + vec2(115.0, 244.0),
            Align2::CENTER_CENTER,
            mood.name(),
            FontId::proportional(13.0),
            theme::dim(),
        );
        let turn = vec2((t * 0.9 + n as f32).sin() * 0.45, if mood == Mood::Thinking { -0.6 } else { 0.1 });
        let open = if mood == Mood::Offline { 0.0 } else { 1.0 };
        let mouth = if mood == Mood::Writing { ((t * 11.0).sin() * (t * 4.3).sin()).abs() } else { 0.0 };
        let view = netrunner::View {
            middle: corner + vec2(115.0, 114.0),
            size: 112.0,
            turn,
            gaze: turn,
            open,
            mouth,
            flat: false,
            t,
        };
        let mut d = Drawing::new(pixels);
        let screen = netrunner::Screen { mood, color: face::visor_color(mood), t, strength: 1.0 };
        netrunner::draw(&mut d, view, Color32::from_rgb(255, 204, 20), &[screen]);
        painter.add(d.mesh);
    }
}

/// The netrunner: large in 3D and flat, and as small as in the side panel.
fn portraits(painter: &Painter, t: f32, pixels: f32) {
    let iris = Color32::from_rgb(255, 204, 20);
    let one = |middle: Pos2, size: f32, flat: bool| {
        let turn = vec2((t * 0.9).sin() * 0.8, (t * 0.6).sin() * 0.35);
        let blink = (1.0 - ((t % 3.0) - 2.6).abs() / 0.12).max(0.0);
        let mouth = if (4.0..5.5).contains(&t) { ((t * 11.0).sin() * (t * 4.3).sin()).abs() } else { 0.0 };
        let view = netrunner::View { middle, size, turn, gaze: turn, open: 1.0 - blink, mouth, flat, t };
        let mut d = Drawing::new(pixels);
        let shows = [Mood::Idle, Mood::Reading, Mood::Writing, Mood::Running, Mood::Asking][((t / 1.2) as usize) % 5];
        let screen = netrunner::Screen { mood: shows, color: face::visor_color(shows), t, strength: 1.0 };
        netrunner::draw(&mut d, view, iris, &[screen]);
        painter.add(d.mesh);
    };
    for (n, flat) in [(0, false), (1, true)] {
        let x = 240.0 + 470.0 * n as f32;
        one(pos2(x, 250.0), 230.0, flat);
        one(pos2(x, 560.0), 57.0, flat);
        painter.text(
            pos2(x, 640.0),
            Align2::CENTER_CENTER,
            if flat { "2D" } else { "3D" },
            FontId::proportional(18.0),
            theme::dim(),
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |n: usize| args.get(n).and_then(|a| a.parse::<usize>().ok());
    let folder = std::path::PathBuf::from(&args[1]);
    let what = args[0].as_str();
    let (size, scale, look, last) = match what {
        "states" => ([1784, 888], 1.5, theme::Look::Terminal, 239),
        "cyber" => ([1400, 990], 1.5, theme::Look::Night, 179),
        "visors" => ([1784, 1192], 1.5, theme::Look::Night, 179),
        "cyberstart" => ([1280, 800], 1.25, theme::Look::Night, 209),
        "changes" => ([1250, 660], 1.25, theme::Look::Night, 359),
        "clawd" => ([1280, 800], 1.25, theme::Look::Terminal, 224),
        _ => ([1280, 800], 1.25, theme::Look::Jarvis, 209),
    };
    let ctx = Context::default();
    // The stars of Clawd, as the app finds them.
    let mut fonts = egui::FontDefinitions::default();
    let symbols = std::fs::read("C:/Windows/Fonts/seguisym.ttf").expect("the symbols of Windows");
    fonts.font_data.insert("symbols".into(), std::sync::Arc::new(egui::FontData::from_owned(symbols)));
    fonts.families.values_mut().for_each(|all| all.push("symbols".into()));
    ctx.set_fonts(fonts);
    theme::set(look);
    let mut screen = Screen { size, pixels: vec![[0.0; 4]; size[0] * size[1]], font: ([0; 2], Vec::new()) };
    let life = std::cell::RefCell::default();
    let kept = std::cell::RefCell::new((face::Life::default(), clawd::Life::default()));
    for n in 0..=number(3).unwrap_or(last) {
        let t = n as f32 / 30.0;
        let wanted = n >= number(2).unwrap_or(0);
        let place = Rect::from_min_size(pos2(12.0, size[1] as f32 / scale - 130.0), egui::Vec2::splat(116.0));
        // Also those before the first one, as he goes on from picture to picture.
        let file = folder.join(format!("{n:04}.png"));
        shoot(&ctx, &mut screen, scale, t, wanted.then_some(file.as_path()), &|ui| match what {
            "states" => states(ui.painter(), t, scale),
            "cyber" => portraits(ui.painter(), t, scale),
            "visors" => visors(ui.painter(), t, scale),
            "clawd" => start_of_clawd(ui, t, place),
            "cyberstart" => start_of_cyber(ui, t, place),
            "changes" => {
                let (her, it) = &mut *kept.borrow_mut();
                changes(ui, t, her, it);
            }
            _ => start_of_jarvis(ui, t, place, &life),
        });
    }
}
