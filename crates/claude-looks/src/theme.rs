//! Colours and fonts of the HUD look.

use egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};
use std::{cell::Cell, sync::Arc};

/// How the whole app looks. The owner picks it in the settings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Look {
    #[default]
    Jarvis,
    /// As Claude Code in a new Windows Terminal: its dark theme, their colours and font.
    Terminal,
    /// After the game Cyberpunk 2077: nearly black, red lines, yellow, also for what is chosen, and cut corners.
    Night,
}

impl Look {
    pub const ALL: [(Look, &str, &str); 3] = [
        (Look::Jarvis, "jarvis", "JARVIS"),
        (Look::Terminal, "terminal", "Claude terminal"),
        (Look::Night, "night", "Night City"),
    ];

    pub fn read(text: &str) -> Look {
        Look::ALL.iter().find(|l| l.1 == text).map_or_else(Look::default, |l| l.0)
    }

    pub fn written(self) -> &'static str {
        Look::ALL.iter().find(|l| l.0 == self).map_or("", |l| l.1)
    }

    const fn palette(self) -> &'static Palette {
        match self {
            Look::Jarvis => &JARVIS,
            Look::Terminal => &TERMINAL,
            Look::Night => &NIGHT,
        }
    }
}

struct Palette {
    eye: Color32,
    accent: Color32,
    dim: Color32,
    warn: Color32,
    admin: Color32,
    bad: Color32,
    good: Color32,
    card: Color32,
    text: Color32,
    strong: Color32,
    /// Behind the tabs.
    strip: Color32,
    /// Around buttons.
    edge: Color32,
    deep: Color32,
    back: Color32,
    line: Color32,
    /// Behind a button that is on, and behind selected text.
    marked: Color32,
    /// The text of a button that is on, and in "Night City" selected text.
    chosen: Color32,
    /// The bars of the usage limits.
    fill: Color32,
    /// Buttons: at rest, under the mouse, pressed, with their menu open.
    buttons: [Color32; 4],
    /// The terminal: its text, its cursor, and the 16 colours of programs.
    letters: Color32,
    cursor: Color32,
    ansi: [Color32; 16],
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

const JARVIS: Palette = Palette {
    // As in the icon.
    eye: {
        let [r, g, b] = crate::icon::EYE;
        rgb(r, g, b)
    },
    accent: rgb(80, 215, 255),
    dim: rgb(110, 145, 165),
    warn: rgb(255, 190, 80),
    admin: rgb(255, 130, 30),
    bad: rgb(255, 105, 105),
    good: rgb(95, 225, 160),
    card: rgb(11, 24, 34),
    text: rgb(208, 228, 238),
    strong: rgb(208, 228, 238),
    strip: rgb(5, 12, 18),
    edge: rgb(28, 66, 84),
    deep: rgb(3, 8, 12),
    back: rgb(5, 12, 18),
    line: rgb(28, 66, 84),
    marked: rgb(20, 85, 110),
    chosen: rgb(80, 215, 255),
    fill: rgb(38, 132, 164),
    buttons: [rgb(14, 34, 47), rgb(20, 52, 70), rgb(28, 78, 102), rgb(16, 42, 58)],
    letters: rgb(208, 228, 238),
    cursor: rgb(80, 215, 255),
    ansi: [
        rgb(20, 34, 44),
        rgb(235, 95, 95),
        rgb(85, 205, 145),
        rgb(235, 180, 80),
        rgb(85, 150, 245),
        rgb(200, 125, 235),
        rgb(70, 195, 230),
        rgb(195, 212, 222),
        rgb(100, 128, 145),
        rgb(255, 125, 125),
        rgb(120, 240, 180),
        rgb(255, 210, 115),
        rgb(125, 180, 255),
        rgb(225, 160, 255),
        rgb(115, 228, 255),
        rgb(240, 248, 252),
    ],
};

/// Claude Code 2.1.357, theme "dark", on "Campbell", the default of Windows Terminal.
const TERMINAL: Palette = Palette {
    eye: rgb(255, 255, 255),
    accent: rgb(215, 119, 87),
    dim: rgb(153, 153, 153),
    warn: rgb(255, 193, 7),
    // Orange is the accent here.
    admin: rgb(175, 135, 255),
    bad: rgb(255, 107, 128),
    good: rgb(78, 186, 101),
    card: rgb(28, 28, 28),
    text: rgb(204, 204, 204),
    strong: rgb(255, 255, 255),
    strip: rgb(46, 46, 46),
    edge: rgb(50, 50, 50),
    deep: rgb(12, 12, 12),
    back: rgb(12, 12, 12),
    line: rgb(80, 80, 80),
    marked: rgb(38, 79, 120),
    chosen: rgb(255, 255, 255),
    fill: rgb(19, 161, 14),
    buttons: [rgb(26, 26, 26), rgb(55, 55, 55), rgb(75, 75, 75), rgb(50, 50, 50)],
    letters: rgb(204, 204, 204),
    cursor: rgb(255, 255, 255),
    ansi: [
        rgb(12, 12, 12),
        rgb(197, 15, 31),
        rgb(19, 161, 14),
        rgb(193, 156, 0),
        rgb(0, 55, 218),
        rgb(136, 23, 152),
        rgb(58, 150, 221),
        rgb(204, 204, 204),
        rgb(118, 118, 118),
        rgb(231, 72, 86),
        rgb(22, 198, 12),
        rgb(249, 241, 165),
        rgb(59, 120, 255),
        rgb(180, 0, 158),
        rgb(97, 214, 214),
        rgb(242, 242, 242),
    ],
};

const NIGHT: Palette = Palette {
    eye: rgb(110, 240, 250),
    accent: rgb(248, 230, 50),
    dim: rgb(172, 118, 130),
    warn: rgb(255, 160, 50),
    admin: rgb(255, 120, 200),
    bad: rgb(255, 88, 96),
    good: rgb(70, 230, 170),
    card: rgb(24, 12, 24),
    text: rgb(230, 218, 222),
    strong: rgb(250, 240, 242),
    strip: rgb(9, 5, 13),
    edge: rgb(128, 36, 54),
    deep: rgb(7, 4, 11),
    back: rgb(11, 7, 17),
    line: rgb(92, 28, 44),
    marked: rgb(236, 220, 128),
    chosen: rgb(26, 12, 25),
    fill: rgb(222, 204, 110),
    buttons: [rgb(34, 14, 28), rgb(62, 20, 38), rgb(92, 26, 48), rgb(48, 16, 32)],
    letters: rgb(230, 218, 222),
    cursor: rgb(248, 230, 50),
    ansi: [
        rgb(38, 22, 38),
        rgb(240, 70, 85),
        rgb(65, 205, 150),
        rgb(225, 205, 50),
        rgb(90, 135, 245),
        rgb(225, 80, 180),
        rgb(70, 205, 220),
        rgb(210, 198, 204),
        rgb(135, 100, 118),
        rgb(255, 110, 120),
        rgb(100, 245, 185),
        rgb(252, 240, 100),
        rgb(130, 170, 255),
        rgb(255, 125, 210),
        rgb(125, 242, 252),
        rgb(250, 242, 246),
    ],
};

thread_local! {
    /// All windows are drawn by one thread. Tests run side by side, each with its own.
    static LOOK: Cell<Look> = const { Cell::new(Look::Jarvis) };
    static FLAT: Cell<bool> = const { Cell::new(false) };
    static FLAT_CLAWD: Cell<bool> = const { Cell::new(false) };
    static FLAT_CYBER: Cell<bool> = const { Cell::new(false) };
}

fn now() -> &'static Palette {
    LOOK.get().palette()
}

