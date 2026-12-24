//! The cat avatars. Light or black: the dot with ears and a tail. Curled up: a cat that is the dot, with its tail over its back.
//! Soft: a plush one that lies on its side and gives way when it moves. Nothing more: at 52 pixels every further detail makes it worse.
//! Drawn from the theme colours, relative to the middle of the dot.
use crate::paint::{ink, mix, Rgb, Theme};
use cairo::{Context, LineCap, LineJoin, LinearGradient};
use std::f64::consts::PI;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Light, Black, Curled, Soft }
impl Kind {
    pub fn of(face: &str) -> Option<Self> { Some(match face { "cat" => Kind::Light, "black_cat" => Kind::Black, "curled_cat" => Kind::Curled, "soft_cat" => Kind::Soft, _ => return None }) }
    /// Where the time goes, from the middle of the dot. The soft cat carries it on its side, away from the head.
    pub fn text(self, side: f64) -> f64 { if self == Kind::Soft { -14.0 * left(side) } else { 0.0 } }
}
/// 1 when the cat faces right, -1 when it faces left: always toward the screen.
fn left(side: f64) -> f64 { if side > 0.0 { 1.0 } else { -1.0 } }

/// How it looks right now. `side` is where the tail goes: 1 for right, -1 for left. `sway` moves the tail, first its lower bend and then its tip, and twitches the ears.
pub struct Pose { pub r: f64, pub side: f64, pub sway: [f64; 2], pub eyes: [[f64; 4]; 2], pub open: f64, pub happy: bool, pub iris: Rgb, pub kind: Kind }

const EAR: [(f64, f64); 3] = [(-22.3, -7.0), (-19.0, -29.5), (-7.0, -22.0)];
/// The tail as an S: two curves that meet halfway up, as start, two points that pull, middle, two that pull, tip.
/// It moves like something soft: the lower bend goes first and the tip comes after it.
fn tail(side: f64, sway: [f64; 2]) -> [(f64, f64); 7] {
    let [a, b] = sway.map(|v| v.clamp(-1.0, 1.0));
    [(12.0, 20.0), (27.0, 33.0), (49.0 + 2.0 * a, 27.0), (40.0 + 3.5 * a, 8.0), (35.0 + 4.5 * a, -2.5), (33.0 + 2.0 * a + 3.0 * b, -15.0), (41.5 + 6.0 * b, -20.0 + 3.5 * b)].map(|(x, y)| (x * side, y))
}
/// Whether the ears or the resting tail cover a point, so the dot does not take its own fur for something it hides.
pub fn covers(x: f64, y: f64, side: f64, kind: Kind) -> bool {
    if kind == Kind::Soft { let x = -x * left(side); return (-50.0..36.0).contains(&x) && (-34.0..25.0).contains(&y); }
    let q = tail(side, [0.0; 2]);
    let near = |p: &[(f64, f64)], a: f64| {
        let (b, mut at) = (1.0 - a, (0.0, 0.0));
        for (k, q) in [b * b * b, 3.0 * a * b * b, 3.0 * a * a * b, a * a * a].iter().zip(p) { at.0 += k * q.0; at.1 += k * q.1; }
        (at.0 - x).hypot(at.1 - y) < 7.5
    };
    y < -8.0 && x.abs() < 29.0 || (0..=10).any(|i| near(&q[..4], i as f64 / 10.0) || near(&q[3..], i as f64 / 10.0))
}
/// The colours of the fur, of the text on it, and of the eyes.
pub fn fur(t: &Theme, kind: Kind) -> (Rgb, Rgb, Rgb) { match kind { Kind::Light => (t.ink, t.solid, t.solid), Kind::Soft => (mix(t.solid, (0.50, 0.32, 0.50), 0.42), t.ink, (0.92, 0.93, 0.47)), _ => (t.solid, t.ink, t.accent) } }

