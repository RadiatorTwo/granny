//! The launcher's look, in the style of Granny's menu: a slate-violet wall that gets darker
//! downwards, pale lilac capitals leaning forward for what can be chosen, an orange heart that
//! glows next to what is chosen, blossoms pressed faintly into the wall. All of it is drawn
//! here: no picture or font of the game goes into the launcher.

use launcher::Look;
use launcher::egui::text::{LayoutJob, TextFormat};
use launcher::egui::{
    self, Color32, CornerRadius, FontId, Frame, Galley, Margin, Painter, Pos2, Rect, Response,
    RichText, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui, Vec2, pos2, vec2,
};
use std::f32::consts::TAU;
use std::sync::Arc;

const WALL_TOP: Color32 = Color32::from_rgb(62, 60, 104);
const WALL_BOTTOM: Color32 = Color32::from_rgb(22, 20, 42);
/// a plate on the wall (the panel, a dialog)
const PLATE: Color32 = Color32::from_rgb(38, 36, 68);
const FACE: Color32 = Color32::from_rgb(58, 55, 96);
const FACE_HOT: Color32 = Color32::from_rgb(78, 74, 122);
const EDGE: Color32 = Color32::from_rgb(108, 104, 142);
const EDGE_HI: Color32 = Color32::from_rgb(169, 165, 200);
const SHADOW: Color32 = Color32::from_rgb(12, 11, 26);
const TEXT: Color32 = Color32::from_rgb(230, 227, 244);
const TEXT_DIM: Color32 = Color32::from_rgb(156, 153, 188);
/// the menu's letters
const LILAC: Color32 = Color32::from_rgb(182, 178, 220);
/// a blossom's heart
const HEART: Color32 = Color32::from_rgb(232, 154, 60);
const HEART_HOT: Color32 = Color32::from_rgb(255, 200, 116);
/// text on orange
const INK: Color32 = Color32::from_rgb(36, 26, 20);

pub struct GameLook;

impl Look for GameLook {
    fn window_size(&self) -> ([f32; 2], [f32; 2]) {
        ([820.0, 700.0], [680.0, 520.0])
    }

    fn install(&self, ctx: &egui::Context) {
        let mut style = (*ctx.global_style()).clone();
        style.visuals = egui::Visuals::dark();
        let v = &mut style.visuals;
        v.panel_fill = WALL_BOTTOM;
        v.window_fill = PLATE;
        v.window_stroke = Stroke::new(1.0, EDGE);
        v.extreme_bg_color = Color32::from_rgb(26, 25, 48);
        v.faint_bg_color = PLATE;
        v.hyperlink_color = HEART_HOT;
        v.error_fg_color = self.error_colour();
        v.selection.bg_fill = alpha(HEART, 150);
        v.selection.stroke = Stroke::new(1.0, TEXT);
        v.override_text_color = Some(TEXT);
        let w = &mut v.widgets;
        for (wv, fill, stroke, text) in [
            (&mut w.noninteractive, PLATE, alpha(EDGE, 140), TEXT),
            (&mut w.inactive, FACE, EDGE, TEXT),
            (&mut w.hovered, FACE_HOT, HEART, Color32::WHITE),
            (&mut w.active, FACE_HOT, HEART_HOT, Color32::WHITE),
            (&mut w.open, FACE_HOT, HEART, TEXT),
        ] {
            wv.bg_fill = fill;
            wv.weak_bg_fill = fill;
            wv.bg_stroke = Stroke::new(1.0, stroke);
            wv.fg_stroke = Stroke::new(1.0, text);
            wv.corner_radius = CornerRadius::same(5);
            wv.expansion = 0.0;
        }
        use egui::FontFamily::{Monospace, Proportional};
        for (s, size, family) in [
            (TextStyle::Small, 12.0, Proportional),
            (TextStyle::Body, 15.0, Proportional),
            (TextStyle::Button, 15.0, Proportional),
            (TextStyle::Heading, 22.0, Proportional),
            (TextStyle::Monospace, 14.0, Monospace),
        ] {
            style.text_styles.insert(s, FontId::new(size, family));
        }
        ctx.set_global_style(style);
    }

