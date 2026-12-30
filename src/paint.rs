//! Drawing with cairo and pango: colours, line icons, text, and the pieces that fan out of the dot.
use crate::{config::color, icons::Icons};
use cairo::{Context, Format, ImageSurface};
use pango::{EllipsizeMode, FontDescription, Layout, Weight, WrapMode};
use serde_json::Value;
use std::f64::consts::PI;

pub type Rgb = (f64, f64, f64);
pub type Act = (String, Value);
#[derive(Clone, Default)]
pub struct Theme { pub solid: Rgb, pub raised: Rgb, pub hover: Rgb, pub line: Rgb, pub ink: Rgb, pub mute: Rgb, pub accent: Rgb, pub on_accent: Rgb, pub alert: Rgb, pub good: Rgb, pub mine: Rgb, pub font: String, pub age: u32 }
impl Theme {
    pub fn read(c: &Value, age: u32) -> Self {
        let g = |k: &str| color(c["colors"][k].as_str().unwrap_or("")).unwrap_or((1.0, 0.0, 1.0));
        Theme { solid: g("solid"), raised: g("raised"), hover: g("hover"), line: g("line"), ink: g("ink"), mute: g("mute"), accent: g("accent"), on_accent: g("on_accent"), alert: g("alert"), good: g("good"), mine: g("mine"), font: c["font"].as_str().unwrap_or("sans").into(), age }
    }
}
pub fn ink(cr: &Context, c: Rgb) { cr.set_source_rgb(c.0, c.1, c.2) }
pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb { (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t) }

/// Line icons on a 24 by 24 grid, as SVG path data. "O x y r" is an extra command for a circle.
const GLYPHS: &[(&str, &str)] = &[
    ("cat", "M5 4.500l4.500 3h5l4.500-3V13a7 7 0 0 1-14 0zM9.500 12.500v.01M14.500 12.500v.01"),
    ("app", "M5 5h5.500v5.500h-5.500zM13.500 5h5.500v5.500h-5.500zM5 13.500h5.500v5.500h-5.500zM13.500 13.500h5.500v5.500h-5.500z"),
    ("search", "O10.5 10.5 6M15 15l5 5"),
    ("sound", "M4 9.5v5h3.5L12 19V5L7.5 9.5zM15.5 9a4.2 4.2 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11"),
    ("mute", "M4 9.5v5h3.5L12 19V5L7.5 9.5zM16 9.5l5 5m0-5-5 5"),
    ("wifi", "M3 9.5a13 13 0 0 1 18 0M6.5 13a8 8 0 0 1 11 0M10 16.5a3 3 0 0 1 4 0M12 19.5v.01"),
    ("wifi2", "M6.5 13a8 8 0 0 1 11 0M10 16.5a3 3 0 0 1 4 0M12 19.5v.01"), ("wifi1", "M10 16.5a3 3 0 0 1 4 0M12 19.5v.01"),
    ("phones", "M4.5 14v-2a7.5 7.5 0 0 1 15 0v2M4.5 14h3v6h-3zM16.5 14h3v6h-3z"), ("mouse", "M7 9a5 5 0 0 1 10 0v6a5 5 0 0 1-10 0zM12 7.5v3"),
    ("keys", "M3 7h18v10H3zM7 10.5v.01M12 10.5v.01M17 10.5v.01M8 14h8"), ("phone", "M7.5 3h9v18h-9zM11.5 18h1"), ("close", "M6.5 6.5l11 11m0-11-11 11"),
    ("wire", "M9 4h6v6h-6zM12 10v4M5 14h14M5 14v3M19 14v3M3 17h4v3h-4zM17 17h4v3h-4z"),
    ("bt", "m7 7.5 10 9-5 4.5V3l5 4.5-10 9"),
    ("bell", "M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.500h-15zM10.5 21h3"),
    ("moon", "M19.5 14A8 8 0 0 1 10 4.5a8 8 0 1 0 9.5 9.500z"),
    ("minus", "M6 12H18"), ("plus", "M6 12H18M12 6V18"),
    ("play", "M8 5.5v13l10-6.5z"), ("pause", "M8.5 6v12M15.5 6v12"), ("next", "M6 6v12l8-6zM17.5 6v12"), ("left", "M14.500 6l-6 6 6 6"), ("right", "M9.500 6l6 6-6 6"), ("prev", "M18 6v12l-8-6zM6.500 6v12"), ("clip", "M6 5.500h12V20H6zM9 3.500h6v4H9zM9 12h6M9 16h4"),
    ("cal", "M4 6h16v14H4zM4 10.5h16M8.5 3.5V7m7-3.5V7"), ("snip", "M4 8.5V4h4.5M15.5 4H20v4.5M20 15.5V20h-4.5M8.5 20H4v-4.5"),
    ("screen", "M3 5h18v11H3zM8.5 20h7M12 16v4"), ("box", "M5 5h14v14h-14z"), ("ticked", "M5 5h14v14h-14zM8.5 12l2.5 2.5 4.5-5"),
    ("lock", "M6 11h12v9h-12zM8.500 11V8a3.5 3.5 0 0 1 7 0v3"), ("power", "M12 4v8M7.5 6.800a7.5 7.5 0 1 0 9 0"),
];