/// Where the head of a lying cat is, from the middle of the dot: on the side facing the screen, like the tail of the others.
fn head(p: &Pose) -> (f64, f64) { let s = left(p.side); match p.kind { Kind::Curled => (14.5 * s, 0.0), Kind::Soft => (20.0 * s, 2.0), _ => (0.0, 0.0) } }
/// How far the head of the soft cat lies on its side.
const TILT: f64 = 0.62;
/// The soft cat, lying with its head on the left. All of it is round, and it goes flat and wide like a cushion when it moves.
fn soft(cr: &Context, sway: [f64; 2], line: Rgb, fur: Rgb) {
    let [a, b] = sway.map(|v| v.clamp(-1.0, 1.0));
    let _ = cr.save();
    cr.translate(0.0, 20.0); cr.scale(1.0 + 0.05 * a, 1.0 - 0.09 * a); cr.translate(0.0, -20.0);
    // Round above and fuller below, the way something heavy and soft rests on the ground.
    let blob = |x: f64, y: f64, w: f64, h: f64| {
        cr.new_path(); cr.move_to(x - w, y + 0.2 * h);
        cr.curve_to(x - w, y - 0.6 * h, x - 0.6 * w, y - h, x, y - h); cr.curve_to(x + 0.6 * w, y - h, x + w, y - 0.6 * h, x + w, y + 0.2 * h);
        cr.curve_to(x + w, y + 0.8 * h, x + 0.7 * w, y + h, x, y + h); cr.curve_to(x - 0.7 * w, y + h, x - w, y + 0.8 * h, x - w, y + 0.2 * h);
        cr.close_path();
    };
    let (body, head) = (|| blob(10.5, 4.5, 21.5, 16.0), || blob(-20.0, 2.0, 18.5, 18.5));
    let light = LinearGradient::new(0.0, -22.0, 0.0, 22.0);
    for (at, c) in [(0.0, mix(fur, (1.0, 0.9, 1.0), 0.10)), (0.55, fur), (1.0, mix(fur, (0.0, 0.0, 0.0), 0.16))] { light.add_color_stop_rgb(at, c.0, c.1, c.2); }
    for w in [2.0f64, 0.0] {
        if w > 0.0 { ink(cr, line) } else { let _ = cr.set_source(&light); }
        // The fur covers the inside later, so the first round only draws the lines.
        let grow = |more: f64| { if w == 0.0 { let _ = cr.fill_preserve(); } cr.set_line_width(more); if more > 0.0 { let _ = cr.stroke(); } };
        cr.new_path(); cr.move_to(23.0, 8.0); cr.curve_to(32.0, 0.0, 18.0 + 3.0 * a, -12.0, 24.5 + 4.0 * b, -23.0 + b);
        cr.set_line_width(8.0 + w); let _ = cr.stroke();
        body(); grow(w);
        let _ = cr.save(); cr.translate(-20.0, 2.0); cr.rotate(-TILT);
        for s in [-1.0, 1.0] { cr.new_path(); cr.move_to(s * 16.5, -6.0); cr.curve_to(s * 17.0, -11.0, s * 16.5 + b, -17.0, s * 14.5 + b, -21.0); cr.curve_to(s * 11.0, -20.0, s * 8.0, -18.5, s * 5.5, -15.5); cr.close_path(); grow(4.0 + w); }
        let _ = cr.restore();
        head(); grow(w);
    }
    // One soft fold where the head lies against the body.
    let _ = cr.save(); body(); cr.clip(); head(); ink(cr, mix(fur, (0.0, 0.0, 0.0), 0.4)); cr.set_line_width(1.4); let _ = cr.stroke(); let _ = cr.restore();
    let _ = cr.restore();
}
/// The curled-up cat, lying with its head on the left. The desktop shows between its back and its tail.
fn curled(cr: &Context, sway: [f64; 2]) {
    let [a, b] = sway.map(|v| v.clamp(-1.0, 1.0));
    let w = cr.line_width();
    // The tail goes over the back, and its tip lifts a little.
    cr.new_path();
    for i in 0..=24 { let u = i as f64 / 24.0; let (at, r) = (-0.55 - u * (1.5 - 0.2 * a), 22.0 + u * u * (3.0 + 2.0 * b)); cr.line_to(at.cos() * r, at.sin() * r); }
    cr.set_line_width(5.0 + w);
    let _ = cr.stroke();
    // The body: around the circle from the tail to the head, two ears, and down behind the head to the back.
    cr.new_path();
    cr.arc(0.0, 0.0, 24.5, -0.55, PI + 0.2);
    cr.line_to(-20.5 + a, -14.5); cr.line_to(-16.5, -8.8);
    cr.line_to(-10.5, -8.8); cr.line_to(-6.5 + a, -14.5);
    cr.curve_to(-3.5, -9.0, -3.5, -2.5, 1.0, -2.5); cr.curve_to(6.0, -2.5, 7.5, -12.0, 20.9, -12.8);
    cr.close_path();
    cr.set_line_width(w);
    let _ = cr.fill_preserve();
    let _ = cr.stroke();
}