/// The name of who is in the side panel, as wide as the button has room for: Clawd is the mascot of Claude Code.
pub fn jarvis() -> &'static str {
    match LOOK.get() {
        Look::Jarvis => "J.A.R.V.I.S",
        Look::Terminal => "CLAWD",
        Look::Night => "CYBER",
    }
}

/// Whether it is "Night City", with the face of `face.rs`.
pub fn night() -> bool {
    LOOK.get() == Look::Night
}
/// The light that face is made of.
pub fn figure() -> Color32 {
    rgb(255, 64, 118)
}

/// The eye of Jarvis.
pub fn eye() -> Color32 {
    now().eye
}
pub fn accent() -> Color32 {
    now().accent
}
pub fn dim() -> Color32 {
    now().dim
}
pub fn warn() -> Color32 {
    now().warn
}
/// Only for admin rights.
pub fn admin() -> Color32 {
    now().admin
}
pub fn bad() -> Color32 {
    now().bad
}
pub fn good() -> Color32 {
    now().good
}
pub fn card() -> Color32 {
    now().card
}
pub fn text() -> Color32 {
    now().text
}
pub fn strong() -> Color32 {
    now().strong
}
pub fn strip() -> Color32 {
    now().strip
}
/// Whether the conversation is drawn as in a terminal, see `plain.rs`.
pub fn terminal() -> bool {
    LOOK.get() == Look::Terminal
}
/// Only for that look, from Claude Code: behind what the owner said, the lines around the field, and `!`.
pub fn said() -> Color32 {
    rgb(55, 55, 55)
}
pub fn rule() -> Color32 {
    rgb(136, 136, 136)
}
pub fn bash() -> Color32 {
    rgb(253, 93, 177)
}
/// Inside fields and bars, and behind the terminal.
pub fn deep() -> Color32 {
    now().deep
}
pub fn line() -> Color32 {
    now().line
}
/// Behind selected text.
pub fn marked() -> Color32 {
    now().marked
}
/// Selected text itself, where it does not keep its color: "Night City" has a light color behind it.
pub fn chosen() -> Option<Color32> {
    night().then(|| now().chosen)
}
/// Over selected text that keeps its color.
pub fn veil() -> Color32 {
    if night() { marked() } else { accent() }.gamma_multiply(0.35)
}
pub fn fill() -> Color32 {
    now().fill
}
pub fn letters() -> Color32 {
    now().letters
}
pub fn cursor() -> Color32 {
    now().cursor
}
pub fn ansi(i: usize) -> Color32 {
    now().ansi[i]
}

