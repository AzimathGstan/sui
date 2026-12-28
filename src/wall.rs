//! What makes each avatar a wall clock when it is large. Drawn in the units of the small dot: the disc has a radius of 26.
use crate::paint::{Rgb, Theme};
use cairo::{Context, LineCap};
use std::f64::consts::PI;

/// How much larger the avatar is on an empty screen. The cats need room for their tails.
pub fn size(face: &str, w: f64, h: f64) -> f64 { (if face.contains("cat") { 3.7f64 } else { 4.8 }).min(w.min(h) * 0.4 / 52.0).max(1.0) }
/// Half of the room it takes, from the middle.
pub fn half(face: &str) -> (f64, f64) { if face == "soft_cat" { (50.0, 51.0) } else if face.contains("cat") { (50.0, 34.0) } else { (27.0, 27.0) } }
/// Where the date goes, and how large it is.
pub fn date(face: &str) -> (f64, f64) { match face { "soft_cat" => (47.6, 5.0), "curled_cat" => (18.8, 4.0), "colon" => (12.0, 4.8), "hands" => (11.5, 4.4), "eyes" => (17.2, 4.4), _ => (18.4, 4.4) } }

/// Where the time goes and how large it is, for an avatar that puts it somewhere else than the small one does. The soft cat lies on top of it.
pub fn time(face: &str) -> Option<(f64, f64)> { (face == "soft_cat").then_some((32.0, 30.0)) }

/// The angles of the two hands, from the top.
fn angles() -> (f64, f64) { let t = crate::ui::clock(); ((t.tm_hour as f64 % 12.0 + t.tm_min as f64 / 60.0) * PI / 6.0, t.tm_min as f64 * PI / 30.0) }
fn tint(cr: &Context, c: Rgb, a: f64) { cr.set_source_rgba(c.0, c.1, c.2, a); }
/// Twelve marks around the middle. The hour of now stands out.
fn hours(cr: &Context, r: f64, a: f64, now: Rgb, rest: Rgb, edge: Option<Rgb>) {
    let h = crate::ui::clock().tm_hour as usize % 12;
    for i in 0..12 {
        let at = i as f64 * PI / 6.0;
        cr.new_path(); cr.arc(at.sin() * r, -at.cos() * r, if i == h { 1.7 } else { 0.8 }, 0.0, 2.0 * PI);
        if let Some(e) = edge { tint(cr, e, a); cr.set_line_width(0.9); let _ = cr.stroke_preserve(); }
        tint(cr, if i == h { now } else { rest }, a); let _ = cr.fill();
    }
}
/// The part behind the eyes and the time. `a` says how far it is out, from 0 to 1.
pub fn dial(cr: &Context, t: &Theme, face: &str, a: f64) {
    let (h, m) = angles();
    let _ = cr.save();
    cr.set_line_cap(LineCap::Round);
    match face {
        // The hour fills up around the eyes.
        "eyes" => for (c, to) in [(t.raised, 2.0 * PI), (t.accent, m)] { if to > 0.0 { cr.new_path(); cr.arc(0.0, 0.0, 23.4, -PI / 2.0, to - PI / 2.0); cr.set_line_width(1.3); tint(cr, c, a); let _ = cr.stroke(); } },
        "colon" => hours(cr, 22.4, a, t.accent, t.mute, None),
        // The curled-up cat sleeps inside a ring of hours, which lies on the wallpaper.
        "curled_cat" => hours(cr, 31.5, a, t.accent, t.ink, Some(t.solid)),
        "hands" => {
            for i in 0..12 { let (s, c) = (i as f64 * PI / 6.0).sin_cos(); cr.new_path(); cr.move_to(s * 23.6, -c * 23.6); let r = if i % 3 == 0 { 20.6 } else { 22.4 }; cr.line_to(s * r, -c * r); cr.set_line_width(if i % 3 == 0 { 1.1 } else { 0.7 }); tint(cr, t.mute, a); let _ = cr.stroke(); }
            for (at, r, w) in [(h, 10.0, 2.0), (m, 18.0, 1.2)] { cr.new_path(); cr.move_to(0.0, 0.0); cr.line_to(at.sin() * r, -at.cos() * r); cr.set_line_width(w); tint(cr, t.ink, a); let _ = cr.stroke(); }
        }
        _ => {}
    }
    let _ = cr.restore();
}
/// The eyes of the black cat are two dials: the slit in the first points to the hour, the other one to the minute.
pub fn slits(cr: &Context, t: &Theme, eyes: [[f64; 4]; 2], a: f64) {
    let (h, m) = angles();
    cr.set_line_cap(LineCap::Round);
    for ([x, y, w, _], at, r) in [(eyes[0], h, 0.27), (eyes[1], m, 0.40)] {
        tint(cr, t.solid, a);
        cr.new_path(); cr.arc(x, y, 0.9, 0.0, 2.0 * PI); let _ = cr.fill();
        cr.new_path(); cr.move_to(x, y); cr.line_to(x + at.sin() * r * w, y - at.cos() * r * w); cr.set_line_width(1.5); let _ = cr.stroke();
    }
}