/// Everything but the eyes: one flat shape with a thin line around it. It only changes while the tail moves, so a resting cat keeps a picture of it.
pub fn coat(cr: &Context, t: &Theme, p: &Pose) {
    let (k, fur) = (p.r / 26.0, fur(t, p.kind).0);
    let _ = cr.save();
    cr.scale(k, k);
    cr.set_line_cap(LineCap::Round);
    cr.set_line_join(LineJoin::Round);
    if p.kind == Kind::Soft && k > 0.5 { cr.scale(-left(p.side), 1.0); soft(cr, p.sway, mix(fur, t.line, 0.6), fur); let _ = cr.restore(); return; }
    let q = tail(p.side, p.sway);
    // Everything once a little larger in the colour of the line, then the fur over it. That leaves one line around the whole cat.
    for (c, w) in [(mix(fur, t.line, 0.6), 2.0), (fur, 0.0)] {
        ink(cr, c);
        if p.kind == Kind::Curled { let _ = cr.save(); cr.scale(-left(p.side), 1.0); cr.set_line_width(2.0 + w); curled(cr, p.sway); let _ = cr.restore(); continue }
        if k > 0.5 {
            cr.new_path(); cr.move_to(q[0].0, q[0].1); for c in q[1..].chunks(3) { cr.curve_to(c[0].0, c[0].1, c[1].0, c[1].1, c[2].0, c[2].1); }
            cr.set_line_width(6.5 + w); let _ = cr.stroke();
        }
        cr.set_line_width(5.0 + w);
        for s in [-1.0, 1.0] {
            cr.new_path();
            for (i, (x, y)) in EAR.iter().enumerate() { cr.line_to(s * x + if i == 1 { p.sway[0] * 2.0 } else { 0.0 }, *y); }
            cr.close_path();
            let _ = cr.fill_preserve(); let _ = cr.stroke();
        }
        cr.new_path(); cr.arc(0.0, 0.0, 25.5 + w / 2.0, 0.0, 2.0 * PI); let _ = cr.fill();
    }
    let _ = cr.restore();
}