/// What all windows of the app have in common. No icon: eframe would put its own there, and it gives the taskbar one only
/// once, at the start. `Window::dress` does it.
pub fn window() -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_app_id("claude-hud")
        .with_icon(Arc::new(egui::IconData::default()))
        .with_min_inner_size([480.0, 300.0])
}

/// Once at the start.
pub fn apply(ctx: &egui::Context, look: Look) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(9.0, 4.0);
    });
    ctx.add_plugin(Corners);
    wear(ctx, look);
}

/// In "Night City" each box has its lower right corner cut off. Done when all is drawn, so that nothing is left out:
/// the boxes of the app are the ones with this rounding.
struct Corners;

const ROUND: CornerRadius = CornerRadius::same(3);

impl egui::Plugin for Corners {
    fn debug_name(&self) -> &'static str {
        "cut corners"
    }

    fn output_hook(&mut self, ctx: &egui::Context, output: &mut egui::FullOutput) {
        if night() {
            let pixels = ctx.pixels_per_point();
            output.shapes.iter_mut().for_each(|s| cut(&mut s.shape, pixels));
        }
    }
}

fn cut(shape: &mut egui::Shape, pixels: f32) {
    use egui::{StrokeKind, emath::GuiRounding, pos2};
    let r = match shape {
        egui::Shape::Vec(all) => return all.iter_mut().for_each(|s| cut(s, pixels)),
        egui::Shape::Rect(r) if r.corner_radius == ROUND && r.blur_width == 0.0 && r.brush.is_none() => r,
        _ => return,
    };
    // egui outlines the field one writes in with the color of selected text, and that is dark here.
    if r.stroke.color == NIGHT.chosen {
        r.stroke.color = NIGHT.marked;
    }
    let size = r.rect.size();
    if size.min_elem() < 5.0 {
        return;
    }
    let off = match r.stroke_kind {
        StrokeKind::Inside => -0.5,
        StrokeKind::Middle => 0.0,
        StrokeKind::Outside => 0.5,
    };
    let all = r.rect.round_to_pixels(pixels).expand(off * r.stroke.width);
    let less = (size.min_elem() * 0.34).min(9.0);
    let points = vec![
        all.left_top(),
        all.right_top(),
        pos2(all.right(), all.bottom() - less),
        pos2(all.right() - less, all.bottom()),
        all.left_bottom(),
    ];
    *shape = egui::Shape::convex_polygon(points, r.fill, r.stroke);
}

/// Only which colours are used from now on.
pub fn set(look: Look) {
    LOOK.set(look);
}

/// Whether Jarvis is drawn as shapes instead of as his 3D model.
pub fn flat() -> bool {
    FLAT.get()
}

pub fn set_flat(flat: bool) {
    FLAT.set(flat);
}

/// Whether Clawd is drawn flat, as in the terminal, instead of as solid boxes.
pub fn flat_clawd() -> bool {
    FLAT_CLAWD.get()
}

pub fn set_flat_clawd(flat: bool) {
    FLAT_CLAWD.set(flat);
}

/// Whether the woman of "Night City" is drawn flat, as an illustration, instead of with depth.
pub fn flat_cyber() -> bool {
    FLAT_CYBER.get()
}

pub fn set_flat_cyber(flat: bool) {
    FLAT_CYBER.set(flat);
}

