//! What a cat holds or wears while something is going on: a microphone, a camera, headphones. Flat and few details, like the cats.
use crate::{cat::Kind, paint::{ink, mix, round, Rgb, Theme}};
use cairo::Context;
use std::f64::consts::PI;

/// In the order of `Pose::props`: programs listen, programs watch, music plays.
pub const MIC: usize = 0; pub const CAMERA: usize = 1; pub const PHONES: usize = 2;

/// Where a cat wears things, for one that faces left and from the middle of the dot: the middle of the head, how far it is turned,
/// how far from it the headphones and the camera sit, and how large they are.
struct Fit { head: (f64, f64), turn: f64, side: f64, top: f64, size: f64 }
fn fit(kind: Kind) -> Fit {
    match kind {
        Kind::Soft => Fit { head: (-20.0, 2.0), turn: -0.62, side: 18.5, top: 19.5, size: 0.9 },
        Kind::Curled => Fit { head: (-14.5, -3.0), turn: 0.0, side: 11.0, top: 9.5, size: 0.62 },
        _ => Fit { head: (0.0, 0.0), turn: 0.0, side: 25.5, top: 26.5, size: 1.0 },
    }
}
/// Whether something it wears covers a point, for a cat that faces left.
pub fn covers(x: f64, y: f64, kind: Kind, on: [bool; 3]) -> bool {
    let f = fit(kind);
    let (s, c) = f.turn.sin_cos();
    let near = |p: (f64, f64), r: f64| (x - p.0).hypot(y - p.1) < r;
    on[CAMERA] && near((f.head.0 + f.top * s, f.head.1 - f.top * c), 13.5 * f.size) || on[PHONES] && near(f.head, f.side + 7.5 * f.size)
}
/// The end of a tail, which holds the microphone: where it is, how far the microphone leans from upright, how large it is, and how long its handle.
pub struct Grip { pub at: (f64, f64), pub lean: f64, pub size: f64, pub long: f64 }
impl Grip { pub fn covers(&self, x: f64, y: f64) -> bool { let r = (self.long - 5.5) * self.size; (x - self.at.0 - self.lean.sin() * r).hypot(y - self.at.1 + self.lean.cos() * r) < (self.long + 3.5) * self.size } }

fn metal(t: &Theme) -> Rgb { mix(t.ink, (0.52, 0.56, 0.66), 0.5) }
fn dark(t: &Theme) -> Rgb { mix(t.solid, (0.0, 0.0, 0.0), 0.2) }
/// One dark line around each thing, so that it stands out from light and dark fur and from any wallpaper.
fn shape(cr: &Context, t: &Theme, c: Rgb) { ink(cr, dark(t)); cr.set_line_width(2.0); let _ = cr.stroke_preserve(); ink(cr, c); let _ = cr.fill(); }
fn disc(cr: &Context, x: f64, y: f64, r: f64) { cr.new_path(); cr.arc(x, y, r, 0.0, 2.0 * PI); }

/// Drawn before the tail, which then lies over the handle and holds it. `on` says how far it is out, from 0 to 1 and for a moment a little beyond.
pub fn mic(cr: &Context, t: &Theme, g: &Grip, on: f64) {
    if on < 0.03 { return; }
    let _ = cr.save();
    cr.translate(g.at.0, g.at.1); cr.rotate(g.lean); cr.scale(g.size * on, g.size * on);
    cr.new_path(); cr.move_to(-3.4, 3.5 - g.long); cr.line_to(3.4, 3.5 - g.long); cr.line_to(2.3, 7.0); cr.line_to(-2.3, 7.0); cr.close_path(); shape(cr, t, t.accent);
    disc(cr, 0.0, -g.long, 6.4); shape(cr, t, metal(t));
    disc(cr, -2.0, -2.0 - g.long, 1.6); ink(cr, t.ink); let _ = cr.fill();
    let _ = cr.restore();
}
/// The headphones or the camera, on the head of a cat that faces left.
pub fn worn(cr: &Context, t: &Theme, kind: Kind, on: [f64; 3]) {
    let f = fit(kind);
    let _ = cr.save();
    cr.translate(f.head.0, f.head.1); cr.rotate(f.turn);
    if on[PHONES] > 0.03 {
        let _ = cr.save();
        cr.scale(1.0, on[PHONES]);
        for (c, w) in [(dark(t), 5.4), (metal(t), 3.4)] { ink(cr, c); cr.set_line_width(w * f.size); cr.new_path(); cr.arc(0.0, 0.0, f.side + 1.0, PI, 2.0 * PI); let _ = cr.stroke(); }
        for s in [-1.0, 1.0] { let (w, h) = (8.0 * f.size, 15.0 * f.size); cr.new_path(); round(cr, s * f.side - w / 2.0, -h / 2.0, w, h, [w / 2.0; 4]); shape(cr, t, t.accent); }
        let _ = cr.restore();
    }
    if on[CAMERA] > 0.03 {
        cr.translate(0.0, -f.top); cr.scale(f.size * on[CAMERA], f.size * on[CAMERA]);
        cr.new_path(); round(cr, -4.5, -8.0, 9.0, 5.0, [2.0; 4]); shape(cr, t, metal(t));
        round(cr, -10.0, -6.0, 20.0, 12.5, [3.5; 4]); shape(cr, t, metal(t));
        for (x, y, r, c) in [(0.0, 0.4, 4.6, dark(t)), (-1.3, -0.9, 1.4, t.ink), (7.2, -3.0, 1.5, t.alert)] { disc(cr, x, y, r); ink(cr, c); let _ = cr.fill(); }
    }
    let _ = cr.restore();
}