/// Two plain dots, like every other face. They turn into two bows when it is happy.
pub fn eyes(cr: &Context, p: &Pose) {
    if p.r <= 13.0 { return; }
    ink(cr, p.iris);
    cr.set_line_cap(LineCap::Round);
    let ([[ax, ay, ..], [bx, by, ..]], (hx, hy)) = (p.eyes, head(p));
    let _ = cr.save();
    // Turned around the point between the eyes, so that looking somewhere stays looking there.
    cr.translate(hx + (ax + bx) / 2.0, hy + (ay + by) / 2.0);
    if p.kind == Kind::Soft { cr.rotate(TILT * left(p.side)); }
    for [x, _, w, h] in p.eyes {
        let (x, y) = (x - (ax + bx) / 2.0, 0.0);
        cr.new_path();
        if p.happy { cr.set_line_width(w * 0.28); cr.arc(x, y + w * 0.3, w * 0.5, 1.1 * PI, 1.9 * PI); let _ = cr.stroke(); continue }
        let _ = cr.save(); cr.translate(x, y); cr.scale(w / 2.0, (h * p.open / 2.0).max(0.6));
        cr.arc(0.0, 0.0, 1.0, 0.0, 2.0 * PI); let _ = cr.fill(); let _ = cr.restore();
    }
    let _ = cr.restore();
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairo::{Format, ImageSurface};
    fn draw(cr: &Context, t: &Theme, p: &Pose) { coat(cr, t, p); eyes(cr, p); }
    #[test]
    fn stays_in_its_box() {
        let t = Theme::read(&crate::config::defaults(), 1);
        let pose = |side: f64, sway: [f64; 2], happy: bool, kind: Kind| Pose { r: 26.0, side, sway, open: 1.0, happy, eyes: match kind { Kind::Curled => [[-4.3, -2.0, 4.8, 5.2], [4.3, -2.0, 4.8, 5.2]], Kind::Soft => [[-8.0, 0.0, 8.0, 9.6], [8.0, 0.0, 8.0, 9.6]], _ => [[-9.0, -6.5, 8.5, 9.5], [9.0, -6.5, 8.5, 9.5]] }, iris: fur(&t, kind).2, kind };
        for kind in [Kind::Black, Kind::Curled, Kind::Soft] { for side in [-1.0, 1.0] { for sway in [[0.0, 0.0], [1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]] {
            let mut s = ImageSurface::create(Format::ARgb32, 200, 200).unwrap();
            { let cr = Context::new(&s).unwrap(); cr.translate(100.0, 100.0); draw(&cr, &t, &pose(side, sway, false, kind)); }
            let (w, d) = (s.stride() as usize, s.data().unwrap());
            for y in 0..200usize { for x in 0..200usize { if d[y * w + x * 4 + 3] > 8 {
                let (dx, dy) = (x as f64 + 0.5 - 100.0, y as f64 + 0.5 - 100.0);
                assert!(dx.abs() < 52.0 && dy.abs() < 36.0, "paints at {dx} {dy}");
                if sway == [0.0; 2] { assert!(dx.hypot(dy) < 29.0 || covers(dx, dy, side, kind), "does not know its fur at {dx} {dy}"); }
            } } }
        } } }
        let Some(to) = std::env::var_os("SUI_PICTURE") else { return };
        let s = ImageSurface::create(Format::ARgb32, 1500, 330).unwrap();
        let cr = Context::new(&s).unwrap(); cr.set_source_rgb(0.45, 0.5, 0.56); let _ = cr.paint();
        for (i, p) in [pose(-1.0, [0.0; 2], false, Kind::Curled), pose(-1.0, [0.0; 2], false, Kind::Soft), pose(-1.0, [0.9, 0.7], true, Kind::Soft), pose(1.0, [0.0; 2], false, Kind::Soft)].iter().enumerate() {
            for (z, x, y) in [(4.0, 220.0 + 330.0 * i as f64, 165.0), (1.0, 1430.0, 45.0 + 80.0 * i as f64)] {
                let _ = cr.save(); cr.translate(x, y); cr.scale(z, z); draw(&cr, &t, p);
                crate::paint::centred(&cr, &t.font, "23:45", p.kind.text(p.side), if p.kind == Kind::Soft { 6.0 } else { 11.0 }, if p.kind == Kind::Soft { 11.4 } else { 12.0 }, fur(&t, p.kind).1); let _ = cr.restore();
            }
        }
        s.write_to_png(&mut std::fs::File::create(to).unwrap()).unwrap();
    }
}