/// The colours by name, for the phone app.
pub fn palette() -> [(&'static str, Color32); 28] {
    let p = now();
    [
        ("eye", p.eye),
        ("accent", p.accent),
        ("dim", p.dim),
        ("warn", p.warn),
        ("admin", p.admin),
        ("bad", p.bad),
        ("good", p.good),
        ("card", p.card),
        ("text", p.text),
        ("strong", p.strong),
        ("strip", p.strip),
        ("edge", p.edge),
        ("deep", p.deep),
        ("back", p.back),
        ("line", p.line),
        ("cursor", p.cursor),
        ("marked", p.marked),
        ("chosen", p.chosen),
        ("fill", p.fill),
        ("button", p.buttons[0]),
        ("pressed", p.buttons[2]),
        ("said", said()),
        ("rule", rule()),
        ("bash", bash()),
        // As `plain::hue` takes them for the bars.
        ("bar_bad", ansi(1)),
        ("bar_good", ansi(2)),
        ("bar_warn", ansi(3)),
        ("bar_ahead", ansi(6)),
    ]
}

/// Another look, at once.
pub fn wear(ctx: &egui::Context, look: Look) {
    set(look);
    ctx.set_fonts(fonts(look));
    let p = look.palette();
    ctx.all_styles_mut(|s| {
        s.text_styles = egui::Style::default().text_styles;
        for (style, font) in &mut s.text_styles {
            font.size *= match (look, style) {
                (Look::Jarvis | Look::Night, _) => 1.08,
                // A terminal has one size; only what is beside the conversation is a little smaller.
                (_, egui::TextStyle::Heading) => 0.85,
                (_, egui::TextStyle::Small) => 1.3,
                _ => 1.08,
            };
        }
        let mut v = Visuals::dark();
        if look == Look::Night {
            (v.window_corner_radius, v.menu_corner_radius) = (ROUND, ROUND);
            // Around tables.
            v.widgets.noninteractive.corner_radius = ROUND;
        }
        v.panel_fill = p.back;
        v.window_fill = p.card;
        v.window_stroke = Stroke::new(1.0, p.line);
        v.extreme_bg_color = p.deep;
        v.faint_bg_color = p.card;
        v.hyperlink_color = p.accent;
        v.warn_fg_color = p.warn;
        v.error_fg_color = p.bad;
        v.selection.bg_fill = p.marked;
        v.selection.stroke = Stroke::new(1.0, p.chosen);
        let w = &mut v.widgets;
        w.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
        w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
        for (state, fill, line) in [
            (&mut w.inactive, p.buttons[0], p.edge),
            (&mut w.hovered, p.buttons[1], p.accent),
            (&mut w.active, p.buttons[2], p.accent),
            (&mut w.open, p.buttons[3], p.edge),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0, line);
            state.fg_stroke = Stroke::new(1.0, p.text);
            state.corner_radius = ROUND;
        }
        // What egui takes for strong text.
        v.widgets.active.fg_stroke.color = p.strong;
        s.visuals = v;
    });
}

pub fn terminal_font() -> FontFamily {
    FontFamily::Name("terminal".into())
}

/// The family for what others write in Global Chat: the usual letters, and Windows' emoji in their colours.
pub const CHAT: &str = "chat";

/// Windows' own fonts where they exist; egui's fonts stay behind them for missing characters.
fn fonts(look: Look) -> FontDefinitions {
    let mut f = FontDefinitions::default();
    let mut add = |family, file: &str, first: bool| {
        if let Ok(bytes) = std::fs::read(format!("C:/Windows/Fonts/{file}")) {
            f.font_data.insert(file.into(), Arc::new(FontData::from_owned(bytes)));
            let list = f.families.entry(family).or_default();
            list.insert(if first { 0 } else { list.len() }, file.into());
        }
    };
    add(FontFamily::Proportional, "segoeui.ttf", true);
    add(FontFamily::Monospace, "consola.ttf", true);
    // Narrow and square, as the letters of that game.
    if look == Look::Night {
        add(FontFamily::Proportional, "bahnschrift.ttf", true);
    }
    // Not on every PC; then it stays with the others.
    if look == Look::Terminal {
        add(FontFamily::Proportional, "CascadiaMono.ttf", true);
        add(FontFamily::Monospace, "CascadiaMono.ttf", true);
    }
    add(FontFamily::Proportional, "seguisym.ttf", false);
    add(FontFamily::Monospace, "seguisym.ttf", false);
    // Its letters stand higher in their line than those of the others.
    if let Some(font) = f.font_data.get_mut("bahnschrift.ttf") {
        Arc::make_mut(font).tweak.y_offset_factor = 0.08;
    }
    // The terminal keeps the letters where the font has them: lines and blocks must meet from cell to cell.
    let mut plain = f.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
    if let Some(font) = f.font_data.get("consola.ttf").cloned() {
        f.font_data.insert("terminal".into(), font.clone());
        plain.iter_mut().filter(|n| *n == "consola.ttf").for_each(|n| *n = "terminal".into());
        // Elsewhere they stand too high beside normal text.
        let mut lower = (*font).clone();
        lower.tweak.y_offset_factor = 0.16;
        f.font_data.insert("consola.ttf".into(), Arc::new(lower));
    }
    f.families.insert(terminal_font(), plain);
    // Not first: it has digits of its own, made for emoji on keys.
    let mut chat = f.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/seguiemj.ttf") {
        f.font_data.insert("seguiemj.ttf".into(), Arc::new(FontData::from_owned(bytes)));
        chat.insert(chat.len().min(1), "seguiemj.ttf".into());
    }
    f.families.insert(FontFamily::Name(CHAT.into()), chat);
    f
}
