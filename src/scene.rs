//! A wallpaper for an avatar, drawn by code: no picture file, and sharp on every monitor. The scene itself stands still. Clouds and grass are
//! small pictures on top of it, which a slow wind moves.
use crate::paint::Rgb;
use cairo::{Context, LinearGradient};
use std::f64::consts::PI;

/// The colours of sui that go with it, for the avatars that have a scene.
pub fn colors(face: &str) -> Option<[(&'static str, &'static str); 11]> {
    (face == "soft_cat").then_some([("solid", "#261c2b"), ("raised", "#35283c"), ("hover", "#4d3c56"), ("line", "#6f5a7a"), ("ink", "#f8e8ee"), ("mute", "#c6adbd"),
        ("accent", "#f6b1c3"), ("on_accent", "#2b1a2c"), ("alert", "#ff8468"), ("good", "#8ccf9f"), ("mine", "#6b3f5c")])
}
/// The edge of the window in front, and of the others, as Hyprland writes colours.
pub fn edges(c: &serde_json::Value) -> Option<[&'static str; 2]> { (c["avatar_theme"] == true && c["face"] == "soft_cat").then_some(["rgba(f6b1c3cc)", "rgba(6f5a7a66)"]) }
fn hex(c: u32) -> Rgb { ((c >> 16) as f64 / 255.0, (c >> 8 & 255) as f64 / 255.0, (c & 255) as f64 / 255.0) }
fn fill(cr: &Context, c: u32, a: f64) { let c = hex(c); cr.set_source_rgba(c.0, c.1, c.2, a); let _ = cr.fill(); }
trait Quad { fn quad(&self, x1: f64, y1: f64, x: f64, y: f64); }
impl Quad for Context {
    /// A curve with one handle.
    fn quad(&self, x1: f64, y1: f64, x: f64, y: f64) { let (x0, y0) = self.current_point().unwrap_or((x, y)); let f = |a: f64, b: f64| a + (b - a) * 2.0 / 3.0; self.curve_to(f(x0, x1), f(y0, y1), f(x, x1), f(y, y1), x, y); }
}
fn round(cr: &Context, x: f64, y: f64, r: f64) { cr.new_path(); cr.arc(x, y, r, 0.0, 2.0 * PI); }

/// Where the large avatar belongs in its scene: its middle, and how large one unit of it is. The scene is drawn around this place.
pub fn place(face: &str, w: f64, h: f64) -> Option<(f64, f64, f64)> {
    let z = crate::wall::size(face, w, h);
    // The numbers under the cat end 42 units below its middle, and stand on the hill.
    (face == "soft_cat").then(|| ((w * 0.67).min(w - 56.0 * z).max(w / 2.0), h * 0.81 - 42.0 * z, z))
}
/// Draws the scene of an avatar, `w` by `h` large, without what moves. False when it has none yet.
pub fn draw(cr: &Context, face: &str, w: f64, h: f64) -> bool { if face == "soft_cat" { dusk(cr, w, h); true } else { false } }

/// Soft: dusk over hills that look like cushions, in the plum of its fur.
fn dusk(cr: &Context, w: f64, h: f64) {
    let u = w.min(h) / 100.0;
    let Some((cx, cy, z)) = place("soft_cat", w, h) else { return };
    let ground = cy + 42.0 * z;
    let sky = LinearGradient::new(0.0, 0.0, 0.0, h * 0.8);
    for (at, c) in [(0.0, 0x4a3a66), (0.38, 0x8a5c86), (0.7, 0xd98c9c), (1.0, 0xf7c3a6)] { let c = hex(c); sky.add_color_stop_rgb(at, c.0, c.1, c.2); }
    let _ = cr.set_source(&sky); let _ = cr.paint();
    // A few stars, high up. The same ones every time.
    let mut n = 7u32;
    let mut next = || { n = n.wrapping_mul(1_103_515_245).wrapping_add(12345); (n >> 16 & 0x7fff) as f64 / 32768.0 };
    for _ in 0..24 { let (x, y, r) = (next() * w, next().powf(1.3) * h * 0.2, 0.12 + 0.16 * next()); round(cr, x, y, r * u); fill(cr, 0xffeedd, 0.8 - 2.6 * y / h); }
    // The low sun, with two soft rings around it.
    let (sx, sy) = (w * 0.30, h * 0.55);
    for (r, a) in [(25.0, 0.10), (18.5, 0.16), (12.5, 1.0)] { round(cr, sx, sy, r * u); fill(cr, 0xffe3c2, a); }
    // Cushions, from the far ones to the near ones: the middle, half the width, the top, the colour of the top and of the bottom.
    for (at, half, top, light, dark) in [
        (0.06, 0.34, 0.640, 0xc27d97, 0xa9698c), (0.56, 0.40, 0.655, 0xb97693, 0xa06388), (1.02, 0.33, 0.625, 0xc27d97, 0xa9698c),
        (0.30, 0.42, 0.735, 0x94587f, 0x7c4a74), (0.84, 0.40, 0.715, 0x8d547c, 0x754670),
        (0.02, 0.50, 0.800, 0x694068, 0x54345a), (cx / w, 0.60, (ground - 2.6 * z) / h, 0x6a4169, 0x452b4d),
    ] {
        let (x, r, y) = (at * w, half * w, top * h);
        let g = LinearGradient::new(0.0, y, 0.0, y + 0.22 * h);
        for (at, c) in [(0.0, light), (1.0, dark)] { let c = hex(c); g.add_color_stop_rgb(at, c.0, c.1, c.2); }
        let tall = (0.36 * r).min(0.2 * h);
        cr.new_path();
        cr.move_to(x - r, h); cr.line_to(x - r, y + tall);
        cr.curve_to(x - r, y + 0.25 * tall, x - 0.55 * r, y, x, y); cr.curve_to(x + 0.55 * r, y, x + r, y + 0.25 * tall, x + r, y + tall);
        cr.line_to(x + r, h); cr.close_path();
        let _ = cr.set_source(&g); let _ = cr.fill();
        // A sewn seam along the edge of the near ones.
        if light == 0x694068 || light == 0x6a4169 {
            let (r, y) = (r - 2.4 * u, y + 2.4 * u);
            cr.new_path(); cr.move_to(x - r, y + tall); cr.curve_to(x - r, y + 0.25 * tall, x - 0.55 * r, y, x, y); cr.curve_to(x + 0.55 * r, y, x + r, y + 0.25 * tall, x + r, y + tall);
            cr.set_line_cap(cairo::LineCap::Round); cr.set_line_width(0.28 * u); cr.set_dash(&[1.5 * u, 1.3 * u], 0.0);
            let c = hex(0xe9b4c4); cr.set_source_rgba(c.0, c.1, c.2, 0.30); let _ = cr.stroke(); cr.set_dash(&[], 0.0);
        }
    }
    // The cushion gives way where the cat lies, and the low sun throws a shadow to the other side.
    // Two soft pools: a tight one at the foot of the numbers, and a wide, thin one that drifts away from the sun.
    for (x, y, rx, ry, a) in [(15.0, 4.6, 62.0, 8.2, 0.44), (1.0, 0.5, 42.0, 2.3, 0.5)] {
        let _ = cr.save(); cr.translate(cx + x * z, ground + y * z); cr.scale(rx * z, ry * z);
        let g = cairo::RadialGradient::new(0.0, 0.0, 0.0, 0.0, 0.0, 1.0);
        // The fall of a bell curve, which has no visible edge.
        for n in 0..=8 { let r = n as f64 / 8.0; g.add_color_stop_rgba(r, 0.13, 0.07, 0.16, a * ((-3.2 * r * r).exp() - 0.04).max(0.0)); }
        let _ = cr.set_source(&g); round(cr, 0.0, 0.0, 1.0); let _ = cr.fill(); let _ = cr.restore();
    }
}

/// The wind in a scene: how far it has carried the clouds, as a part of the width, how long it has been swaying the grass, and how strong it is, from 0 to 1.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Wind { pub far: f64, pub t: f64, pub force: f64 }
/// How far the clouds come in a second. The fastest one needs about five minutes for the whole width.
const DRIFT: f64 = 0.0035;
impl Wind {
    /// Goes on for `dt` seconds. It rises and dies down slowly. Returns false once it is still.
    pub fn blow(&mut self, dt: f64, on: bool) -> bool {
        self.force = (self.force + if on { dt } else { -dt } / 3.0).clamp(0.0, 1.0);
        self.far += DRIFT * dt * self.force;
        self.t += dt;
        on || self.force > 0.0
    }
}
/// Clouds: where, how large, how solid, and how fast.
const CLOUDS: [(f64, f64, f64, f64, f64); 3] = [(0.62, 0.27, 1.0, 0.50, 1.0), (0.13, 0.36, 0.72, 0.42, 0.75), (0.88, 0.45, 0.62, 0.38, 0.6)];
/// Tufts of grass beside the avatar: from its middle and from the ground, and how large.
const GRASS: [(f64, f64, f64); 3] = [(-60.0, 3.0, 1.0), (57.0, 5.0, 0.8), (-78.0, 9.0, 0.7)];
/// Whether one of them keeps its shape and only changes its place.
pub fn stiff(n: usize) -> bool { n < CLOUDS.len() }
/// How many things in a scene move on their own.
pub fn bits(face: &str) -> usize { if face == "soft_cat" { CLOUDS.len() + GRASS.len() } else { 0 } }
/// Everything needed to draw one of them: its place, its size, and for a cloud how solid it is, for grass how far it bends.
fn bit(face: &str, n: usize, (w, h): (f64, f64), wind: Wind) -> Option<(bool, f64, f64, f64, f64)> {
    let u = w.min(h) / 100.0;
    // A cloud that leaves on the right comes back on the left, both out of sight.
    if let Some((x, y, s, a, fast)) = CLOUDS.get(n) { return Some((true, ((x + 0.2 + wind.far * fast).rem_euclid(1.4) - 0.2) * w, y * h, s * u, *a)); }
    let (x, y, s) = GRASS.get(n - CLOUDS.len())?;
    let (cx, cy, z) = place(face, w, h)?;
    // The wind comes from the left, so each tuft bends a little later than the one before. Two slow waves that never quite meet, so it does not look like a clock.
    let q = wind.t - 0.9 * (x + 78.0) / 135.0;
    let bend = wind.force * (0.34 + 0.24 * (q * 2.0 * PI / 6.5).sin() + 0.14 * (q * 2.0 * PI / 10.7).sin());
    Some((false, cx + x * z, cy + (42.0 + y) * z, s * z, bend))
}
/// The part of the scene that one of them needs, in whole units: left, top, width, height. The size never changes, only the place. The last number is how much further right it is, less than one unit.
pub fn room(face: &str, n: usize, size: (f64, f64), wind: Wind) -> Option<([i32; 4], f64)> {
    let (cloud, x, y, s, _) = bit(face, n, size, wind)?;
    let (l, up, wide, tall) = if cloud { (12.5, 6.5, 28.0, 6.5) } else { (8.0, 14.5, 24.0, 15.0) };
    let left = x - l * s;
    Some(([left.floor() as i32 - 1, (y - up * s).floor() as i32 - 1, (wide * s).ceil() as i32 + 3, (tall * s).ceil() as i32 + 3], left - left.floor()))
}
/// Draws one of them in the units of the scene.
pub fn draw_bit(cr: &Context, face: &str, n: usize, size: (f64, f64), wind: Wind) {
    let Some((cloud, x, y, s, a)) = bit(face, n, size, wind) else { return };
    if cloud {
        // A flat bottom with round tops.
        cr.new_path();
        for (dx, r) in [(-9.0, 3.0), (-4.0, 5.0), (2.5, 6.4), (8.5, 4.0), (12.5, 2.4)] { cr.new_sub_path(); cr.arc(x + dx * s, y, r * s, PI, 2.0 * PI); cr.close_path(); }
        return fill(cr, 0xffd9d2, a);
    }
    for (lean, tall) in [(-5.0, 9.0), (-1.5, 14.0), (2.5, 11.5), (6.0, 7.5)] {
        // The tip goes furthest and sinks a little, the foot stays.
        let (x, by, low) = (x + lean * 0.35 * s, 0.62 * a * tall * s, 0.16 * a * tall * s);
        cr.new_path(); cr.move_to(x - 0.9 * s, y); cr.quad(x - 0.5 * s + 0.3 * by, y - tall * 0.6 * s, x + lean * s + by, y - tall * s + low); cr.quad(x + 1.1 * s + 0.25 * by, y - tall * 0.5 * s, x + 0.9 * s, y); cr.close_path();
        fill(cr, 0xb9819f, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// `SUI_SHEET=dir cargo test scene` saves the pictures to look at.
    #[test]
    fn fills_every_shape_of_monitor() {
        for (w, h) in [(1920, 1080), (1080, 1920), (3440, 1440)] {
            let mut s = cairo::ImageSurface::create(cairo::Format::ARgb32, w, h).unwrap();
            assert!(draw(&Context::new(&s).unwrap(), "soft_cat", w as f64, h as f64));
            if let Some(d) = std::env::var_os("SUI_SHEET") { s.write_to_png(&mut std::fs::File::create(std::path::Path::new(&d).join(format!("scene-{w}.png"))).unwrap()).unwrap(); }
            assert!(s.data().unwrap().chunks(4).all(|p| p[3] == 255), "{w}x{h} has holes");
        }
        // Nothing that moves is ever cut off, wherever it is.
        for (size, n) in [(1920.0, 1080.0), (1080.0, 1920.0), (3440.0, 1440.0)].into_iter().flat_map(|s| (0..bits("soft_cat")).map(move |n| (s, n))) { for k in 0..60 {
            let wind = Wind { far: k as f64 * 0.11, t: k as f64 * 0.7, force: 1.0 };
            let ([x, y, w, h], _) = room("soft_cat", n, size, wind).unwrap();
            let mut s = cairo::ImageSurface::create(cairo::Format::ARgb32, w, h).unwrap();
            { let cr = Context::new(&s).unwrap(); cr.translate(-x as f64, -y as f64); draw_bit(&cr, "soft_cat", n, size, wind); }
            let (row, d) = (s.stride() as usize, s.data().unwrap());
            let hit = |x: i32, y: i32| d[y as usize * row + x as usize * 4 + 3] > 0;
            assert!((0..w).any(|x| (0..h).any(|y| hit(x, y))), "{n} is empty at {k}");
            assert!((0..h).all(|y| !hit(0, y) && !hit(w - 1, y)) && (0..w).all(|x| !hit(x, 0)), "{n} is cut off at {k} on {size:?}");
        } }
        // It rises slowly, dies down again, and then the grass stands as before.
        let mut wind = Wind::default();
        for _ in 0..100 { assert!(wind.blow(0.1, true)); }
        assert!(wind.force == 1.0 && wind.far > 0.02 && wind.far < 0.035);
        assert!((0..100).any(|_| !wind.blow(0.1, false)) && bit("soft_cat", 4, (1920.0, 1080.0), wind).unwrap().4 == 0.0);
        for (_, c) in colors("soft_cat").unwrap() { assert!(crate::config::color(c).is_some()); }
        for (f, _) in crate::config::FACES { assert_eq!(colors(f).is_some(), f == "soft_cat"); }
    }
}
