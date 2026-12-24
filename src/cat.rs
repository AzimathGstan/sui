//! The cat avatars. Light or black: the dot with ears and a tail. Curled up: a cat that is the dot, with its tail over its back. Nothing more: at 52 pixels every further detail makes it worse.
//! Drawn from the theme colours, relative to the middle of the dot.
use crate::paint::{ink, mix, Rgb, Theme};
use cairo::{Context, LineCap, LineJoin};
use std::f64::consts::PI;

/// How it looks right now. `side` is where the tail goes: 1 for right, -1 for left. `sway` moves the tail, first its lower bend and then its tip, and twitches the ears.
pub struct Pose { pub r: f64, pub side: f64, pub sway: [f64; 2], pub eyes: [[f64; 4]; 2], pub open: f64, pub happy: bool, pub iris: Rgb, pub black: bool, pub curled: bool }

const EAR: [(f64, f64); 3] = [(-22.3, -7.0), (-19.0, -29.5), (-7.0, -22.0)];
/// The tail as an S: two curves that meet halfway up, as start, two points that pull, middle, two that pull, tip.
/// It moves like something soft: the lower bend goes first and the tip comes after it.
fn tail(side: f64, sway: [f64; 2]) -> [(f64, f64); 7] {
    let [a, b] = sway.map(|v| v.clamp(-1.0, 1.0));
    [(12.0, 20.0), (27.0, 33.0), (49.0 + 2.0 * a, 27.0), (40.0 + 3.5 * a, 8.0), (35.0 + 4.5 * a, -2.5), (33.0 + 2.0 * a + 3.0 * b, -15.0), (41.5 + 6.0 * b, -20.0 + 3.5 * b)].map(|(x, y)| (x * side, y))
}
/// Whether the ears or the resting tail cover a point, so the dot does not take its own fur for something it hides.
pub fn covers(x: f64, y: f64, side: f64) -> bool {
    let q = tail(side, [0.0; 2]);
    let near = |p: &[(f64, f64)], a: f64| {
        let (b, mut at) = (1.0 - a, (0.0, 0.0));
        for (k, q) in [b * b * b, 3.0 * a * b * b, 3.0 * a * a * b, a * a * a].iter().zip(p) { at.0 += k * q.0; at.1 += k * q.1; }
        (at.0 - x).hypot(at.1 - y) < 7.5
    };
    y < -8.0 && x.abs() < 29.0 || (0..=10).any(|i| near(&q[..4], i as f64 / 10.0) || near(&q[3..], i as f64 / 10.0))
}
/// The colours of the fur, of the text on it, and of the eyes.
pub fn fur(t: &Theme, black: bool) -> (Rgb, Rgb, Rgb) { if black { (t.solid, t.ink, t.accent) } else { (t.ink, t.solid, t.solid) } }

/// Where the head of the curled-up cat is, from the middle of the dot: on the side facing the screen, like the tail of the others.
fn head(side: f64) -> f64 { if side > 0.0 { 14.5 } else { -14.5 } }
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
    let (k, fur) = (p.r / 26.0, fur(t, p.black).0);
    let _ = cr.save();
    cr.scale(k, k);
    cr.set_line_cap(LineCap::Round);
    cr.set_line_join(LineJoin::Round);
    let q = tail(p.side, p.sway);
    // Everything once a little larger in the colour of the line, then the fur over it. That leaves one line around the whole cat.
    for (c, w) in [(mix(fur, t.line, 0.6), 2.0), (fur, 0.0)] {
        ink(cr, c);
        if p.curled { let _ = cr.save(); cr.scale(-head(p.side).signum(), 1.0); cr.set_line_width(2.0 + w); curled(cr, p.sway); let _ = cr.restore(); continue }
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
    for [x, y, w, h] in p.eyes {
        let x = x + if p.curled { head(p.side) } else { 0.0 };
        cr.new_path();
        if p.happy { cr.set_line_width(w * 0.28); cr.arc(x, y + w * 0.3, w * 0.5, 1.1 * PI, 1.9 * PI); let _ = cr.stroke(); continue }
        let _ = cr.save(); cr.translate(x, y); cr.scale(w / 2.0, (h * p.open / 2.0).max(0.6));
        cr.arc(0.0, 0.0, 1.0, 0.0, 2.0 * PI); let _ = cr.fill(); let _ = cr.restore();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairo::{Format, ImageSurface};
    fn draw(cr: &Context, t: &Theme, p: &Pose) { coat(cr, t, p); eyes(cr, p); }
    #[test]
    fn stays_in_its_box() {
        let t = Theme::read(&crate::config::defaults(), 1);
        let pose = |side: f64, sway: [f64; 2], happy: bool, kind: usize| Pose { r: 26.0, side, sway, open: 1.0, happy, eyes: if kind == 2 { [[-4.3, -2.0, 4.8, 5.2], [4.3, -2.0, 4.8, 5.2]] } else { [[-9.0, -6.5, 8.5, 9.5], [9.0, -6.5, 8.5, 9.5]] }, iris: fur(&t, kind > 0).2, black: kind > 0, curled: kind == 2 };
        for kind in [1, 2] { for side in [-1.0, 1.0] { for sway in [[0.0, 0.0], [1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]] {
            let mut s = ImageSurface::create(Format::ARgb32, 200, 200).unwrap();
            { let cr = Context::new(&s).unwrap(); cr.translate(100.0, 100.0); draw(&cr, &t, &pose(side, sway, false, kind)); }
            let (w, d) = (s.stride() as usize, s.data().unwrap());
            for y in 0..200usize { for x in 0..200usize { if d[y * w + x * 4 + 3] > 8 {
                let (dx, dy) = (x as f64 + 0.5 - 100.0, y as f64 + 0.5 - 100.0);
                assert!(dx.abs() < 52.0 && dy.abs() < 36.0, "paints at {dx} {dy}");
                if sway == [0.0; 2] { assert!(dx.hypot(dy) < 29.0 || covers(dx, dy, side), "does not know its fur at {dx} {dy}"); }
            } } }
        } } }
        let Some(to) = std::env::var_os("SUI_PICTURE") else { return };
        let s = ImageSurface::create(Format::ARgb32, 1500, 330).unwrap();
        let cr = Context::new(&s).unwrap(); cr.set_source_rgb(0.45, 0.5, 0.56); let _ = cr.paint();
        for (i, p) in [pose(-1.0, [0.0; 2], false, 0), pose(-1.0, [0.0; 2], false, 2), pose(-1.0, [0.7, 0.9], true, 2), pose(1.0, [0.0; 2], false, 2)].iter().enumerate() {
            for (z, x, y) in [(4.0, 220.0 + 330.0 * i as f64, 165.0), (1.0, 1430.0, 45.0 + 80.0 * i as f64)] {
                let _ = cr.save(); cr.translate(x, y); cr.scale(z, z); draw(&cr, &t, p);
                crate::paint::centred(&cr, &t.font, "23:45", 0.0, if p.curled { 11.0 } else { 10.0 }, if p.curled { 12.0 } else { 12.5 }, fur(&t, p.black).1); let _ = cr.restore();
            }
        }
        s.write_to_png(&mut std::fs::File::create(to).unwrap()).unwrap();
    }
}