    fn background(&self, painter: &Painter, rect: Rect) {
        // the wall: lighter where the light falls (top left), dark at the bottom
        let mid = mix(WALL_TOP, WALL_BOTTOM, 0.45);
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(rect.left_top(), WALL_TOP);
        mesh.colored_vertex(rect.right_top(), mid);
        mesh.colored_vertex(rect.right_bottom(), WALL_BOTTOM);
        mesh.colored_vertex(rect.left_bottom(), mix(WALL_BOTTOM, mid, 0.35));
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(Shape::mesh(mesh));
        // blossoms pressed into it, where nothing is written
        blossom(painter, pos2(rect.right() - 150.0, rect.top() + 44.0), 30.0, 0.3, 0.55);
        blossom(painter, pos2(rect.right() - 66.0, rect.top() + 26.0), 17.0, 1.1, 0.35);
        blossom(painter, pos2(rect.left() + 34.0, rect.bottom() - 34.0), 24.0, 0.8, 0.5);
    }

    fn header(&self, ui: &mut Ui, title: &str, version: &str) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
        let p = ui.painter();
        // the name raised from the wall: its shadow below, a light edge above
        let at = pos2(rect.left() + 2.0, rect.top() + 2.0);
        raised(p, at, title, 40.0, LILAC);
        let what = leaning(p, &format!("v{version}"), 14.0, TEXT_DIM);
        let x = rect.right() - what.size().x - 4.0;
        p.galley(pos2(x, rect.bottom() - what.size().y - 4.0), what, TEXT_DIM);
    }

    fn tab(&self, ui: &mut Ui, text: &str, size: Vec2, on: bool) -> Response {
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let hot = response.hovered() && ui.is_enabled();
        let p = ui.painter();
        let colour = match (on, hot) {
            (true, _) => TEXT,
            (false, true) => Color32::WHITE,
            (false, false) => LILAC,
        };
        let g = leaning(p, &text.to_uppercase(), 16.0, colour);
        // the heart before the word, the two centred together
        let w = g.size().x + 18.0;
        let x = rect.center().x - w / 2.0;
        let glow = if on { 1.0 } else if hot { 0.5 } else { 0.0 };
        heart(p, pos2(x + 5.0, rect.center().y + 1.0), 4.5, glow);
        let at = pos2(x + 18.0, rect.center().y - g.size().y / 2.0);
        p.galley(at + vec2(1.5, 1.5), leaning(p, &text.to_uppercase(), 16.0, SHADOW), SHADOW);
        p.galley(at, g, colour);
        if on {
            let y = rect.bottom() - 2.0;
            p.hline(x..=x + w, y, Stroke::new(1.5, alpha(HEART, 170)));
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    fn panel(&self, painter: &Painter, rect: Rect) {
        // a plate let into the wall: a shadow under its top and left edge, light on the others
        painter.rect_filled(rect, 10, alpha(PLATE, 222));
        painter.rect_stroke(rect, 10, Stroke::new(1.0, alpha(EDGE, 150)), StrokeKind::Inside);
        let r = rect.shrink(1.0);
        painter.hline(r.left() + 9.0..=r.right() - 9.0, r.top(), Stroke::new(1.0, alpha(SHADOW, 200)));
        painter.hline(
            r.left() + 9.0..=r.right() - 9.0,
            r.bottom(),
            Stroke::new(1.0, alpha(EDGE_HI, 90)),
        );
    }

    fn section(&self, ui: &mut Ui, text: &str) {
        ui.add_space(4.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
        let p = ui.painter();
        heart(p, pos2(rect.left() + 5.0, rect.center().y), 3.5, 0.6);
        let g = leaning(p, &text.to_uppercase(), 15.0, LILAC);
        let x = rect.left() + 16.0;
        let end = x + g.size().x + 12.0;
        p.galley(pos2(x, rect.center().y - g.size().y / 2.0), g, LILAC);
        if end + 20.0 < rect.right() {
            p.hline(end..=rect.right(), rect.center().y, Stroke::new(1.0, alpha(EDGE, 110)));
        }
        ui.add_space(4.0);
    }

    fn note(&self, ui: &mut Ui, text: &str) {
        ui.label(RichText::new(text).size(13.5).color(TEXT_DIM));
    }

    fn button(&self, ui: &mut Ui, text: &str) -> Response {
        let g = ui
            .painter()
            .layout_no_wrap(text.to_string(), FontId::proportional(15.0), TEXT);
        let (rect, response) =
            ui.allocate_exact_size(vec2(g.size().x + 32.0, 28.0), Sense::click());
        let enabled = ui.is_enabled();
        let hot = response.hovered() && enabled;
        let down = hot && response.is_pointer_button_down_on();
        let (fill, stroke, colour) = if down {
            (HEART, HEART_HOT, INK)
        } else if hot {
            (FACE_HOT, HEART, Color32::WHITE)
        } else {
            (FACE, EDGE, TEXT)
        };
        let dim = |c: Color32| if enabled { c } else { c.gamma_multiply(0.45) };
        let p = ui.painter();
        p.rect_filled(rect, 6, dim(fill));
        p.rect_stroke(rect, 6, Stroke::new(1.0, dim(stroke)), StrokeKind::Inside);
        p.galley(rect.center() - g.size() / 2.0, g, dim(colour));
        if enabled {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response
        }
    }

    fn big_button(&self, ui: &mut Ui, text: &str, size: Vec2, main: bool) -> Response {
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let enabled = ui.is_enabled();
        let hot = response.hovered() && enabled;
        let dim = |c: Color32| if enabled { c } else { c.gamma_multiply(0.45) };
        let (fill, stroke, colour) = match (main, hot) {
            (true, false) => (HEART, HEART_HOT, INK),
            (true, true) => (HEART_HOT, Color32::WHITE, INK),
            (false, false) => (FACE, EDGE, TEXT),
            (false, true) => (FACE_HOT, HEART, Color32::WHITE),
        };
        let p = ui.painter();
        if main && enabled {
            // the heart's glow around the button meant to be pressed
            for (grow, a) in [(6.0, 16), (4.0, 28), (2.0, 44)] {
                p.rect_filled(rect.expand(grow), 9.0 + grow, alpha(HEART, a));
            }
        }
        p.rect_filled(rect, 9, dim(fill));
        p.rect_stroke(rect, 9, Stroke::new(1.5, dim(stroke)), StrokeKind::Inside);
        let g = leaning(p, &text.to_uppercase(), size.y * 0.45, dim(colour));
        let at = rect.center() - g.size() / 2.0;
        if main {
            // heavier (egui's fonts have no bold): twice, a little apart
            p.galley(at + vec2(0.7, 0.0), g.clone(), dim(colour));
        }
        p.galley(at, g, dim(colour));
        if enabled {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response
        }
    }

    fn dialog_title(&self, ui: &mut Ui, text: &str) {
        ui.label(
            RichText::new(text.to_uppercase())
                .size(19.0)
                .italics()
                .color(LILAC),
        );
    }

    fn dialog_frame(&self, ctx: &egui::Context) -> Frame {
        Frame::popup(&ctx.global_style())
            .fill(PLATE)
            .stroke(Stroke::new(1.5, EDGE_HI))
            .corner_radius(10)
            .inner_margin(Margin::same(18))
    }

    fn error_colour(&self) -> Color32 {
        Color32::from_rgb(255, 120, 110)
    }

    fn status_inset(&self) -> f32 {
        // clear of the blossom in the lower left corner
        56.0
    }
}

fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// `a` with the share `t` of `b`.
fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Text leaning forward, as the menu's.
fn leaning(p: &Painter, text: &str, size: f32, colour: Color32) -> Arc<Galley> {
    let mut job = LayoutJob::default();
    job.append(
        text,
        0.0,
        TextFormat {
            font_id: FontId::proportional(size),
            color: colour,
            italics: true,
            ..Default::default()
        },
    );
    p.layout_job(job)
}

/// Text raised from the wall: a shadow below and to the right, a light edge above, heavy.
fn raised(p: &Painter, at: Pos2, text: &str, size: f32, colour: Color32) {
    let shadow = leaning(p, text, size, SHADOW);
    p.galley(at + vec2(2.5, 3.0), shadow, SHADOW);
    let light = leaning(p, text, size, EDGE_HI);
    p.galley(at + vec2(-0.8, -1.0), light, EDGE_HI);
    let g = leaning(p, text, size, colour);
    for dx in [0.0, 0.6, 1.2] {
        p.galley(at + vec2(dx, 0.0), g.clone(), colour);
    }
}

/// A blossom's heart: an orange point with its glow (`glow` 0: a dull point, 1: alight).
fn heart(p: &Painter, at: Pos2, r: f32, glow: f32) {
    if glow > 0.0 {
        for (k, a) in [(3.2, 18.0), (2.3, 34.0), (1.6, 60.0)] {
            p.circle_filled(at, r * k, alpha(HEART, (a * glow) as u8));
        }
    }
    let core = mix(mix(EDGE, HEART, 0.35), HEART, glow);
    p.circle_filled(at, r, core);
    if glow > 0.0 {
        p.circle_filled(at - vec2(r * 0.25, r * 0.25), r * 0.45, alpha(HEART_HOT, (230.0 * glow) as u8));
    }
}

/// The outline of a petal from the blossom's middle `c` outwards at `angle`, `len` long.
fn petal(c: Pos2, angle: f32, len: f32) -> Vec<Pos2> {
    const N: usize = 18;
    let (sin, cos) = angle.sin_cos();
    (0..N)
        .map(|k| {
            let t = k as f32 / N as f32 * TAU;
            // an ellipse from the middle to the tip, wider towards the tip
            let along = len * (0.52 + 0.48 * t.cos());
            let wide = len * 0.30 * t.sin() * (0.75 + 0.25 * t.cos());
            c + vec2(along * cos - wide * sin, along * sin + wide * cos)
        })
        .collect()
}

/// A blossom of five petals pressed into the wall, `r` to its petals' tips, turned by `turn`
/// (radians); its heart glows by `glow`.
fn blossom(p: &Painter, c: Pos2, r: f32, turn: f32, glow: f32) {
    for (shift, colour) in [
        (vec2(2.0, 2.5), alpha(SHADOW, 90)),
        (vec2(-0.8, -1.0), alpha(EDGE_HI, 40)),
        (Vec2::ZERO, alpha(LILAC, 46)),
    ] {
        for k in 0..5 {
            let angle = turn + k as f32 / 5.0 * TAU;
            p.add(Shape::convex_polygon(petal(c + shift, angle, r), colour, Stroke::NONE));
        }
    }
    heart(p, c, r * 0.17, glow);
}

/// The window's icon: a blossom with its orange heart on the wall's violet.
pub fn icon() -> egui::IconData {
    const N: usize = 64;
    let mut rgba = vec![0u8; N * N * 4];
    let c = N as f32 / 2.0;
    for y in 0..N {
        for x in 0..N {
            let (dx, dy) = (x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let (d, angle) = (dx.hypot(dy), dy.atan2(dx));
            // five petals: how far the blossom reaches in this direction
            let reach = 10.0 + 19.0 * (2.5 * (angle + 0.3)).cos().abs().powf(0.6);
            let wall = mix(WALL_TOP, WALL_BOTTOM, y as f32 / N as f32);
            let px = if d < 6.5 {
                mix(HEART_HOT, HEART, d / 6.5)
            } else if d < reach {
                mix(LILAC, EDGE, d / 29.0)
            } else {
                wall
            };
            rgba[(y * N + x) * 4..][..4].copy_from_slice(&[px.r(), px.g(), px.b(), 255]);
        }
    }
    egui::IconData {
        rgba,
        width: N as u32,
        height: N as u32,
    }
}