/// Enough of SVG path data for the icons above.
fn path(cr: &Context, d: &str) {
    let (b, mut i, mut cmd) = (d.as_bytes(), 0, b'M');
    let num = |i: &mut usize| -> f64 {
        while *i < b.len() && (b[*i] == b' ' || b[*i] == b',') { *i += 1; }
        let s = *i;
        if *i < b.len() && b[*i] == b'-' { *i += 1; }
        let mut dot = false;
        while *i < b.len() && (b[*i].is_ascii_digit() || (b[*i] == b'.' && !dot)) { dot |= b[*i] == b'.'; *i += 1; }
        d[s..*i].parse().unwrap_or(0.0)
    };
    while i < b.len() {
        if b[i] == b' ' { i += 1; continue }
        if b[i].is_ascii_alphabetic() { cmd = b[i]; i += 1; }
        let (x, y) = cr.current_point().unwrap_or((0.0, 0.0));
        let (ox, oy) = if cmd.is_ascii_lowercase() { (x, y) } else { (0.0, 0.0) };
        match cmd.to_ascii_uppercase() {
            b'M' => { let p = (ox + num(&mut i), oy + num(&mut i)); cr.move_to(p.0, p.1); cmd = if cmd == b'm' { b'l' } else { b'L' }; }
            b'L' => { let p = (ox + num(&mut i), oy + num(&mut i)); cr.line_to(p.0, p.1); }
            b'H' => cr.line_to(ox + num(&mut i), y),
            b'V' => cr.line_to(x, oy + num(&mut i)),
            b'A' => { let (r, _, _, large, sweep) = (num(&mut i), num(&mut i), num(&mut i), num(&mut i), num(&mut i)); arc_to(cr, (x, y), r, large > 0.0, sweep > 0.0, (ox + num(&mut i), oy + num(&mut i))); }
            b'O' => { let (cx, cy, r) = (num(&mut i), num(&mut i), num(&mut i)); cr.new_sub_path(); cr.arc(cx, cy, r, 0.0, 2.0 * PI); }
            b'Z' => cr.close_path(),
            _ => return,
        }
    }
}
/// A circular arc between two points, the way SVG describes it.
fn arc_to(cr: &Context, a: (f64, f64), r: f64, large: bool, sweep: bool, b: (f64, f64)) {
    let (dx, dy) = ((b.0 - a.0) / 2.0, (b.1 - a.1) / 2.0);
    let h = dx.hypot(dy);
    if h < 1e-6 { return; }
    let r = r.max(h);
    let k = (r * r - h * h).max(0.0).sqrt() / h * if large == sweep { -1.0 } else { 1.0 };
    let (cx, cy) = (a.0 + dx - dy * k, a.1 + dy + dx * k);
    let (s, e) = ((a.1 - cy).atan2(a.0 - cx), (b.1 - cy).atan2(b.0 - cx));
    if sweep { cr.arc(cx, cy, r, s, e) } else { cr.arc_negative(cx, cy, r, s, e) }
}
pub fn glyph(cr: &Context, name: &str, cx: f64, cy: f64, size: f64, c: Rgb) {
    let Some(g) = GLYPHS.iter().find(|g| g.0 == name) else { return };
    let _ = cr.save();
    cr.translate(cx - size / 2.0, cy - size / 2.0);
    cr.scale(size / 24.0, size / 24.0);
    cr.new_path();
    path(cr, g.1);
    cr.set_line_width(1.9);
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);
    ink(cr, c);
    let _ = cr.stroke();
    let _ = cr.restore();
}
/// "@name" is a line icon, anything else a program icon.
pub fn icon(cr: &Context, ic: &mut Icons, name: &str, cx: f64, cy: f64, size: f64, c: Rgb) { icon_or(cr, ic, name, "app", cx, cy, size, c) }
#[allow(clippy::too_many_arguments)]
pub fn icon_or(cr: &Context, ic: &mut Icons, name: &str, or: &str, cx: f64, cy: f64, size: f64, c: Rgb) {
    if let Some(g) = name.strip_prefix('@') { return glyph(cr, g, cx, cy, size, c); }
    let Some(s) = ic.get(name) else { return glyph(cr, or, cx, cy, size, c) };
    let _ = cr.save();
    let k = size / s.width() as f64;
    cr.translate(cx - size / 2.0, cy - size / 2.0);
    cr.scale(k, k);
    if cr.set_source_surface(s, 0.0, 0.0).is_ok() { let _ = cr.paint(); }
    let _ = cr.restore();
}
/// The colour of a battery: green above a half, then amber, and red near the end.
pub fn charge(t: &Theme, level: f64) -> Rgb { let half = (0.98, 0.77, 0.27); if level >= 50.0 { t.good } else if level > 32.0 { mix(half, t.good, (level - 32.0) / 18.0) } else { mix(t.alert, half, ((level - 15.0) / 17.0).max(0.0)) } }
/// Draws a shape with a coloured edge inside its lower side, like the shade in a comic. `side` is the way the shape faces, and the colour is on the other.
pub fn shade(cr: &Context, c: Option<Rgb>, side: f64, body: impl Fn(&Context)) {
    let Some(c) = c else { return body(cr) };
    let _ = cr.save();
    cr.rectangle(-52.0, -52.0, 104.0, 104.0); cr.clip();
    cr.push_group(); body(cr);
    if let Ok(g) = cr.pop_group() {
        let _ = cr.set_source(&g); let _ = cr.paint();
        // What is left of the shape when the same shape, moved up a little, is taken away from it.
        cr.push_group();
        ink(cr, c); let _ = cr.mask(&g);
        cr.set_operator(cairo::Operator::DestOut); cr.translate(2.5 * side, -4.0); let _ = cr.mask(&g);
        if cr.pop_group_to_source().is_ok() { let _ = cr.paint(); }
    }
    let _ = cr.restore();
}
pub fn round(cr: &Context, x: f64, y: f64, w: f64, h: f64, r: [f64; 4]) {
    let m = (w.min(h) / 2.0).max(0.0);
    let r = r.map(|v| v.clamp(0.0, m));
    cr.new_sub_path();
    cr.arc(x + r[0], y + r[0], r[0], PI, 1.5 * PI);
    cr.arc(x + w - r[1], y + r[1], r[1], 1.5 * PI, 2.0 * PI);
    cr.arc(x + w - r[2], y + h - r[2], r[2], 0.0, 0.5 * PI);
    cr.arc(x + r[3], y + h - r[3], r[3], 0.5 * PI, PI);
    cr.close_path();
}
/// Short words that move: each is laid out once, at one size, and then only copied. Asking the font library for a new size or angle
/// on every frame would make it keep a font for each of them.
#[derive(Default)]
pub struct Labels(std::collections::HashMap<(String, u32, [u8; 3], u64), (ImageSurface, f64, f64)>);
impl Labels {
    pub fn clear(&mut self) { self.0.clear(); }
    /// `k` is the size of the moment, `res` the scale of the monitor.
    pub fn put(&mut self, cr: &Context, font: &str, s: &str, (cx, cy): (f64, f64), px: f64, k: f64, res: f64, c: Rgb) { self.beside(cr, font, s, (cx, cy), px, k, res, c, 0.0) }
    /// `side` is 0 for text around the point, -1 for text that ends there and 1 for text that starts there.
    #[allow(clippy::too_many_arguments)]
    pub fn beside(&mut self, cr: &Context, font: &str, s: &str, (cx, cy): (f64, f64), px: f64, k: f64, res: f64, c: Rgb, side: f64) {
        let key = (s.to_string(), (px * 8.0) as u32, [c.0, c.1, c.2].map(|v| (v * 255.0) as u8), res.to_bits());
        if self.0.len() > 80 && !self.0.contains_key(&key) { self.0.clear(); }
        if !self.0.contains_key(&key) {
            let Ok(probe) = ImageSurface::create(Format::A8, 1, 1).and_then(|s| Context::new(&s)) else { return };
            let (w, h) = size(&text(&probe, font, s, px, 2, Fit::Free));
            let (w, h) = ((w / 2.0).ceil() + 1.0, (h / 2.0).ceil() + 1.0);
            let Ok(img) = ImageSurface::create(Format::ARgb32, (2.0 * w * res).ceil() as i32, (2.0 * h * res).ceil() as i32) else { return };
            if let Ok(q) = Context::new(&img) { q.scale(res, res); centred(&q, font, s, w, h, px, c); }
            self.0.insert(key.clone(), (img, w, h));
        }
        let (img, w, h) = &self.0[&key];
        let _ = cr.save();
        cr.translate(cx, cy);
        cr.scale(k / res, k / res);
        cr.translate((side * (w - 1.0) - w) * res, -h * res);
        if cr.set_source_surface(img, 0.0, 0.0).is_ok() { let _ = cr.paint(); }
        let _ = cr.restore();
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Fit { Free, Cut(f64), Wrap(f64) }
pub fn text(cr: &Context, font: &str, s: &str, size: f64, bold: i32, fit: Fit) -> Layout {
    let l = pangocairo::functions::create_layout(cr);
    let mut f = FontDescription::from_string(font);
    f.set_weight(match bold { 0 => Weight::Normal, 1 => Weight::Medium, _ => Weight::Semibold });
    f.set_absolute_size(size * pango::SCALE as f64);
    l.set_font_description(Some(&f));
    match fit {
        Fit::Free => l.set_single_paragraph_mode(true),
        Fit::Cut(w) => { l.set_single_paragraph_mode(true); l.set_ellipsize(EllipsizeMode::End); l.set_width((w * pango::SCALE as f64) as i32); }
        Fit::Wrap(w) => { l.set_wrap(WrapMode::WordChar); l.set_width((w * pango::SCALE as f64) as i32); l.set_height(-14); l.set_ellipsize(EllipsizeMode::End); }
    }
    l.set_text(s);
    l
}
pub fn size(l: &Layout) -> (f64, f64) { let (w, h) = l.size(); (w as f64 / pango::SCALE as f64, h as f64 / pango::SCALE as f64) }
pub fn put(cr: &Context, l: &Layout, x: f64, y: f64, c: Rgb) { ink(cr, c); cr.move_to(x, y); pangocairo::functions::show_layout(cr, l); }
pub fn centred(cr: &Context, font: &str, s: &str, cx: f64, cy: f64, px: f64, c: Rgb) { let l = text(cr, font, s, px, 2, Fit::Free); let (w, h) = size(&l); put(cr, &l, cx - w / 2.0, cy - h / 2.0, c); }

/// `On` is a blade that is switched on. `Note` is a message on a blade: a title with `at` lines under it.
/// `Cover` has a picture that is `at` wide. `Month` is the head of a ring: a name between two buttons.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Text, On, Note, Cover, Month, Meter, Key, KeyOn, Row, Sel, Button, Gold, Typing }
#[derive(Clone, PartialEq, Debug)]
pub struct Item { pub kind: Kind, pub icon: String, pub text: String, pub note: String, pub act: Option<Act>, pub at: usize, pub alt: String, pub warn: bool }
impl Item {
    pub fn new(kind: Kind, icon: &str, text: impl Into<String>) -> Self { Item { kind, icon: icon.into(), text: text.into(), note: String::new(), act: None, at: 0, alt: String::new(), warn: false } }
    pub fn note(mut self, s: impl Into<String>) -> Self { self.note = s.into(); self }
    /// What a click would do. It takes the place of the note while the pointer is there.
    pub fn alt(mut self, s: &str) -> Self { self.alt = s.into(); self }
    pub fn act(mut self, a: &str, v: Value) -> Self { self.act = Some((a.into(), v)); self }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape { Pill, Say, Mine }
/// Everything needed to draw one piece. Two equal looks give the same picture, so it is only drawn when this changes.
#[derive(Clone, PartialEq, Debug)]
pub struct Look { pub shape: Shape, pub items: Vec<Item>, pub width: Option<f64>, pub max: f64, pub tail: usize, pub lit: bool, /// By how many degrees small icons are turned, so that they stand upright on a blade that leans.
    pub up: i32 }
/// `over` is how much of its longest line does not fit. With `runs` those lines are left out of the picture, to be moved through it.
pub struct Sprite { pub img: ImageSurface, pub w: f64, pub h: f64, pub k: f64, pub hits: Vec<([f64; 4], usize)>, pub over: f64, pub runs: Vec<Run> }
/// A line that is too long for its blade: all of it as a picture, where its window is, and how much of it does not fit.
pub struct Run { pub img: ImageSurface, pub at: [f64; 4], pub over: f64 }
/// Collects the lines that are too long. With `cut` they are only measured, and drawn with dots at the end.
struct Long { cut: bool, k: f64, over: f64, runs: Vec<Run> }
impl Long {
    /// Puts one line on a blade.
    fn line(&mut self, cr: &Context, font: &str, l: &Layout, (px, b): (f64, i32), (x, y): (f64, f64), c: Rgb) {
        if !l.is_ellipsized() { return put(cr, l, x, y, c); }
        // Whoever wants to read a whole letter opens the message.
        let s: String = l.text().chars().take(240).collect();
        let all = text(cr, font, &s, px, b, if l.text().len() > s.len() { Fit::Cut(1600.0) } else { Fit::Free });
        let ((w, h), wide) = (size(&all), l.width() as f64 / pango::SCALE as f64);
        self.over = self.over.max(w - wide);
        let img = (!self.cut).then(|| ImageSurface::create(Format::ARgb32, (w * self.k).ceil() as i32 + 2, (h * self.k).ceil() as i32).ok()).flatten();
        let Some(img) = img else { return put(cr, l, x, y, c) };
        if let Ok(cr) = Context::new(&img) { cr.scale(self.k, self.k); put(&cr, &text(&cr, font, &s, px, b, Fit::Free), 0.0, 0.0, c); }
        self.runs.push(Run { img, at: [x, y, wide, h], over: w - wide });
    }
}
pub const PAD: f64 = 8.0;
/// Width of the cards beside the calendar.
pub const CARD: f64 = 216.0;

/// The colour of a volume: amber, and redder the nearer it is to the loudest.
pub fn loud(t: &Theme, level: f64) -> Rgb { mix(t.accent, t.alert, ((level - 70.0) / 30.0).clamp(0.0, 1.0)) }
fn w_of(i: &Item, w: f64) -> f64 { (w * i.at.min(100) as f64 / 100.0).round() }
/// The lock on a card that wants a password: a cat's avatar gives it ears, and a wrong password makes it red.
fn latch(cr: &Context, t: &Theme, (x, y): (f64, f64), ears: bool, bad: bool) {
    let c = if bad { t.alert } else { t.accent };
    let _ = cr.save();
    cr.translate(x, y);
    cr.set_line_width(3.2); cr.set_line_cap(cairo::LineCap::Round); cr.set_line_join(cairo::LineJoin::Round);
    cr.new_path(); cr.move_to(-4.6, 2.0); cr.line_to(-4.6, -8.0); cr.arc(0.0, -8.0, 4.6, PI, 2.0 * PI); cr.line_to(4.6, 2.0);
    ink(cr, mix(c, t.ink, 0.45)); let _ = cr.stroke();
    ink(cr, c);
    cr.set_line_width(2.4);
    if ears { for s in [-1.0, 1.0] { cr.new_path(); cr.move_to(s * 12.3, 6.0); cr.line_to(s * 13.4, -7.5); cr.line_to(s * 6.6, 1.0); cr.close_path(); let _ = cr.fill_preserve(); let _ = cr.stroke(); } }
    let _ = cr.save(); cr.translate(-13.5, 0.0); round(cr, 0.0, 0.0, 27.0, 19.0, [8.0; 4]); let _ = cr.fill(); let _ = cr.restore();
    ink(cr, t.on_accent);
    cr.new_path(); cr.arc(0.0, 7.0, 2.6, 0.0, 2.0 * PI); let _ = cr.fill();
    cr.set_line_width(2.4); cr.move_to(0.0, 8.0); cr.line_to(0.0, 12.5); let _ = cr.stroke();
    let _ = cr.restore();
}
/// Lays a piece out and, with `draw`, paints it. Measuring and painting share the code, so they cannot disagree.
fn compose(cr: &Context, look: &Look, t: &Theme, ic: &mut Icons, hover: Option<usize>, sz: (f64, f64), draw: bool, long: &mut Long) -> (f64, f64, Vec<([f64; 4], usize)>) {
    let mut hits = vec![];
    if look.shape == Shape::Pill {
        let keys = look.items.iter().all(|i| matches!(i.kind, Kind::Key | Kind::KeyOn));
        let whole = look.items.len() == 1 && !keys && look.items[0].act.is_some();
        let (on, over) = (look.items[0].kind == Kind::On, hover.is_some() || look.lit);
        if draw {
            round(cr, 0.0, 0.0, sz.0, sz.1, [(sz.1 / 2.0).min(20.0); 4]);
            ink(cr, match (on, whole && over) { (true, false) => t.ink, (true, true) => mix(t.ink, t.raised, 0.15), (false, true) => t.hover, _ => t.raised });
            let _ = cr.fill_preserve();
            ink(cr, if look.lit { t.accent } else { t.line });
            cr.set_line_width(if look.lit { 2.0 } else { 1.0 });
            let _ = cr.stroke();
        }
        if look.items[0].kind == Kind::Note {
            let i = &look.items[0];
            let head = text(cr, &t.font, &i.text, 15.0, 2, Fit::Cut(look.max));
            let body = text(cr, &t.font, &i.note, 14.0, 0, Fit::Wrap(look.max));
            body.set_height(-(i.at.max(1) as i32));
            let ((w, th), (bw, bh)) = (size(&head), if i.note.is_empty() { (0.0, 0.0) } else { size(&body) });
            let h = (th + bh + 13.0).max(36.0);
            if draw {
                icon_or(cr, ic, &i.icon, "bell", 23.0, h / 2.0, 20.0, t.ink);
                let y = (h - th - bh) / 2.0;
                long.line(cr, &t.font, &head, (15.0, 2), (42.0, y), t.ink);
                let c = mix(t.ink, t.mute, 0.6);
                if i.at > 1 { put(cr, &body, 42.0, y + th, c); } else if bh > 0.0 { long.line(cr, &t.font, &body, (14.0, 0), (42.0, y + th), c); }
            }
            hits.push(([0.0, 0.0, 1e4, h], 0));
            return (42.0 + w.max(bw).min(look.max) + 16.0, h, hits);
        }
        if look.items[0].kind == Kind::Cover {
            let i = &look.items[0];
            let (z, line) = (i.at as f64, |s: &str, px: f64, b: i32| { let l = text(cr, &t.font, s, px, b, Fit::Free); if size(&l).0 > look.max { text(cr, &t.font, s, px, b, Fit::Cut(look.max)) } else { l } });
            let (head, body, h) = (line(&i.text, 15.0, 2), line(&i.note, 13.0, 0), z + 8.0);
            let ((w, th), (bw, bh)) = (size(&head), size(&body));
            if draw {
                let _ = cr.save();
                round(cr, 4.0, 4.0, z, z, [(z / 2.0).min(16.0); 4]);
                cr.clip();
                match ic.thumb(&i.icon) {
                    Some(s) => { cr.translate(4.0, 4.0); let k = z / s.width() as f64; cr.scale(k, k); if cr.set_source_surface(s, 0.0, 0.0).is_ok() { let _ = cr.paint(); } }
                    None => { ink(cr, t.hover); let _ = cr.paint(); }
                }
                let _ = cr.restore();
                let y = (h - th - bh) / 2.0;
                long.line(cr, &t.font, &head, (15.0, 2), (z + 15.0, y), t.ink);
                long.line(cr, &t.font, &body, (13.0, 0), (z + 15.0, y + th), mix(t.ink, t.mute, 0.6));
            }
            hits.push(([0.0, 0.0, 1e4, h], 0));
            return (z + 15.0 + w.max(bw).min(look.max) + 18.0, h, hits);
        }
        if look.items[0].kind == Kind::Month {
            // The name of the month between two arrows, or of a sound on a bar that is filled as far as it is loud.
            let (w, bar) = (look.max, look.items[1].act.is_some().then(|| w_of(&look.items[1], look.max)));
            if draw {
                if let Some(full) = bar {
                    let i = &look.items[1];
                    let _ = cr.save();
                    round(cr, 0.0, 0.0, w, 38.0, [19.0; 4]);
                    cr.clip();
                    ink(cr, if i.warn { t.line } else { loud(t, i.at as f64) });
                    cr.rectangle(0.0, 0.0, full, 38.0);
                    let _ = cr.fill();
                    let _ = cr.restore();
                    round(cr, 0.0, 0.0, w, 38.0, [19.0; 4]);
                    ink(cr, t.line);
                    cr.set_line_width(1.0);
                    let _ = cr.stroke();
                }
                for (n, x) in [(0, 20.0), (2, w - 20.0)] {
                    if hover == Some(n) { cr.new_path(); cr.arc(x, 19.0, 14.0, 0.0, 2.0 * PI); ink(cr, t.hover); let _ = cr.fill(); }
                    if bar.is_none() { glyph(cr, &look.items[n].icon[1..], x, 19.0, 18.0, t.ink); }
                }
                // What stands on the filled part is dark, so that it can be read on both.
                if let Some(full) = bar {
                    for (x, len, c) in [(0.0, full, if look.items[1].warn { t.ink } else { t.on_accent }), (full, w - full, t.ink)] {
                        let _ = cr.save();
                        cr.rectangle(x, 0.0, len.max(0.0), 38.0);
                        cr.clip();
                        for (n, x) in [(0, 20.0), (2, w - 20.0)] { glyph(cr, &look.items[n].icon[1..], x, 19.0, 18.0, if hover == Some(n) { t.ink } else { c }); }
                        centred(cr, &t.font, &look.items[1].text, w / 2.0, 19.0, 15.0, c);
                        let _ = cr.restore();
                    }
                } else { centred(cr, &t.font, &look.items[1].text, w / 2.0, 19.0, 15.0, t.ink); }
            }
            for (n, x) in [(0, 0.0), (2, w - 40.0)] { hits.push(([x, 0.0, 40.0, 38.0], n)); }
            if bar.is_some() { hits.push(([40.0, 0.0, w - 80.0, 38.0], 1)); }
            return (w, 38.0, hits);
        }
        let mut x = if keys { 5.0 } else { 11.0 };
        for (n, i) in look.items.iter().enumerate() {
            if keys {
                let on = i.kind == Kind::KeyOn;
                if draw && (on || hover == Some(n)) { round(cr, x, 3.0, 32.0, 30.0, [15.0; 4]); ink(cr, if on { t.ink } else { t.hover }); let _ = cr.fill(); }
                if draw {
                    let _ = cr.save();
                    cr.translate(x + 16.0, 18.0); cr.rotate((look.up as f64).to_radians());
                    icon(cr, ic, &i.icon, 0.0, 0.0, 17.0, if on { t.solid } else { t.ink });
                    let _ = cr.restore();
                }
                hits.push(([x, 0.0, 32.0, 36.0], n));
                x += 33.0;
                continue;
            }
            if n > 0 { x += 13.0; }
            let (main, soft) = if on { (t.solid, mix(t.solid, t.ink, 0.35)) } else { (t.ink, t.mute) };
            if !i.icon.is_empty() { if draw { icon(cr, ic, &i.icon, x + 8.0, 18.0, 16.0, main); } x += 25.0; }
            let mut say = |s: &str, px: f64, b: i32, cut: f64, c: Rgb| { let l = text(cr, &t.font, s, px, b, Fit::Free); let l = if size(&l).0 > cut { text(cr, &t.font, s, px, b, Fit::Cut(cut)) } else { l }; let (w, h) = size(&l); if draw { long.line(cr, &t.font, &l, (px, b), (x, 18.0 - h / 2.0), c); } x += w.min(cut); };
            // A meter is a word and a number. Small drawings of a chip or a gauge only leave people guessing.
            if i.kind == Kind::Meter { say(&format!("{} ", i.note), 13.0, 1, 80.0, soft); say(&i.text, 15.0, 1, 60.0, main); continue }
            say(&i.text, 15.0, 1, look.max.max(130.0), main);
            let note = if over && !i.warn && !i.alt.is_empty() { &i.alt } else { &i.note };
            if !note.is_empty() { say(&format!("  {note}"), 13.0, 0, look.max, if i.warn { t.alert } else { soft }); }
        }
        if whole { hits.push(([0.0, 0.0, 1e4, 36.0], 0)); }
        return (x + if keys { 4.0 } else { 14.0 }, 36.0, hits);
    }
    let mine = look.shape == Shape::Mine;
    if draw {
        let mut r = [19.0; 4];
        // The tip of a speech bubble: the answer points at the avatar, and yours at you, on the other end.
        let tip = if look.tail > 3 { None } else if mine { Some(look.tail ^ 1) } else { Some(look.tail) };
        if let Some(n) = tip { r[n] = 17.0; }
        let (body, edge) = if mine { (t.mine, mix(t.mine, t.ink, 0.2)) } else { (t.raised, t.line) };
        round(cr, 0.0, 0.0, sz.0, sz.1, r);
        ink(cr, body);
        let _ = cr.fill_preserve();
        ink(cr, edge);
        cr.set_line_width(1.0);
        let _ = cr.stroke();
        if let Some(n) = tip {
            let (right, low) = (n == 1 || n == 2, n > 1);
            let _ = cr.save();
            cr.translate(if right { sz.0 } else { 0.0 }, if low { sz.1 } else { 0.0 });
            cr.scale(if right { 1.0 } else { -1.0 }, if low { 1.0 } else { -1.0 });
            let line = || { cr.new_path(); cr.move_to(0.0, -17.0); cr.curve_to(0.0, -8.0, 2.0, -3.0, 6.5, 0.0); cr.curve_to(1.0, 1.2, -4.0, 0.2, -8.0, -2.6); };
            line(); cr.line_to(-13.0, -13.0); cr.close_path(); ink(cr, body); let _ = cr.fill();
            line(); ink(cr, edge); let _ = cr.stroke();
            let _ = cr.restore();
        }
    }
    let room = look.width.unwrap_or(look.max) - 12.0;
    let (mut y, mut wide, mut col) = (6.0, 0.0f64, 0);
    for (n, i) in look.items.iter().enumerate() {
        let on = hover == Some(n);
        match i.kind {
            Kind::Row | Kind::Sel => {
                let sel = i.kind == Kind::Sel;
                let l0 = text(cr, &t.font, &i.note, 13.0, 1, Fit::Free);
                let nw = if i.note.is_empty() { 0.0 } else { size(&l0).0 + 10.0 };
                // A copied picture shows itself. `at` is how many lines the text may have.
                let pic = i.icon.starts_with("clip:");
                let left = if pic { 60.0 } else if i.icon.is_empty() { 10.0 } else { 37.0 };
                let l = text(cr, &t.font, &i.text, 15.0, if sel { 2 } else { 0 }, Fit::Wrap(room - left - 10.0 - nw));
                l.set_height(-(if i.at > 0 { i.at as i32 } else { 2 }));
                let (w, h) = size(&l);
                let rh = (h + if i.at > 1 { 16.0 } else { 8.0 }).max(if pic { 50.0 } else { 38.0 });
                if draw {
                    if sel || on { round(cr, 6.0, y, room, rh, [13.0; 4]); ink(cr, if sel { t.ink } else { t.hover }); let _ = cr.fill(); }
                    let c = if sel { t.solid } else { t.ink };
                    if pic {
                        let _ = cr.save();
                        round(cr, 11.0, y + 5.0, 40.0, 40.0, [9.0; 4]); cr.clip();
                        match ic.thumb(&i.icon) { Some(s) => { cr.translate(11.0, y + 5.0); let k = 40.0 / s.width() as f64; cr.scale(k, k); if cr.set_source_surface(s, 0.0, 0.0).is_ok() { let _ = cr.paint(); } } None => { ink(cr, t.hover); let _ = cr.paint(); } }
                        let _ = cr.restore();
                    } else if !i.icon.is_empty() { icon(cr, ic, &i.icon, 24.5, y + rh / 2.0, 18.0, c); }
                    put(cr, &l, 6.0 + left, y + rh / 2.0 - h / 2.0, c);
                    if nw > 0.0 { let (w, h) = size(&l0); put(cr, &l0, 6.0 + room - 10.0 - w, y + rh / 2.0 - h / 2.0, mix(c, if sel { t.ink } else { t.solid }, 0.3)); }
                }
                hits.push(([6.0, y, room, rh], n));
                wide = wide.max(left + w + nw + 10.0);
                y += rh;
            }
            Kind::Button | Kind::Gold => {
                let last = look.items.get(n + 1).is_none_or(|x| !matches!(x.kind, Kind::Button | Kind::Gold));
                let w = if col == 0 && last { room } else { (room - 6.0) / 2.0 };
                let x = 6.0 + col as f64 * (w + 6.0);
                if draw {
                    round(cr, x, y + 5.0, w, 40.0, [13.0; 4]);
                    let gold = i.kind == Kind::Gold;
                    let base = if gold { t.accent } else { t.hover };
                    ink(cr, if on { mix(base, t.ink, 0.2) } else { base });
                    let _ = cr.fill();
                    let l = text(cr, &t.font, &i.text, 15.0, 2, Fit::Cut(w - 16.0));
                    let (tw, th) = size(&l);
                    put(cr, &l, x + w / 2.0 - tw / 2.0, y + 25.0 - th / 2.0, if gold { t.on_accent } else { t.ink });
                }
                hits.push(([x, y + 5.0, w, 40.0], n));
                col = if col == 0 && !last { 1 } else { 0 };
                if col == 0 { y += 46.0; }
                wide = room;
            }
            Kind::Typing => {
                // The caret is a small amber dot sitting between the letters.
                let (a, b) = i.text.split_at(i.at.min(i.text.len()));
                let l = text(cr, &t.font, &format!("{a}\u{2005}\u{2005}\u{2005}{b}"), 16.0, 0, Fit::Wrap(room - 18.0));
                let (w, h) = size(&l);
                if draw {
                    put(cr, &l, 15.0, y + 5.0, t.ink);
                    let p = l.index_to_pos((a.len() + 3) as i32);
                    let k = pango::SCALE as f64;
                    cr.new_path();
                    cr.arc(15.0 + p.x() as f64 / k + 2.0, y + 5.0 + (p.y() as f64 + p.height() as f64 / 2.0) / k + 1.0, 4.0, 0.0, 2.0 * PI);
                    ink(cr, t.accent);
                    let _ = cr.fill();
                    if i.text.is_empty() { let l = text(cr, &t.font, &i.note, 16.0, 0, Fit::Free); put(cr, &l, 30.0, y + 5.0, mix(t.mine, t.ink, 0.7)); }
                }
                wide = wide.max(w + 18.0);
                y += h + 10.0;
            }
            _ => {
                let (head, top, lock) = (!i.note.is_empty(), y, i.icon.starts_with("@lock"));
                let room = if lock { room - 42.0 } else { room };
                if head {
                    let l = text(cr, &t.font, &i.note, 15.0, 2, Fit::Wrap(room - 18.0));
                    l.set_height(-2);
                    let (w, h) = size(&l);
                    if draw { put(cr, &l, 15.0, y + 5.0, t.ink); }
                    wide = wide.max(w + 18.0);
                    y += h + if i.text.is_empty() { 10.0 } else { 6.0 };
                }
                if !i.text.is_empty() {
                    let l = text(cr, &t.font, &i.text, 15.0, 0, Fit::Wrap(room - 18.0));
                    if head { l.set_height(-6); }
                    let (w, h) = size(&l);
                    if draw { put(cr, &l, 15.0, y + if head { 0.0 } else { 5.0 }, if i.warn { t.alert } else if head { mix(t.ink, t.mute, 0.6) } else { t.ink }); }
                    wide = wide.max(w + 18.0);
                    y += h + if head { 5.0 } else { 10.0 };
                }
                if lock {
                    if draw { latch(cr, t, (room + 24.0, top + 20.0), i.icon == "@lockcat", i.at == 1); }
                    y = y.max(top + 46.0);
                }
                if let Some(_a) = &i.act { hits.push(([6.0, 6.0, room, y - 6.0], n)); }
            }
        }
    }
    (look.width.unwrap_or((wide + 12.0).min(look.max)), y + 6.0, hits)
}

/// `k` is how many bitmap pixels one unit gets. Pieces that will be turned are drawn larger so they stay sharp.
/// With `runs` the lines that do not fit become pictures of their own.
pub fn sprite(look: &Look, t: &Theme, ic: &mut Icons, hover: Option<usize>, k: f64, runs: bool) -> Option<Sprite> {
    let mut long = Long { cut: !runs, k, over: 0.0, runs: vec![] };
    let probe = ImageSurface::create(Format::A8, 1, 1).ok()?;
    let (w, h, hits) = compose(&Context::new(&probe).ok()?, look, t, ic, hover, (0.0, 0.0), false, &mut long);
    let (w, h) = (w.ceil(), h.ceil());
    let img = ImageSurface::create(Format::ARgb32, ((w + 2.0 * PAD) * k).ceil() as i32, ((h + 2.0 * PAD) * k).ceil() as i32).ok()?;
    let cr = Context::new(&img).ok()?;
    cr.scale(k, k);
    cr.translate(PAD, PAD);
    compose(&cr, look, t, ic, hover, (w, h), true, &mut long);
    drop(cr);
    Some(Sprite { img, w, h, k, hits, over: long.over, runs: long.runs })
}

/// How busy a small picture is: the share of neighbouring pixels that differ clearly, in percent. Points where `skip` says so are left out. It gets their distance from the middle.
pub fn busy(d: &[u8], w: usize, h: usize, stride: usize, skip: impl Fn(f64, f64) -> bool) -> f64 {
    let luma = |x: usize, y: usize| { let p = &d[y * stride + x * 4..]; (p[0] as i32 + 5 * p[1] as i32 + 2 * p[2] as i32) >> 3 };
    let (mut n, mut e) = (0, 0);
    let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);
    for y in 0..h.saturating_sub(1) { for x in 0..w.saturating_sub(1) {
        if skip(x as f64 - cx, y as f64 - cy) { continue }
        let l = luma(x, y);
        n += 2;
        e += ((l - luma(x + 1, y)).abs() > 24) as i32 + ((l - luma(x, y + 1)).abs() > 24) as i32;
    } }
    if n == 0 { 0.0 } else { 100.0 * e as f64 / n as f64 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn busy_score() {
        let mut d = vec![40u8; 60 * 60 * 4];
        assert_eq!(busy(&d, 60, 60, 240, |_, _| false), 0.0);
        for y in 25..35 { for x in 25..35 { if x % 2 == 0 { d[(y * 60 + x) * 4..][..4].fill(250) } } }
        assert!(busy(&d, 60, 60, 240, |_, _| false) > 1.0);
        assert_eq!(busy(&d, 60, 60, 240, |x, y| x.hypot(y) < 12.0), 0.0);
        assert_eq!(busy(&[], 0, 0, 0, |_, _| false), 0.0);
    }
    #[test]
    fn every_glyph_draws() {
        for (n, _) in GLYPHS {
            let mut s = ImageSurface::create(Format::ARgb32, 24, 24).unwrap();
            glyph(&Context::new(&s).unwrap(), n, 12.0, 12.0, 24.0, (1.0, 1.0, 1.0));
            let n2 = s.data().unwrap().iter().filter(|b| **b > 0).count();
            assert!(n2 > 30, "{n}: {n2}");
        }
    }
}
