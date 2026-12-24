//! The cat avatar, light or black: the dot with ears and a tail, and nothing more. At 52 pixels every further detail makes it worse.
//! Drawn from the theme colours, relative to the middle of the dot.
use crate::paint::{ink, mix, Rgb, Theme};
use cairo::{Context, LineCap, LineJoin};
use std::f64::consts::PI;

/// How it looks right now. `side` is where the tail goes: 1 for right, -1 for left. `sway` moves the tail and twitches the ears.
pub struct Pose { pub r: f64, pub side: f64, pub sway: f64, pub eyes: [[f64; 4]; 2], pub open: f64, pub happy: bool, pub iris: Rgb, pub black: bool }

const EAR: [(f64, f64); 3] = [(-22.3, -7.0), (-19.0, -29.5), (-7.0, -22.0)];
/// The tail as a curve: where it starts, two points that pull at it, and its tip.
fn tail(side: f64, sway: f64) -> [(f64, f64); 4] { [(12.0, 20.0), (36.0, 31.0), (48.0 + 3.0 * sway, 12.0), (35.0 + 10.0 * sway, -5.0 - 2.0 * sway.abs())].map(|(x, y)| (x * side, y)) }
/// Whether the ears or the resting tail cover a point, so the dot does not take its own fur for something it hides.
pub fn covers(x: f64, y: f64, side: f64) -> bool {
    let q = tail(side, 0.0);
    y < -8.0 && x.abs() < 29.0 || (0..=12).any(|i| { let (a, b) = (i as f64 / 12.0, 1.0 - i as f64 / 12.0); let f = |g: fn(&(f64, f64)) -> f64| b * b * b * g(&q[0]) + 3.0 * a * b * b * g(&q[1]) + 3.0 * a * a * b * g(&q[2]) + a * a * a * g(&q[3]); (f(|p| p.0) - x).hypot(f(|p| p.1) - y) < 7.5 })
}
/// The colours of the fur, of the text on it, and of the eyes.
pub fn fur(t: &Theme, black: bool) -> (Rgb, Rgb, Rgb) { if black { (t.solid, t.ink, t.accent) } else { (t.ink, t.solid, t.solid) } }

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
        if k > 0.5 {
            cr.new_path(); cr.move_to(q[0].0, q[0].1); cr.curve_to(q[1].0, q[1].1, q[2].0, q[2].1, q[3].0, q[3].1);
            cr.set_line_width(6.5 + w); let _ = cr.stroke();
        }
        cr.set_line_width(5.0 + w);
        for s in [-1.0, 1.0] {
            cr.new_path();
            for (i, (x, y)) in EAR.iter().enumerate() { cr.line_to(s * x + if i == 1 { p.sway * 2.0 } else { 0.0 }, *y); }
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
    cr.set_line_width(2.4);
    for [x, y, w, h] in p.eyes {
        cr.new_path();
        if p.happy { cr.arc(x, y + 2.5, 4.2, 1.1 * PI, 1.9 * PI); let _ = cr.stroke(); continue }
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
        let pose = |side: f64, sway: f64, open: f64, happy: bool| Pose { r: 26.0, side, sway, open, happy, eyes: [[-9.0, -6.5, 8.5, 9.5], [9.0, -6.5, 8.5, 9.5]], iris: fur(&t, side > 0.0).2, black: side > 0.0 };
        for (side, sway) in [(1.0, 0.0), (-1.0, 0.0), (1.0, 0.8), (-1.0, -0.8)] {
            let mut s = ImageSurface::create(Format::ARgb32, 200, 200).unwrap();
            { let cr = Context::new(&s).unwrap(); cr.translate(100.0, 100.0); draw(&cr, &t, &pose(side, sway, 1.0, false)); }
            let (w, d) = (s.stride() as usize, s.data().unwrap());
            for y in 0..200usize { for x in 0..200usize { if d[y * w + x * 4 + 3] > 8 {
                let (dx, dy) = (x as f64 + 0.5 - 100.0, y as f64 + 0.5 - 100.0);
                assert!(dx.abs() < 52.0 && dy.abs() < 36.0, "paints at {dx} {dy}");
                if sway == 0.0 { assert!(dx.hypot(dy) < 29.0 || covers(dx, dy, side), "does not know its fur at {dx} {dy}"); }
            } } }
        }
        let Some(to) = std::env::var_os("SUI_PICTURE") else { return };
        let s = ImageSurface::create(Format::ARgb32, 1500, 330).unwrap();
        let cr = Context::new(&s).unwrap(); cr.set_source_rgb(0.2, 0.24, 0.3); let _ = cr.paint();
        for (i, p) in [pose(-1.0, 0.0, 1.0, false), pose(-1.0, 0.6, 1.0, true), pose(1.0, 0.0, 1.0, false)].iter().enumerate() {
            for (z, x, y) in [(4.0, 220.0 + 440.0 * i as f64, 165.0), (1.0, 1420.0, 60.0 + 100.0 * i as f64)] {
                let _ = cr.save(); cr.translate(x, y); cr.scale(z, z); draw(&cr, &t, p);
                crate::paint::centred(&cr, &t.font, "23:45", 0.0, 10.0, 12.5, fur(&t, p.black).1); let _ = cr.restore();
            }
        }
        s.write_to_png(&mut std::fs::File::create(to).unwrap()).unwrap();
    }
}
