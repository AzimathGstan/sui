//! One dot per monitor: where its parts are, where they are going, and how they are drawn.
use crate::{apps, cat, launcher::{self, Hit}, paint::*, surface::*, ui::{Env, T}, util::{date, days}, wall};
use cairo::{Context, Format, ImageSurface};
use serde_json::{json, Value};
use std::{f64::consts::PI, time::Instant};
use wayland_client::protocol::wl_output::WlOutput;

#[derive(Clone, Copy, Default)]
pub struct Spring { pub c: f64, pub v: f64, pub t: f64 }
impl Spring {
    /// A spring keeps its speed when the target changes, so nothing ever restarts or jumps.
    fn step(&mut self, om: f64, damp: f64, dt: f64, near: f64) -> bool {
        if self.c == self.t && self.v == 0.0 { return false; }
        let n = (dt / 0.004).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as i32 { self.v += (om * om * (self.t - self.c) - damp * om * self.v) * h; self.c += self.v * h; }
        if (self.t - self.c).abs() < near && self.v.abs() < near * 36.0 { self.c = self.t; self.v = 0.0; }
        true
    }
}
// The springs of a dot. Eye and text places are relative to its middle.
pub const X: usize = 0; pub const Y: usize = 1; const R: usize = 2; const AX: usize = 3; const AY: usize = 4; const AW: usize = 5; const AH: usize = 6;
const BX: usize = 7; const BY: usize = 8; const BW: usize = 9; const BH: usize = 10; const TY: usize = 11; const TS: usize = 12; pub const B: usize = 13;
const P1: usize = 14; const P2: usize = 15; const P3: usize = 16; const P4: usize = 17; const M: usize = 18; const P5: usize = 19; const D: usize = 20; const W: usize = 21; const TIP: usize = 22; pub const G: usize = 23; const PROP: usize = 24; const PERK: usize = 27; const N: usize = 28;
const SHAKE: f64 = 0.45;
/// The z of a sleeper: how long one lives, how long after the one before it comes, and how long until the next three.
const ZZZ: (f64, f64, f64) = (2.9, 1.0, 5.6);
/// Distance from the screen edge to the middle of a dot at rest there.
pub const EDGE: f64 = 36.0;
/// The surface around a resting dot. Only the middle is ever painted. The rest is there for dragging: Hyprland lets go of a
/// pressed button once the pointer leaves the surface, so while it is held the whole box takes the pointer.
pub const BOX: i32 = 400;
/// Half of the part that is painted while the dot is small. A cat's tail needs more room than the dot.
const SPOT: i32 = 52;
const REACH: f64 = 470.0;
/// The workspace wheel is much smaller than the open fan, and so is its surface.
const WHEEL: f64 = 150.0;
const LARGE: f64 = 230.0;
const SPAN: f64 = 40.0;
const DEG: f64 = PI / 180.0;
const INNER: [(&str, f64); 4] = [("wifi", -40.5), ("bt", -13.5), ("vol", 13.5), ("bell", 40.5)];
/// The keys of the buttons, together with Alt. The user's rule: the left hand alone is enough for everything but typing. Q goes back.
const KEYS: [(&str, char); 10] = [(":wifi", 'W'), (":bt", 'B'), (":vol", 'V'), (":bell", 'E'), (":cal", 'C'), (":media", 'A'), (":snip", 'S'), (":clips", 'X'), ("theme.set_dark", 'D'), (":power", 'Z')];
/// These are left for tray icons.
const SPARE: [char; 4] = ['F', 'G', 'R', 'T'];
/// Workspaces sit on this arc, far enough apart that their icons do not touch.
const WIDE: f64 = 140.0;
/// The days of the calendar go all the way around the dot at this distance, thirteen of them and one place left open. So do the programs
/// that play sound, as many as there are. The chosen one is always on top.
const RING: f64 = 108.0;
const TURN: f64 = 360.0 / 14.0;
/// Half of the room between the hour and the minute of the big clock, compared with the size of its text.
const GAP: f64 = 0.24;
fn outer(i: f64) -> f64 { (i - 4.5) * 10.4 }

pub struct Piece { pub id: String, pub look: Look, pub sprite: Option<Sprite>, key: (Option<usize>, u32, u32, bool, i32), pub live: bool, side: f64, pub s: [Spring; 4], wait: f64, new: bool, /// Its place in a list, and where it goes when the list turns it away.
    idx: usize, out: Option<[f64; 3]> }

/// `Net`, `Blue` and `Msg` are fans of their own: networks, devices, messages. `One` is a whole message, `Pass` asks for a password,
/// `Peek` is a message that came by itself. `Cal` is the calendar, `Clip` a fan of copied things, `Media` the player. `Unlock` is a program that needs a password.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode { Fan, Chat, Vol, Net, Blue, Msg, One, Pass, Quiet, Ask, List, Peek, Cal, Clip, Media, Unlock }
impl Mode {
    /// W, A, S and D are the arrows here. Any other letter still starts the chat. In the clipboard fan typing searches, so there it takes Alt.
    pub fn steers(self) -> bool { matches!(self, Net | Blue | Msg | Media | One | Ask | Cal | Vol) }
}
use Mode::*;
#[derive(Clone, PartialEq, Debug)]
pub enum Hover { None, Dot, Ring(usize), Space(usize), Day(i64), Dial, Piece(String, usize) }

pub struct Mon {
    pub id: u32, pub out: WlOutput, pub name: String, pub w: f64, pub h: f64, pub scale: f64,
    pub dot: Option<Surf>, pub fan: Option<Surf>, pub catch: Option<Surf>, pub wall: Option<Surf>, pub lock: Option<Surf>, /// What moves in the scene, the wind there, when it last blew, and whether nobody has been here for long.
    pub air: Vec<Surf>, pub wind: crate::scene::Wind, pub blew: Option<Instant>, pub still: bool, /// The blade whose long lines move, and since when it is the chosen one.
    read: (String, Instant), /// Only the lines on that blade have to move on.
    pub slide: bool, pub org: (f64, f64),
    pub s: [Spring; N], om: f64, pub open: bool, pub mode: Mode, pub flash: String, pub sig: String, pub look: (f64, f64), pub wide: f64,
    pub roll: bool, pub turn: f64, pub peek: bool, pub at: (f64, f64), pub home: (f64, f64), /// On an empty screen the dot is large and has a place of its own: whether it is there, whether it is large, and where the person put it.
    pub perch: bool, pub sit: bool, pub seat: Option<(f64, f64)>, mid: f64, dir: f64, g: f64,
    pub q: String, pub cur: usize, pub pre: String, pub sel: usize, pub hits: Vec<Hit>, pub talk: Vec<(u64, String, String)>, /// What was said between the person and the cat since the dot was opened, and whether it thinks (1) or talks (2) now.
    pub past: Vec<(String, String)>, pub mull: u8, pub list: Vec<(String, String, Act)>, pub prompt: String, /// The blade in the middle of a list fan: its place, its name, whether it is highlighted, and steps still to turn.
    pub mid_at: usize, pub mid_id: String, pub lit: bool, pub step_by: i64, pub who: String, pub one: u64, /// The day that is chosen in the calendar, counted from 1970.
    pub day: i64, /// How many sounds the ring has, or 0 for the calendar. For sounds, `day` counts steps around it.
    pub tones: usize, /// The dot stepped inward to make room for the ring.
    pub away: bool, /// `hover` was set with the keyboard, and gets a frame.
    pub keyed: bool, /// Alt is held, and maybe Shift: every button shows its key.
    pub hint: Option<bool>, /// The box on the card of the keyring, and the first time a new password was typed.
    pub tick: bool, pub first: Option<String>, /// What was wrong with that.
    pub oops: &'static str, /// How long the dot still shakes its head, in seconds.
    shake: f64, /// For how long it has been asleep, up to the moment when all three z are out.
    nap: Option<Instant>, woke: Option<Instant>, zs: Option<(Surf, f64)>, sleepy: bool, /// Which way a list faces and how large it is, for as long as it is out. `spun` is how far it was just turned.
    hold: Option<((Mode, usize, i32, i32), (f64, f64))>, spun: i64, /// The place of the chosen blade in a list fan, counted from the top.
    lead: usize, /// Where in the track the knob is being dragged, from 0 to 1.
    pub seek: Option<f64>,
    /// The resting cat without its eyes, and what it was drawn for: side of the tail, avatar, theme, then scale, place and battery, and what it holds.
    coat: std::cell::RefCell<Option<((i32, cat::Kind, u32, [u64; 4], [f64; 4]), ImageSurface)>>,
    pub pieces: Vec<Piece>, pub desk: Value, pub full: bool, pub hover: Hover, pub over: bool, pub drag: bool, held: bool, pub dial: bool,
    pub dirty: bool, pub waiting: bool, run: bool, last: Instant, posted: (i32, i32), drawn: (Vec<i32>, String, u32), pub scan: Option<crate::ui::Scan>, pub moved: Option<Instant>, pub frames: u32, pub cost: f64,
}

impl Mon {
    pub fn new(id: u32, out: WlOutput) -> Self {
        Mon { id, out, name: String::new(), w: 0.0, h: 0.0, scale: 1.0, dot: None, fan: None, catch: None, wall: None, lock: None, air: vec![], wind: Default::default(), blew: None, still: false, read: (String::new(), Instant::now()), slide: false, org: (0.0, 0.0), s: [Spring::default(); N], om: 18.0, open: false, mode: Fan, flash: String::new(), sig: String::new(),
            look: (0.0, 0.0), wide: 0.0, roll: false, turn: 0.0, peek: false, at: (1.0, 1.0), home: (1.0, 1.0), perch: false, sit: false, seat: None, hint: None, tick: false, first: None, oops: "", shake: 0.0, nap: None, woke: None, zs: None, sleepy: false, hold: None, spun: 0, lead: 0, mid: -0.75 * PI, dir: 1.0, g: 1.0, q: String::new(), cur: 0, pre: String::new(), sel: 0, hits: vec![], talk: vec![], past: vec![], mull: 0, list: vec![], prompt: String::new(), mid_at: 0, mid_id: String::new(), lit: false, step_by: 0, who: String::new(), one: 0, day: 0, tones: 0, away: false, keyed: false, seek: None,
            coat: Default::default(), pieces: vec![], desk: Value::Null, full: false, hover: Hover::None, over: false, drag: false, held: false, dial: false, dirty: false, waiting: false, run: false, last: Instant::now(), posted: (i32::MIN, 0), drawn: (vec![], String::new(), 0), scan: None, moved: None, frames: 0, cost: 0.0 }
    }
    pub fn centre(&self, p: (f64, f64)) -> (f64, f64) { let m = if self.full && !self.open { 17.0 } else { EDGE }; (m + p.0 * (self.w - 2.0 * m), m + p.1 * (self.h - 2.0 * m)) }
    /// Where a click lands on the dot. The soft cat is wider than the others.
    fn spot_box(&self, e: &Env) -> [i32; 4] {
        if self.s[G].t > 0.0 { let (z, (w, h)) = (wall::size(e.face(), self.w, self.h), wall::half(e.face())); let (w, h) = ((w * z) as i32, (h * z) as i32); return [BOX / 2 - w, BOX / 2 - h, 2 * w, 2 * h]; }
        let r = self.s[R].t as i32 + 1; let w = if r > 20 && e.face() == "soft_cat" { r + 14 } else { r }; [BOX / 2 - w, BOX / 2 - r, 2 * w, 2 * r] }
    /// While the button is down, the pointer may run ahead of the dot without losing it.
    pub fn reach(&mut self, e: &Env, held: bool) { self.held = held; let b = if held { [0, 0, BOX, BOX] } else { self.spot_box(e) }; if let Some(d) = &self.dot { d.region(&e.g, &[b]); d.wl.commit(); } }
    pub fn fold(&mut self, e: &Env) { self.s[P4] = Spring::default(); self.pieces.clear(); self.drawn.0.clear(); self.draw_small(e, false); }
    /// The small surface shows the dot again, wherever it is now.
    pub fn back(&mut self, e: &Env) { self.drawn.0.clear(); self.draw_small(e, false); }
    /// Puts the dot where it should be at once, with everything folded in.
    pub fn snap(&mut self, e: &Env) {
        for k in [X, Y] { self.s[k].c = self.s[k].t; self.s[k].v = 0.0; }
        for k in [P1, P2, P3, P4, P5] { self.s[k].c = 0.0; self.s[k].v = 0.0; }
        self.drawn.0.clear();
        self.draw_small(e, false);
    }
    /// Where the large dot goes: where the person put it, or as near to the small one's home as it fits.
    pub fn seat_at(&self, e: &Env) -> (f64, f64) {
        // In its own scene it has a place of its own.
        if let Some((x, y, _)) = e.scene().then(|| crate::scene::place(e.face(), self.w, self.h)).flatten() { return ((x - EDGE) / (self.w - 2.0 * EDGE), (y - EDGE) / (self.h - 2.0 * EDGE)); }
        let (z, (w, h), more) = (wall::size(e.face(), self.w, self.h), wall::half(e.face()), if self.seat.is_some() { 8.0 } else { 56.0 });
        let f = |v: f64, len: f64, half: f64| { let q = (half * z + more).min(len / 2.0); ((EDGE + v * (len - 2.0 * EDGE)).clamp(q, len - q) - EDGE) / (len - 2.0 * EDGE) };
        let p = self.seat.unwrap_or(self.home);
        (f(p.0, self.w, w), f(p.1, self.h, h))
    }
    /// How large it is right now, compared with the small one.
    fn zoom(&self, e: &Env) -> f64 { 1.0 + (wall::size(e.face(), self.w, self.h) - 1.0) * self.s[G].c.max(0.0) }
    /// Half of what has to be painted for that.
    fn patch(&self, e: &Env) -> i32 { ((SPOT as f64 * self.zoom(e)).ceil() as i32).min(BOX / 2) }
    /// Follows the pointer while it is dragged. Where it is dropped becomes its home.
    pub fn carry(&mut self, e: &Env, x: f64, y: f64) {
        let f = |a: f64, w: f64| ((a - EDGE) / (w - 2.0 * EDGE)).clamp(0.0, 1.0);
        self.at = (f(x, self.w), f(y, self.h));
        if self.perch { if !e.scene() { self.seat = Some(self.at) } } else { self.home = self.at }
        self.aim(e, 60.0);
        for k in [X, Y] { self.s[k].c = self.s[k].t; self.s[k].v = 0.0; }
    }
    /// Where a dot belongs that is let go at a place. Near an edge it goes all the way to it, so only the middle of the screen can keep it.
    pub fn settle(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let (w, h) = (self.w - 2.0 * EDGE, self.h - 2.0 * EDGE);
        let pull = |v: f64, len: f64, near: f64| if v * len < near { 0.0 } else if (1.0 - v) * len < near { 1.0 } else { v };
        let (dx, dy) = (x.min(1.0 - x) * w, y.min(1.0 - y) * h);
        // The nearest edge pulls from far, and the other one only right in the corner.
        (pull(x, w, if dx <= dy { 170.0 } else { 24.0 }), pull(y, h, if dy < dx { 170.0 } else { 24.0 }))
    }
    pub fn card(&self) -> bool { !matches!(self.mode, Fan | Peek | Media) && !self.sub() }
    /// A fan with a list on its blades.
    pub fn sub(&self) -> bool { matches!(self.mode, Net | Blue | Msg | Clip) }
    /// The things of the chosen kind go around the dot in a ring.
    pub fn round(&self) -> bool { self.open && matches!(self.mode, Cal | Vol) }
    /// The arc with a knob: the place in a track.
    pub fn has_dial(&self, e: &Env) -> bool { self.open && self.mode == Media && e.tune(&self.who).is_some_and(|p| e.played(p).1 > 0.0) }
    pub fn active(&self) -> i64 { self.desk["active"].as_i64().unwrap_or(1).max(1) }
    /// The eyes change colour when an agent waits for an answer, and when the battery is nearly empty.
    fn red(&self, e: &Env) -> bool { self.sig == "ask" || e.low() }
    fn label(&self, e: &Env) -> String {
        if !self.flash.is_empty() { return self.flash.clone(); }
        match self.sig.as_str() { "msg" => format!("{} new", e.unread.len().max(1)), "ask" => "Allow?".into(), "pick" => "Choose".into(), _ => { let t = crate::ui::clock(); format!("{:02}:{:02}", t.tm_hour, t.tm_min) } }
    }

    /// Which way the fan opens from a place, as -1, 0 or 1 across and down.
    fn faces(&self, (cx, cy): (f64, f64)) -> (f64, f64) {
        let (w, h) = (self.w, self.h);
        let n = if self.roll { 136.0 } else { 168.0 };
        let (l, r, u, d) = (cx > n, w - cx > n, cy > n, h - cy > n);
        // With room on both sides it still opens into the screen, unless it is near the middle.
        let hx = if l && r && (cx / w - 0.5).abs() < 0.15 { 0.0 } else if l && (cx > w / 2.0 || !r) { -1.0 } else { 1.0 };
        let vy: f64 = if u && d && hx != 0.0 { 0.0 } else if u || cy > h / 2.0 { -1.0 } else { 1.0 };
        (hx, vy)
    }
    /// Decides where every moving part should end up. The springs do the rest.
    pub fn aim(&mut self, e: &Env, om: f64) {
        if om > 0.0 { self.om = om; }
        self.sleepy = e.asleep && !self.open && !self.peek && !self.full;
        if self.sleepy && !self.still && self.nap.is_none() { self.nap = Some(Instant::now()); e.later(self.id, 300, T::Snore); }
        let small = self.full && !self.open;
        let large = self.sit && !self.open && !self.peek && !self.roll && !self.full;
        if large && !self.drag { self.at = self.seat_at(e); }
        self.s[G].t = large as i32 as f64;
        let (mut cx, mut cy) = self.centre(self.at);
        let (w, h) = (self.w, self.h);
        let cal = self.round();
        if cal {
            // The ring needs room on every side, and more above it for the card, so a dot at the edge steps inward for as long as it is out.
            let (q, day) = (RING + 30.0, self.day as f64);
            (cx, cy) = (cx.max(q).min(w - q), cy.max(q + if self.mode == Cal { 118.0 } else { 55.0 }).min(h - q));
            self.away = true;
            // A long way is cut short: the ring spins, but never through a whole year.
            self.s[D] = if self.s[P5].c == 0.0 { Spring { c: day, v: 0.0, t: day } } else { Spring { c: self.s[D].c.clamp(day - 10.0, day + 10.0), v: self.s[D].v, t: day } };
        }
        let mut set = |l: &[(usize, f64)]| for (k, v) in l { self.s[*k].t = *v };
        set(&[(X, cx), (Y, cy), (R, if small { 7.0 } else { 26.0 })]);
        let (lx, ly) = self.look;
        let told = !self.flash.is_empty() || !self.sig.is_empty();
        let face = if told && !e.cat() { "eyes" } else { e.face() };
        if small { set(&[(AX, 0.0), (AY, 0.0), (AW, 6.0), (AH, 6.0), (BX, 0.0), (BY, 0.0), (BW, 6.0), (BH, 6.0), (TS, 0.0), (TY, 0.0)]); }
        else if e.face() == "soft_cat" { let z = 8.0 + self.wide / 4.0; let h = if e.asleep { 2.2 } else { 9.6 }; let (x, y) = (lx * 0.5, ly * 0.6); set(&[(AX, x - 8.0), (AY, y), (AW, z), (AH, h), (BX, x + 8.0), (BY, y), (BW, z), (BH, h), (TY, 6.0), (TS, 0.76)]); }
        else if e.face() == "curled_cat" { let z = 4.8 + self.wide / 6.0; let h = if e.asleep { 1.4 } else { 5.2 }; let (x, y) = (lx * 0.45, ly * 0.5 - 2.0); set(&[(AX, x - 4.3), (AY, y), (AW, z), (AH, h), (BX, x + 4.3), (BY, y), (BW, z), (BH, h), (TY, 11.0), (TS, 0.8)]); }
        else if e.cat() { let h = if e.asleep { 2.5 } else { 9.5 }; let z = 8.5 + self.wide / 4.0; set(&[(AX, lx - 9.0), (AY, ly - 6.5), (AW, z), (AH, h), (BX, lx + 9.0), (BY, ly - 6.5), (BW, z), (BH, h), (TY, 10.0), (TS, 0.83)]); }
        else if face == "eyes" { let z = 9.0 + self.wide; let h = if e.asleep { 2.5 } else { z }; set(&[(AX, lx - 8.0), (AY, ly - 8.0), (AW, z), (AH, h), (BX, lx + 8.0), (BY, ly - 8.0), (BW, z), (BH, h), (TY, 9.0), (TS, 0.85)]); }
        else if face == "colon" { let z = 4.5 + self.wide / 2.0; let h = if e.asleep { 1.5 } else { z }; set(&[(AX, 0.0), (AY, -3.5), (AW, z), (AH, h), (BX, 0.0), (BY, 4.0), (BW, z), (BH, h), (TY, 0.0), (TS, 1.0)]); }
        else {
            let t = crate::ui::clock();
            let (a, g, z) = ((t.tm_hour as f64 % 12.0 + t.tm_min as f64 / 60.0) * PI / 6.0, t.tm_min as f64 * PI / 30.0, 11.0 + self.wide);
            set(&[(AX, a.sin() * 10.0), (AY, -a.cos() * 10.0), (AW, z), (AH, if e.asleep { 3.0 } else { z }), (BX, g.sin() * 18.0), (BY, -g.cos() * 18.0), (BW, 6.0), (BH, if e.asleep { 2.0 } else { 6.0 }), (TS, 0.0), (TY, 0.0)]);
        }
        let props = if small { [false; 3] } else { e.props() };
        for k in 0..3 { self.s[PROP + k].t = props[k] as i32 as f64; }
        // It pricks up its ears while somebody writes to it, and until it has answered.
        self.s[PERK].t = (self.open && matches!(self.mode, Fan | Chat) && (self.mull > 0 || !self.q.is_empty())) as i32 as f64;
        let shown = self.open || self.peek;
        let card = self.card();
        let on = |b: bool| if b { 1.0 } else { 0.0 };
        self.s[P1].t = on(self.open && !card);
        self.s[P2].t = on(self.open && self.mode == Fan);
        self.s[P3].t = on(self.has_dial(e));
        self.s[P4].t = on(self.roll && !shown);
        self.s[P5].t = on(cal);
        self.s[M].t = ((self.active() - 1) % 10) as f64;
        // The fan faces whichever way has room: a quarter from a corner, a half from an edge.
        let (hx, vy) = self.faces((cx, cy));
        if self.roll || shown { self.mid = vy.atan2(hx); self.g = 1.0; self.dir = flip(self.mid); }
        if shown {
            let live: Vec<usize> = (0..self.pieces.len()).filter(|i| self.pieces[*i].live).collect();
            let side = if hx != 0.0 { hx } else if cx > w - cx { -1.0 } else { 1.0 };
            let up = if cy > h / 2.0 { -1.0 } else { 1.0 };
            for (n, i) in live.iter().enumerate() {
                // Every bubble of yours has a tip, but only the newest answer does.
                let p = &mut self.pieces[*i];
                let tail = if cal || n > 1 && p.look.shape != Shape::Mine { 9 } else { match (up < 0.0, side < 0.0) { (true, true) => 2, (true, false) => 3, (false, true) => 1, _ => 0 } };
                if p.look.tail != tail { p.look.tail = tail; p.sprite = None; }
                self.sprite(*i, e);
            }
            let size = |p: &Piece| p.sprite.as_ref().map_or((0.0, 0.0), |s| (s.w, s.h));
            if cal {
                // What is chosen has its card above it: the name of the month and the day, or the program and its volume.
                let all = live.iter().map(|i| size(&self.pieces[*i]).1 + 7.0).sum::<f64>() - 7.0;
                let mut y = (cy - RING - 35.0 - all).max(10.0).round();
                for i in &live {
                    let p = &mut self.pieces[*i];
                    let (pw, ph) = size(p);
                    p.side = 1.0;
                    for (k, v) in [(cx - pw / 2.0).round(), y + ph / 2.0, 0.0, 1.0].into_iter().enumerate() { p.s[k].t = v; }
                    y += ph + 7.0;
                }
            } else if card {
                // A column beside the dot: what you type sits level with it, and the answers stack away from it.
                let (cw, off) = (self.width(e), self.beside(e));
                let mut y = cy;
                for (n, i) in live.iter().enumerate() {
                    let p = &mut self.pieces[*i];
                    let (pw, ph) = size(p);
                    if n > 0 { y += up * ph / 2.0; }
                    p.side = side;
                    let over = if n == 0 && ph > 44.0 { up * (ph / 2.0 - 22.0) } else { 0.0 };
                    let shift = if p.look.shape == Shape::Mine { side * (cw - pw) } else { 0.0 };
                    // Whole pixels keep the text sharp when it comes to rest.
                    let x = (cx + side * off + shift).round();
                    let top = (y + over - ph / 2.0).round();
                    for (k, v) in [x, top + ph / 2.0, 0.0, 1.0].into_iter().enumerate() { p.s[k].t = v; }
                    y += over * 2.0 + up * (ph / 2.0 + 7.0);
                }
            } else if self.mode == Peek {
                // The message lies level so it can be read at a glance. Its buttons fan out beside it.
                let off = self.beside(e);
                let (base, turn) = if side < 0.0 { (PI, -up) } else { (0.0, up) };
                let high = live.first().map_or(44.0, |i| size(&self.pieces[*i]).1);
                // A tall message near an edge moves inward a little, and the buttons make room.
                let level = cy.clamp(high / 2.0 + 9.0, h - high / 2.0 - 9.0);
                let first = ((high / 2.0 + 4.0 + ((level - cy) * up).max(0.0)) / 99.6).asin() + 10.4 * DEG;
                let step = if live.len() > 2 { ((PI / 2.0 - first) / (live.len() - 2) as f64).min(30.0 * DEG) } else { 0.0 };
                for (n, i) in live.iter().enumerate() {
                    let p = &mut self.pieces[*i];
                    p.side = side;
                    let a = if n == 0 { 0.0 } else { first + (n - 1) as f64 * step };
                    let r = if n == 0 { off + 2.0 } else { 98.0 };
                    let a = base + turn * a;
                    let ro = (a / DEG - if side < 0.0 { 180.0 } else { 0.0 } + 540.0).rem_euclid(360.0) - 180.0;
                    let h = size(p).1;
                    let (x, y) = (cx + a.cos() * r, cy + a.sin() * r);
                    let (x, y) = if n == 0 { (x.round(), (level - h / 2.0).round() + h / 2.0) } else { (x, y) };
                    for (k, v) in [x, y, ro, 1.0].into_iter().enumerate() { p.s[k].t = v; }
                }
            } else if !live.is_empty() {
                // Face the roomiest way. If the blades would leave the screen, try other directions, then a slightly smaller fan.
                let (r0, step, arc) = match self.mode { Fan => (171.0, 16.5f64.min(87.0 / (live.len() as f64 - 1.0).max(1.0)) * DEG, WIDE + 6.0), Msg => (138.0, 22.5 * DEG, 104.0), Clip => (150.0, 20.0 * DEG, 104.0), Media => if self.has_dial(e) { (171.0, 18.0 * DEG, WIDE + 12.0) } else { (132.0, 23.0 * DEG, 104.0) }, _ => (124.0, 18.5 * DEG, 104.0) };
                // In a list the chosen blade is the one that lies most level, and a little larger.
                let (list, mid, lead) = (self.sub(), if self.sub() { ((live.len() - 1) / 2) as f64 } else { (live.len() as f64 - 1.0) / 2.0 }, self.lead.min(live.len() - 1));
                let big = |i: usize| if !list { 1.0 } else if i == lead { 1.15 } else { 0.95 };
                let grow = |i: usize| 0.35 + 0.65 * big(i);
                let sizes: Vec<(f64, f64)> = live.iter().enumerate().map(|(n, i)| { let s = size(&self.pieces[*i]); (s.0 * grow(n), s.1 * grow(n)) }).collect();
                // Lists run from top to bottom, so that the arrow keys go where they point.
                let way = |a: f64| if list { down(a) } else { flip(a) };
                let at = |mid_a: f64, i: usize| mid_a + way(mid_a) * (i as f64 - mid) * step;
                let inside = |a: f64, q: f64, off: f64| { let (x, y) = (cx + a.cos() * q - a.sin() * off, cy + a.sin() * q + a.cos() * off); x > 7.0 && x < w - 7.0 && y > 7.0 && y < h - 7.0 };
                let fits = |mid: f64, g: f64| [-47.0, 0.0, 47.0].iter().all(|a| inside(mid + a * DEG, arc * g, 0.0)) && sizes.iter().enumerate().all(|(i, s)| { let a = at(mid, i); [-0.5, 0.5].iter().all(|o| inside(a, r0 * g, o * s.1 * g) && inside(a, (r0 + s.0) * g, o * s.1 * g)) });
                let ways = [self.mid, -90.0 * DEG, -135.0 * DEG, -45.0 * DEG, PI, 0.0, 90.0 * DEG, 135.0 * DEG, 45.0 * DEG];
                // A list keeps its direction while it turns, whatever is written on the blades. It may only become a little smaller.
                let key = (self.mode, live.len(), cx.round() as i32, cy.round() as i32);
                let held = self.hold.filter(|h| list && h.0 == key).map(|h| h.1);
                let ways = held.map_or(ways.to_vec(), |h| vec![h.0]);
                (self.mid, self.g) = [1.0, 0.92, 0.84, 0.76, 0.68, 0.6].iter().filter(|g| held.is_none_or(|h| **g <= h.1)).find_map(|g| ways.iter().find(|m| fits(**m, *g)).map(|m| (*m, *g))).unwrap_or((held.map_or(self.mid, |h| h.0), 0.6));
                self.hold = list.then_some((key, (self.mid, self.g)));
                self.dir = flip(self.mid);
                let (mid_a, q, by) = (self.mid, r0 * self.g, std::mem::take(&mut self.spun) as f64);
                let pose = |n: f64| {
                    let a = mid_a + way(mid_a) * (n - mid) * step;
                    let side = if a.cos() < -0.01 || (a.cos().abs() <= 0.01 && hx < 0.0) { -1.0 } else { 1.0 };
                    ([cx + a.cos() * q, cy + a.sin() * q, (a / DEG - if side < 0.0 { 180.0 } else { 0.0 } + 540.0).rem_euclid(360.0) - 180.0], side)
                };
                for (n, i) in live.iter().enumerate() {
                    let (to, side) = pose(n as f64);
                    let p = &mut self.pieces[*i];
                    p.side = side;
                    // A list that turns takes blades in at one end and lets them go at the other. Through the dot they would pile up.
                    if list && by != 0.0 && (p.new || (p.idx as f64 - by - n as f64).abs() > 0.5) {
                        for (k, v) in pose(n as f64 + by).0.into_iter().chain([0.2]).enumerate() { p.s[k] = Spring { c: v, v: 0.0, t: v }; }
                        (p.new, p.wait) = (false, 0.0);
                    }
                    (p.idx, p.out) = (n, None);
                    for (k, v) in to.into_iter().chain([big(n)]).enumerate() { p.s[k].t = v; }
                }
                if list && by != 0.0 { for p in self.pieces.iter_mut().filter(|p| !p.live && p.out.is_none()) { p.out = Some(pose(p.idx as f64 - by).0); } }
            }
            for (n, i) in live.iter().enumerate() {
                let p = &mut self.pieces[*i];
                if std::mem::take(&mut p.new) {
                    p.s = [cx, cy, p.s[2].t, 0.0].into_iter().zip(p.s).map(|(c, s)| Spring { c, v: 0.0, t: s.t }).collect::<Vec<_>>().try_into().unwrap_or(p.s);
                    p.wait = n as f64 * 0.012 + if card { 0.0 } else { 0.02 };
                }
            }
        } else { self.hold = None; for p in &mut self.pieces { (p.live, p.out) = (false, None); } }
        for p in self.pieces.iter_mut().filter(|p| !p.live) { if let Some(o) = p.out { for (s, v) in p.s.iter_mut().zip(o) { s.t = v; } } else { p.s[0].t = cx; p.s[1].t = cy; } p.s[3].t = 0.0; p.wait = 0.0; }
        self.dirty = true;
        self.touch(e);
    }
    /// Width of the chat column.
    /// How far from the middle of the dot a card starts. The soft cat is long, and the tails of two others reach out toward the card.
    fn beside(&self, e: &Env) -> f64 { if matches!(e.face(), "soft_cat" | "cat" | "black_cat") { 53.0 } else { 36.0 } }
    /// The list is the history of what was copied.
    pub fn clips(&self) -> bool { self.mode == List && self.list.first().is_some_and(|l| l.2 .0 == ":clip") }
    fn width(&self, e: &Env) -> f64 { let cx = self.centre(self.at).0; ((cx - 10.0).max(self.w - cx - 10.0) + 2.0 - self.beside(e)).min(if self.clips() { 380.0 } else if matches!(self.mode, One | Ask | Unlock) { 320.0 } else { 300.0 }) }

    /// Decides which pieces are out. Ones that stay glide to their new place, the rest fold back into the dot.
    pub fn area(&mut self, e: &Env) {
        let mut l: Vec<(String, Look)> = vec![];
        let q = self.q.trim().to_string();
        if self.open && matches!(self.mode, Fan | Chat) { self.mode = if self.q.is_empty() && self.talk.is_empty() && self.pre.is_empty() { Fan } else { Chat }; }
        let cw = self.width(e);
        let say = |items: Vec<Item>, wide: bool| Look { shape: Shape::Say, items, width: wide.then_some(cw), max: cw, tail: 0, lit: false, up: 0 };
        let mine = |items: Vec<Item>, wide: bool| Look { shape: Shape::Mine, items, width: wide.then_some(cw), max: cw, tail: 0, lit: false, up: 0 };
        self.hits.clear();
        if self.open || self.peek { match self.mode {
            Fan => l = self.blades(e),
            Vol => l = self.mixer(e),
            Quiet => l.push(("none".into(), say(vec![Item::new(Kind::Text, "", if e.st["notifications"]["mine"] == true || e.st["notifications"]["mirror"] == true { "No messages. All quiet." } else { "Another program shows your messages at the moment." })], false))),
            Net => l = self.networks(e),
            Blue => l = self.devices(e),
            Msg => l = self.messages(e),
            Cal => { if self.tones > 0 { (self.tones, self.s[P5].c) = (0, 0.0); } l = self.days() }
            Clip => l = self.copied(e),
            Media => l = self.player(e),
            // The person comes back to a locked screen.
            Unlock if e.locked => {
                let u = &e.st["lock"];
                let (busy, note) = (u["busy"] == true, u["note"].as_str().unwrap_or(""));
                l.push(("typing".into(), mine(vec![self.typing(if busy { "Checking\u{2026}" } else { "Password" })], true)));
                let mut v = vec![lock(e, format!("since {}", u["since"].as_str().unwrap_or("just now")), "Locked".into(), !note.is_empty())];
                if !note.is_empty() { v.push(Item { warn: true, ..Item::new(Kind::Text, "", note) }); }
                l.push(("reply".into(), say(v, true)));
            }
            Unlock => {
                let u = &e.st["unlock"];
                let (s, busy) = (|k: &str| u[k].as_str().unwrap_or("").to_string(), u["busy"] == true);
                let hint = if busy { "Checking\u{2026}".into() } else if u["other"] == true { format!("Password of {}", s("user")) } else if u["extra"]["fresh"] == true { if self.first.is_some() { "The same again" } else { "New password" }.into() } else { "Password".into() };
                let x = &u["extra"];
                if x["confirm"] != true { l.push(("typing".into(), mine(vec![self.typing(&hint)], true))); }
                // The lock says that a password is wanted, so the words only say what for.
                let (what, more) = brief(x["title"].as_str().unwrap_or(""), &s("text"));
                let by = if s("program").is_empty() { String::new() } else { format!("Asked by {}", s("program")) };
                let mut v = vec![lock(e, [more, by].into_iter().filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n"), what, !s("note").is_empty() || !self.oops.is_empty())];
                if !self.oops.is_empty() { v.push(Item { warn: true, ..Item::new(Kind::Text, "", self.oops) }); }
                if !s("note").is_empty() { v.push(Item { warn: true, ..Item::new(Kind::Text, "", s("note")) }); }
                if let Some(t) = x["choice"]["text"].as_str() { v.push(Item::new(Kind::Row, if self.tick { "@ticked" } else { "@box" }, t).act(":tick", Value::Null)); }
                if x["confirm"] == true && !busy { for (kind, k, yes) in [(Kind::Gold, "no", false), (Kind::Button, "yes", true)] { v.push(Item::new(kind, "", x[k].as_str().unwrap_or("")).act(":sure", json!(yes))); } }
                l.push(("reply".into(), say(v, true)));
            }
            Peek => if let Some(n) = notes(e).last() {
                l.push(note(n, e, 2, (self.width(e) - 60.0).min(300.0)));
                let mut acts = answers(n);
                // Three buttons fit. Dismiss always stays, and the message itself leads to the rest.
                let last = acts.pop();
                if acts.len() > 2 && acts[0].text == "Open" { acts.remove(0); }
                acts.truncate(2);
                for (k, i) in acts.into_iter().chain(last).enumerate() { l.push((format!("x{k}"), pill(vec![i], 112.0))); }
            },
            One => if let Some(n) = notes(e).iter().find(|n| n["id"] == self.one) {
                let mut v = vec![Item::new(Kind::Text, "", n["body"].as_str().unwrap_or("")).note(heading(n))];
                v.extend(answers(n).into_iter().map(|i| Item { kind: Kind::Button, icon: String::new(), ..i }));
                l.push((format!("n{}", self.one), say(v, true)));
            },
            Pass => {
                l.push(("typing".into(), mine(vec![self.typing("Password")], true)));
                l.push(("reply".into(), say(vec![lock(e, self.prompt.clone(), self.who.clone(), false)], true)));
            }
            Ask => if let Some(a) = e.asks().iter().find(|a| a["approval"] == true) {
                l.push((format!("a{}", a["id"]), say(vec![Item::new(Kind::Text, "", a["text"].as_str().unwrap_or("")), Item::new(Kind::Gold, "", "Deny").act(":answer", json!({ "id": a["id"], "choice": -1 })), Item::new(Kind::Button, "", "Allow once").act(":answer", json!({ "id": a["id"], "choice": 1 }))], true)));
            },
            List => {
                let clip = self.clips();
                if clip || !q.is_empty() || !self.pre.is_empty() { l.push(("typing".into(), mine(vec![self.typing(&if clip { format!("Search {} copied things", self.list.len()) } else { String::new() })], true))); }
                let low = q.to_lowercase();
                let found: Vec<usize> = (0..self.list.len()).filter(|i| low.split_whitespace().all(|w| self.list[*i].1.to_lowercase().contains(w))).collect();
                self.sel = self.sel.min(found.len().saturating_sub(1));
                let from = self.sel.saturating_sub(3).min(found.len().saturating_sub(7));
                let mut v = vec![];
                if !self.prompt.is_empty() { v.push(Item::new(Kind::Text, "", self.prompt.clone())); }
                for (n, i) in found.iter().enumerate().skip(from).take(7) { let (ic, t, a) = &self.list[*i]; let ic = if a.0 != ":tick" { ic } else if self.tick { "@ticked" } else { "@box" }; v.push(Item::new(if n == self.sel { Kind::Sel } else { Kind::Row }, ic, t.clone()).act(&a.0, a.1.clone())); if clip { v.last_mut().unwrap().at = if n == self.sel { 4 } else { 1 }; } }
                if found.is_empty() { v.push(Item::new(Kind::Text, "", "Nothing matches.")); }
                l.push(("reply".into(), say(v, true)));
            }
            Chat => {
                l.push(("typing".into(), mine(vec![self.typing("Anything else?")], true)));
                if !q.is_empty() {
                    if let Some(v) = launcher::sum(&q) { l.push(("reply".into(), say(vec![Item::new(Kind::Text, "", format!("That’s {v}."))], false))); }
                    else {
                        self.hits = launcher::hits(&q, &e.apps, &e.st, !self.past.is_empty());
                        self.sel = self.sel.min(self.hits.len().saturating_sub(1));
                        let v = self.hits.iter().enumerate().map(|(i, h)| Item::new(if i == self.sel { Kind::Sel } else { Kind::Row }, &h.icon, h.ask.clone()).note(if i == self.sel { "Enter" } else { "" }).act(":row", json!(i))).collect();
                        l.push(("reply".into(), say(v, true)));
                    }
                }
                for (id, u, d) in self.talk.iter().rev().take(if q.is_empty() { 2 } else { 1 }) {
                    l.push((format!("d{id}"), say(vec![Item::new(Kind::Text, "", if d.is_empty() { "…".into() } else { d.clone() })], false)));
                    l.push((format!("u{id}"), mine(vec![Item::new(Kind::Text, "", u.clone())], false)));
                }
            }
        } }
        let mut old = std::mem::take(&mut self.pieces);
        for (id, mut look) in l {
            let mut p = match old.iter().position(|p| p.id == id) { Some(i) => old.remove(i), None => Piece { id, look: look.clone(), sprite: None, key: (None, 0, 0, false, 0), live: true, side: -1.0, s: Default::default(), wait: 0.0, new: true, idx: 0, out: None } };
            look.tail = p.look.tail;
            if p.look != look { p.look = look; p.sprite = None; }
            // A piece that was folding away and is wanted again turns around where it is.
            p.live = true;
            self.pieces.push(p);
        }
        for mut p in old { p.live = false; self.pieces.push(p); }
    }
    fn typing(&self, hint: &str) -> Item {
        // A password is never drawn, only how long it is.
        let f = |s: &str| if matches!(self.mode, Pass | Unlock) { "\u{2022}".repeat(s.chars().count()) } else { s.to_string() };
        let (a, b) = (f(&self.q[..self.cur]) + &f(&self.pre), f(&self.q[self.cur..]));
        let mut i = Item::new(Kind::Typing, "", format!("{a}{b}")).note(hint);
        i.at = a.len();
        i
    }
    /// The place in a list of `n` blades that lies most level when the fan faces `mid`, because that is the easiest one to read: the highest
    /// one in an upper corner, the lowest one in a lower corner, the middle one at the side.
    fn level(&self, n: usize, mid: f64) -> usize {
        let (step, half) = (match self.mode { Msg => 22.5, Clip => 20.0, _ => 18.5 } * DEG, (n.saturating_sub(1) / 2) as f64);
        let lean = |i: usize| (((mid + down(mid) * (i as f64 - half) * step).sin().abs() * 50.0).round() as i64, (i as f64 - half).abs() as i64);
        (0..n).min_by_key(|i| lean(*i)).unwrap_or(0)
    }
    /// From the lowest blade the list goes on upward, so there the way up is the way on.
    pub fn upward(&self) -> bool { self.sub() && 2 * self.lead + 1 > self.pieces.iter().filter(|p| p.live).count() }
    /// The fan had to face another way than expected, so another blade is the level one now.
    pub fn askew(&self) -> bool { self.open && self.sub() && self.lead != self.level(self.pieces.iter().filter(|p| p.live).count(), self.mid) }
    /// A list fan is a wheel. The chosen blade stays in its place, the level one, and the list turns through it, its end meeting its start.
    /// `start` is the chosen one until somebody turns it. The first `items` after `skip` are counted at the dot.
    fn wheel(&mut self, mut all: Vec<(String, Look)>, start: usize, skip: usize, items: usize) -> Vec<(String, Look)> {
        let n = all.len();
        let found = all.iter().position(|x| x.0 == self.mid_id);
        // One that is missing for a moment, while the list loads, stays chosen.
        let keep = found.is_none() && self.step_by == 0 && !self.mid_id.is_empty();
        let at = match found { Some(i) => i, None if self.lit => self.mid_at.min(n - 1), None => start.min(n - 1) };
        self.spun = std::mem::take(&mut self.step_by);
        let at = (at as i64 + self.spun).rem_euclid(n as i64) as usize;
        if self.lit { if !keep { self.mid_id = all[at].0.clone(); } all[at].1.lit = true; }
        self.mid_at = at;
        let show = n.min(self.room());
        self.flash = if n > show && (skip..skip + items).contains(&at) { format!("{}/{items}", at - skip + 1) } else { String::new() };
        let (hx, vy) = self.faces(self.centre(self.at));
        self.lead = self.level(show, self.hold.filter(|h| h.0.0 == self.mode).map_or(vy.atan2(hx), |h| h.1.0));
        let up = 2 * self.lead + 1 > show;
        // From here on places count from the top. On the way up a step on moves the blades down, not up.
        if up { self.spun = -self.spun; }
        let mut all: Vec<_> = all.into_iter().map(Some).collect();
        (0..show).map(|k| { let far = (k as i64 - self.lead as i64) * if up { -1 } else { 1 }; all[(at as i64 + far).rem_euclid(n as i64) as usize].take().unwrap() }).collect()
    }
    /// How many blades of a list are out: seven at an edge, five in a corner and near one, where seven would only fit when small.
    fn room(&self) -> usize {
        let (cx, cy) = self.centre(self.at);
        let near = |far: f64| (cx < far || cx > self.w - far, cy < far || cy > self.h - far);
        let ((x, y), (wx, wy)) = (near(168.0), near(300.0));
        if x && wy || y && wx { 5 } else { 7 }
    }
    /// The size of the row of small buttons. In a list it stays as large as the blades leave room for, or a cat would lie on it.
    fn hub(&self) -> f64 { if self.sub() && self.s[P3].t == 0.0 { self.g.max(((138.0 * self.g - 4.0) / 104.0).min(0.92)) } else { self.g } }
    /// The calendar: the month between two arrows, and a card for the chosen day. The days themselves are the ring.
    fn days(&self) -> Vec<(String, Look)> {
        const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
        const DAYS: [&str; 7] = ["Thursday", "Friday", "Saturday", "Sunday", "Monday", "Tuesday", "Wednesday"];
        let (year, month, d) = date(self.day);
        let far = match self.day - today() { 0 => "Today".into(), 1 => "Tomorrow".into(), -1 => "Yesterday".into(), n if n > 0 => format!("In {n} days"), n => format!("{} days ago", -n) };
        let turn = |g: &str, by: i64| Item::new(Kind::Key, g, "").act(":month", json!(by));
        vec![("month".into(), pill(vec![Item { kind: Kind::Month, ..turn("@left", -1) }, Item::new(Kind::Text, "", format!("{} {year}", MONTHS[month as usize - 1])), turn("@right", 1)], CARD)),
            ("day".into(), Look { shape: Shape::Say, width: Some(CARD), ..pill(vec![Item::new(Kind::Text, "", far).note(format!("{} {d}", DAYS[self.day.rem_euclid(7) as usize]))], CARD) })]
    }
    /// The volume of everything, or of one program.
    fn mixer(&mut self, e: &Env) -> Vec<(String, Look)> {
        let l = e.sounds();
        let at = l.iter().position(|s| s.id == self.who).unwrap_or(0);
        self.who = l[at].id.clone();
        if self.tones == 0 { self.s[P5].c = 0.0; }
        // A program came or went: the chosen one stays on top, and the ring does not spin for it.
        if self.tones != l.len() || self.day.rem_euclid(l.len() as i64) != at as i64 { (self.tones, self.day) = (l.len(), at as i64); self.s[D] = Spring { c: at as f64, v: 0.0, t: at as f64 }; }
        let s = &l[at];
        let name = if s.name.chars().count() > 15 { s.name.chars().take(14).chain(['\u{2026}']).collect() } else { s.name.clone() };
        let turn = |g: &str, by: i64| Item::new(Kind::Key, g, "").act(":louder", json!(by));
        vec![("sound".into(), pill(vec![Item { kind: Kind::Month, ..turn("@minus", -5) }, Item { at: s.level.max(0) as usize, warn: s.muted, ..Item::new(Kind::Text, "", if s.muted { format!("{name}  muted") } else { format!("{name}  {}%", s.level) }).act(":bar", Value::Null) }, turn("@plus", 5)], CARD))]
    }
    /// Turns the ring of sounds.
    pub fn turn_to(&mut self, e: &Env, day: i64) { let l = e.sounds(); self.day = day; self.who = l[day.rem_euclid(l.len() as i64) as usize].id.clone(); }
    /// The step around the ring that ends at one of its sounds, the short way.
    pub fn nearest(&self, i: i64) -> i64 { let n = self.tones.max(1) as i64; self.day + (i - self.day + n / 2).rem_euclid(n) - n / 2 }
    /// The same day of another month, or its last day if it is shorter.
    pub fn month(&mut self, by: i64) {
        let (y, m, d) = date(self.day);
        self.pick((days(y, m + by, 1) + d - 1).min(days(y, m + by + 1, 1) - 1));
    }
    /// Chooses a day, within a few hundred years.
    pub fn pick(&mut self, day: i64) { self.day = day.clamp(today() - 99_999, today() + 99_999); }
    fn copied(&mut self, e: &Env) -> Vec<(String, Look)> {
        let l: Vec<_> = match &e.clips {
            Value::Array(a) if a.is_empty() => vec![("none".into(), pill(vec![Item::new(Kind::Text, "@clip", "Nothing copied yet")], 200.0))],
            Value::String(why) => vec![("none".into(), pill(vec![Item { warn: true, ..Item::new(Kind::Text, "@clip", "No history").note(why.clone()) }], 200.0))],
            _ => return vec![],
        };
        let n = l.len();
        self.wheel(l, 0, 0, n)
    }
    /// The player: its track, the buttons, and other players to change to. The place in the track is on the dial and at the dot.
    fn player(&mut self, e: &Env) -> Vec<(String, Look)> {
        let pill = |v: Vec<Item>| pill(v, 190.0);
        if e.tunes.is_null() { return vec![]; }
        let Some(p) = e.tune(&self.who) else { self.flash.clear(); return vec![("none".into(), pill(vec![Item::new(Kind::Text, "@play", "Nothing is playing")]))] };
        let s = |p: &Value, k: &str| p[k].as_str().unwrap_or("").to_string();
        let name = |p: &Value| if s(p, "title").is_empty() { s(p, "name") } else { s(p, "title") };
        let (at, len) = e.played(p);
        self.flash = span(self.seek.map_or(at, |k| k * len));
        let (id, on) = (json!({ "player": p["player"] }), p["playing"] == true);
        self.who = s(p, "player");
        let about = [s(p, "artist"), if len > 0.0 { span(len) } else { String::new() }].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("  ");
        let app = |p: &Value| apps::icon_for(&e.apps, &if s(p, "icon").is_empty() { s(p, "name") } else { s(p, "icon") });
        let art = s(p, "art");
        let track = if art.starts_with('/') { Item { at: 52, ..Item::new(Kind::Cover, &art, name(p)) } } else { Item { at: 1, ..Item::new(Kind::Note, &app(p), name(p)) } };
        let key = |g: &str, a: &str| Item::new(Kind::Key, g, "").act(a, id.clone());
        let mut l = vec![("track".into(), pill(vec![track.note(about).act("media.toggle", id.clone())])),
            ("keys".into(), pill(vec![key("@prev", "media.previous"), key(if on { "@pause" } else { "@play" }, "media.toggle"), key("@next", "media.next")]))];
        for o in e.tunes.as_array().into_iter().flatten().filter(|o| o["player"] != p["player"]).take(3) { l.push((format!("p{}", s(o, "player")), pill(vec![Item::new(Kind::Text, &app(o), name(o)).note(s(o, "name")).act(":tune", o["player"].clone())]))); }
        l
    }
    fn networks(&mut self, e: &Env) -> Vec<(String, Look)> {
        let on = e.st["network"]["wifi"] == true;
        let mut l = vec![("switch".to_string(), pill(vec![Item::new(Kind::Text, "@power", if on { "Turn Wi-Fi off" } else { "Turn Wi-Fi on" }).act("network.set_wifi", json!({ "on": !on }))], 112.0))];
        if !on { return self.wheel(l, 0, 0, 0); }
        let Some(all) = e.nets.as_array().filter(|a| !a.is_empty()) else { l.push(("wait".into(), pill(vec![Item::new(Kind::Text, "@wifi", "Looking\u{2026}")], 112.0))); return self.wheel(l, 1, 1, 0) };
        l.extend(all.iter().map(|n| {
            let (name, up) = (n["name"].as_str().unwrap_or(""), n["connected"] == true);
            let bars = match n["strength"].as_u64().unwrap_or(0) { 60.. => "@wifi", 30.. => "@wifi2", _ => "@wifi1" };
            let (note, alt) = match n["needs"].as_str() { _ if up => ("Connected", "Disconnect"), Some("password") => ("", "Connect"), Some("setup") => ("", "Needs a login"), _ if n["saved"] == true => ("Saved", "Connect"), _ => ("Open", "Connect") };
            e.entry(format!("w:{name}"), Item::new(if up { Kind::On } else { Kind::Text }, bars, name).note(note).alt(alt).act(":net", n.clone()))
        }));
        let n = l.len() - 1;
        self.wheel(l, 1, 1, n)
    }
    fn devices(&mut self, e: &Env) -> Vec<(String, Look)> {
        let on = e.st["bluetooth"]["on"] == true;
        let mut l = vec![("switch".to_string(), pill(vec![Item::new(Kind::Text, "@power", if on { "Turn Bluetooth off" } else { "Turn Bluetooth on" }).act("bluetooth.set_power", json!({ "on": !on }))], 112.0))];
        if !on { return self.wheel(l, 0, 0, 0); }
        let Some(all) = e.blues.as_array().filter(|a| !a.is_empty()) else { l.push(("wait".into(), pill(vec![Item::new(Kind::Text, "@bt", "Looking\u{2026}")], 112.0))); return self.wheel(l, 1, 1, 0) };
        l.extend(all.iter().map(|d| {
            let (kind, up) = (d["kind"].as_str().unwrap_or(""), d["connected"] == true);
            let icon = if kind.starts_with("audio") { "@phones" } else if kind == "input-mouse" { "@mouse" } else if kind.starts_with("input") { "@keys" } else if kind == "phone" { "@phone" } else { "@bt" };
            let note = if up { d["battery"].as_u64().map_or("Connected".to_string(), |b| format!("Connected, {b}%")) } else if d["paired"] == true { "Paired".into() } else { "New".into() };
            e.entry(format!("b:{}", d["address"].as_str().unwrap_or("")), Item::new(if up { Kind::On } else { Kind::Text }, icon, d["name"].as_str().unwrap_or("")).note(note).alt(if up { "Disconnect" } else if d["paired"] == true { "Connect" } else { "Pair" }).act(":blue", d.clone()))
        }));
        let n = l.len() - 1;
        self.wheel(l, 1, 1, n)
    }
    fn messages(&mut self, e: &Env) -> Vec<(String, Look)> {
        let l = notes(e);
        if l.is_empty() { return vec![]; }
        let mut v: Vec<_> = l.iter().rev().map(|n| note(n, e, 1, 210.0)).collect();
        if l.len() > 1 { v.push(("clear".into(), pill(vec![Item::new(Kind::Text, "@close", format!("Dismiss all {}", l.len())).act("notification.clear", json!({}))], 112.0))); }
        self.wheel(v, 0, 0, l.len())
    }
    /// The blades carry the groups of a normal bar: window, media, meters, date, tools, tray.
    fn blades(&self, e: &Env) -> Vec<(String, Look)> {
        let pill = |items: Vec<Item>| pill(items, 112.0);
        let mut l = vec![];
        let w = &self.desk["window"];
        let class = w["app"].as_str().unwrap_or("");
        let first = if class.is_empty() { Item::new(Kind::Text, "@app", "Desktop") } else {
            let name = e.apps.iter().find(|a| a.class == class.to_lowercase() || a.id.eq_ignore_ascii_case(class)).map_or(class, |a| &a.name);
            Item::new(Kind::Text, &apps::icon_for(&e.apps, class), name).note(w["title"].as_str().filter(|t| *t != name).unwrap_or(""))
        };
        l.push(("window".into(), pill(vec![first])));
        let notes = notes(e);
        if let Some(n) = notes.last() { l.push(("notes".into(), pill(vec![Item::new(Kind::Text, "@bell", heading(n).replace('\n', " ")).note(if notes.len() > 1 { format!("and {} more", notes.len() - 1) } else { String::new() }).act(":bell", Value::Null)]))); }
        let m = &e.st["media"];
        if !m.is_null() { l.push(("media".into(), pill(vec![Item::new(Kind::Text, if m["playing"] == true { "@pause" } else { "@play" }, m["title"].as_str().filter(|t| !t.is_empty()).unwrap_or("Media")).note(m["artist"].as_str().unwrap_or("")).act(":media", Value::Null)]))); }
        let s = &e.load;
        let meters = [("CPU", "cpu"), ("RAM", "memory"), ("Swap", "swap")].map(|(n, k)| Item::new(Kind::Meter, "", format!("{}%", s[k])).note(n)).to_vec();
        l.push(("meters".into(), pill(meters)));
        l.push(("date".into(), pill(vec![Item::new(Kind::Text, "@cal", short_date()).act(":cal", Value::Null)])));
        let dark = e.st["theme"]["dark"] == true;
        l.push(("tools".into(), pill(vec![Item::new(Kind::Key, "@snip", "").act(":snip", Value::Null), Item::new(Kind::Key, "@clip", "").act(":clips", Value::Null), Item::new(if dark { Kind::KeyOn } else { Kind::Key }, "@moon", "").act("theme.set_dark", json!({ "on": !dark })), Item::new(Kind::Key, "@power", "").act(":power", Value::Null)])));
        let none = vec![];
        let tray: Vec<Item> = e.st["tray"].as_array().unwrap_or(&none).iter().take(6).map(|i| Item::new(Kind::Key, i["icon"].as_str().unwrap_or(""), "").act(":tray", i.clone())).collect();
        if !tray.is_empty() { l.push(("tray".into(), pill(tray))); }
        l
    }
    fn sprite(&mut self, i: usize, e: &Env) {
        let runs = self.read.0 == self.pieces[i].id && self.pass(&self.pieces[i]).is_some();
        let p = &mut self.pieces[i];
        let hover = match &self.hover { Hover::Piece(id, n) if *id == p.id => Some(*n), _ => None };
        let turned = p.look.shape == Shape::Pill && !(self.mode == Peek && p.look.items[0].kind == Kind::Note);
        let mut ic = e.icons.borrow_mut();
        // With the keyboard the blade gets a frame too, because there is no pointer to show the way.
        let framed = self.keyed && hover.is_some();
        // Tools and tray icons have no text to follow. They are easier to read upright, whichever way the blade leans.
        let up = if matches!(&*p.id, "tools" | "tray") { -p.s[2].t.round() as i32 } else { 0 };
        let key = (hover, e.theme.age * 2 + framed as u32, ic.age, runs, up);
        if p.sprite.is_none() || p.key != key { p.sprite = sprite(&Look { lit: p.look.lit || framed, up, ..p.look.clone() }, &e.theme, &mut ic, hover, self.scale * if turned { 2.0 } else { 1.0 }, runs); p.key = key; }
    }
    /// The blade to read: the one under the pointer, or the chosen one in the middle of a list.
    fn facing(&self) -> Option<&Piece> {
        if !self.open { return None; }
        let p = match &self.hover { Hover::Piece(id, _) => self.pieces.iter().find(|p| p.live && p.id == *id), _ => self.pieces.iter().find(|p| self.sub() && p.live && p.idx == self.lead) };
        p.filter(|p| p.look.shape == Shape::Pill)
    }
    /// The part of the fan's surface that a blade covers, turned as it is.
    fn bounds(&self, p: &Piece) -> Option<[f64; 4]> {
        let (s, k, (sin, cos)) = (p.sprite.as_ref()?, (0.35 + 0.65 * p.s[3].c) * self.g, (p.s[2].c * DEG).sin_cos());
        let left = if p.side < 0.0 { -s.w } else { 0.0 };
        let all = [(left, -0.5), (left + s.w, -0.5), (left, 0.5), (left + s.w, 0.5)].map(|(x, y)| { let (x, y) = (x * k, y * s.h * k); (p.s[0].c - self.org.0 + x * cos - y * sin, p.s[1].c - self.org.1 + x * sin + y * cos) });
        let (l, u) = all.iter().fold((f64::MAX, f64::MAX), |m, v| (m.0.min(v.0), m.1.min(v.1)));
        let (r, d) = all.iter().fold((f64::MIN, f64::MIN), |m, v| (m.0.max(v.0), m.1.max(v.1)));
        Some([l - 2.0, u - 2.0, r - l + 4.0, d - u + 4.0])
    }
    /// Where the long lines of a blade are: how far they have moved, and when the next picture is due. They pass by twice and then rest.
    fn pass(&self, p: &Piece) -> Option<(f64, u64)> {
        let (over, t) = (p.sprite.as_ref()?.over, self.read.1.elapsed().as_secs_f64() - 0.9);
        let go = over / 60.0;
        let round = go + 1.4 + 0.4 + 1.6;
        if over < 1.0 || t < 0.0 || t > 2.0 * round - 1.6 { return None; }
        let (u, ms) = (t % round, |s: f64| (s * 1000.0) as u64 + 5);
        Some(if u < go { (u * 60.0, 33) } else if u < go + 1.4 { (over, ms(go + 1.4 - u)) } else if u < round - 1.6 { let q = (round - 1.6 - u) / 0.4; (over * q * q * (3.0 - 2.0 * q), 33) } else { (0.0, ms(round - u)) })
    }
    /// Follows what is chosen, and says when to draw again for it.
    fn reading(&mut self) -> Option<u64> {
        let id = self.facing().map(|p| p.id.clone()).unwrap_or_default();
        if id != self.read.0 { self.read = (id, Instant::now()); }
        let p = self.facing().filter(|p| p.sprite.as_ref().is_some_and(|s| s.over >= 1.0))?;
        let t = self.read.1.elapsed().as_millis() as u64;
        // One more picture at the end puts the dots back.
        if t < 900 { Some(905 - t) } else { self.pass(p).map(|x| x.1).or(p.key.3.then_some(5)) }
    }

    fn step(&mut self, dt: f64) -> bool {
        let mut busy = self.shake > 0.0;
        self.shake = (self.shake - dt).max(0.0);
        // The tip of the tail follows the rest of it, a little late and a little too far.
        self.s[TIP].t = self.s[W].c;
        for k in 0..N { busy |= self.s[k].step(match k { B => 46.0, M => 13.0, D => 16.0, W => 11.0, TIP => 12.0, G => if self.s[G].t > 0.0 { 9.0 } else { 20.0 }, PROP.. => 16.0, _ => self.om }, match k { G => if self.s[G].t > 0.0 { 1.5 } else { 2.0 }, W => 0.45, TIP => 0.6, PROP.. => 1.1, _ => 2.0 }, dt, match k { B | PROP.. => 0.02, W | TIP => 0.04, G => 0.001, P1..=D => 0.002, _ => 0.05 }); }
        for p in &mut self.pieces {
            if p.wait > 0.0 { p.wait -= dt; busy = true; continue }
            let (om, damp) = if p.live { (27.0, 1.75) } else { (34.0, 2.0) };
            for k in 0..4 { busy |= p.s[k].step(om, damp, dt, if k == 3 { 0.004 } else { 0.06 }); }
        }
        self.pieces.retain(|p| p.live || p.s[3].c > 0.04);
        if !self.round() && [X, Y].iter().all(|k| self.s[*k].c == self.s[*k].t) { self.away = false; }
        busy
    }

    /// One frame. Called when something changed or the compositor is ready for the next picture.
    pub fn tick(&mut self, e: &Env) {
        let slide = self.slide && !self.dirty;
        (self.dirty, self.slide) = (false, false);
        if !self.dot.as_ref().is_some_and(|d| d.ready) { return; }
        let begin = Instant::now();
        let shown = self.open || self.peek || self.roll;
        if shown && self.fan.is_none() {
            let (cx, cy) = (self.s[X].c, self.s[Y].c);
            let full = self.open || self.peek;
            // The large avatar on the wallpaper needs more room than the small one at the edge.
            let q = if full { REACH } else if self.s[G].c > 0.02 { LARGE } else { WHEEL };
            // It has to reach to where the dot is going as well, or the dot would leave it on the way and disappear.
            // From the wallpaper that is its place at the edge, though it only hears so once the workspaces have stopped turning.
            let (tx, ty) = if self.perch && !full { self.centre(self.home) } else { (self.s[X].t, self.s[Y].t) };
            let k = if full { REACH } else { WHEEL };
            let (x0, y0) = ((cx - q).min(tx - k).max(0.0).floor(), (cy - q).min(ty - k).max(0.0).floor());
            let (x1, y1) = ((cx + q).max(tx + k).min(self.w), (cy + q).max(ty + k).min(self.h));
            self.org = (x0, y0);
            self.fan = Some(Surf::new(&e.g, Id(self.id, Part::Fan, e.serial()), &self.out, Some((x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32)), self.open && !e.locked));
            self.touch(e);
            return;
        }
        if self.fan.as_ref().is_some_and(|f| !f.ready) { return; }
        let dt = if self.run { (begin - self.last).as_secs_f64().min(0.034) } else { 0.016 };
        self.last = begin;
        let next = self.reading();
        for i in 0..self.pieces.len() { if self.pieces[i].live { self.sprite(i, e); } }
        if let Some(ms) = next { e.later(self.id, ms, T::Read); }
        let moving = self.step(dt);
        self.run = moving;
        let done = !shown && self.pieces.is_empty() && [P1, P2, P3, P4, P5].iter().all(|k| self.s[*k].c == 0.0);
        if let Some(mut f) = self.fan.take() {
            if !done {
                if let Some(b) = self.facing().filter(|_| slide && !moving).and_then(|p| self.bounds(p)) {
                    self.slide = !f.patch(&e.g, self.scale, b, |cr| self.draw_fan(cr, e));
                    if self.slide { e.later(self.id, 16, T::Read); self.slide = false; }
                    self.fan = Some(f);
                    return self.count(begin);
                }
                let ok = f.paint(&e.g, self.scale, moving, None, |cr| { cr.translate(self.sway(), 0.0); self.draw_fan(cr, e) });
                self.waiting = ok && moving;
                self.dirty = !ok;
                self.fan = Some(f);
                // The fan draws the dot as well. Once that one moves away or swings its tail, the resting one below would show as a second one.
                if ok && !self.drawn.0.is_empty() && (e.cat() || self.s[G].c > 0.0 || (self.s[X].c.round() as i32 - BOX / 2, self.s[Y].c.round() as i32 - BOX / 2) != self.posted) {
                    if let Some(d) = &mut self.dot { if d.paint(&e.g, self.scale, false, Some(SPOT), |_| {}) { self.drawn.0.clear(); } }
                }
                self.count(begin);
                return;
            }
            // The small surface takes over first, so the dot never disappears for a frame.
            self.drawn.0.clear();
            self.draw_small(e, moving);
            drop(f);
            for p in &mut self.pieces { p.sprite = None; }
            unsafe { libc::malloc_trim(0); }
            self.waiting = moving;
            self.count(begin);
            return;
        }
        self.waiting = self.draw_small(e, moving) && moving;
        // Nothing visible changed, so no frame was asked for. Try again soon instead of stopping halfway.
        if moving && !self.waiting { e.later(self.id, 16, T::Again); }
        self.count(begin);
    }
    /// Shakes its head, with the card: that was wrong, or the card wants an answer first.
    pub fn nope(&mut self) { self.shake = SHAKE; self.dirty = true; }
    fn sway(&self) -> f64 { 6.0 * self.shake / SHAKE * ((SHAKE - self.shake) * 2.0 * PI * 7.0).sin() }
    fn count(&mut self, t: Instant) { self.frames += 1; self.cost += t.elapsed().as_secs_f64() * 1000.0; }
    /// The dot at rest or on the move. Moving it only sends a new position, the picture stays the same.
    fn draw_small(&mut self, e: &Env, frame: bool) -> bool {
        let Some(mut d) = self.dot.take() else { return false };
        let at = (self.s[X].c.round() as i32 - BOX / 2, self.s[Y].c.round() as i32 - BOX / 2);
        let moved = at != self.posted;
        if moved { d.shift(at.0, at.1); self.posted = at; }
        let tail = if e.cat() { [self.s[W].c, self.s[TIP].c, self.tail(), self.s[PROP].c, self.s[PROP + 1].c, self.s[PROP + 2].c, self.s[PERK].c] } else { [0.0; 7] }.map(|v| (v * 100.0).round() as i32);
        let look = (self.s[R..=B].iter().map(|s| (s.c * 20.0).round() as i32).chain(tail).chain([e.drain().unwrap_or(-1) as i32, (self.s[G].c * 2000.0).round() as i32]).collect::<Vec<_>>(), self.label(e), e.theme.age * 2 + self.red(e) as u32);
        let mut sent = true;
        if look != self.drawn {
            if !self.held { d.region(&e.g, &[self.spot_box(e)]); }
            sent = d.paint(&e.g, self.scale, frame, Some(self.patch(e)), |cr| self.draw_dot(cr, e, BOX as f64 / 2.0, BOX as f64 / 2.0));
            if sent { self.drawn = look } else { self.dirty = true; d.commit(&e.g, frame); sent = true; }
        } else if moved { d.commit(&e.g, frame); } else { sent = false; }
        self.dot = Some(d);
        sent
    }
    /// Which part of the fan surface takes clicks: all of it while open, only the pieces for a message that came by itself.
    pub fn touch(&self, e: &Env) {
        let Some(f) = &self.fan else { return };
        if self.open { return f.region(&e.g, &[[0, 0, f.w, f.h]]); }
        // The workspace wheel is only for looking at. Clicks and drags go to the dot below it.
        if !self.peek { return f.region(&e.g, &[]); }
        let (cx, cy) = (self.s[X].t - self.org.0, self.s[Y].t - self.org.1);
        let mut r = vec![[cx as i32 - 26, cy as i32 - 26, 52, 52]];
        for p in self.pieces.iter().filter(|p| p.live) { if let Some(s) = &p.sprite {
            // A blade may lie at any angle, so it is covered with a row of squares.
            let (a, half) = (p.s[2].t * DEG, s.h / 2.0);
            let n = ((s.w - s.h) / (s.h / 2.0)).ceil().max(0.0);
            for k in 0..=n as i32 {
                let q = (half + if n > 0.0 { k as f64 * (s.w - s.h) / n } else { 0.0 }) * p.side;
                r.push([(p.s[0].t - self.org.0 + a.cos() * q - half) as i32, (p.s[1].t - self.org.1 + a.sin() * q - half) as i32, s.h as i32, s.h as i32]);
            }
        } }
        f.region(&e.g, &r);
    }
    /// Which side the cat's tail is on: the one facing into the screen. It swings over while the dot crosses the middle.
    pub fn tail(&self) -> f64 { ((self.w / 2.0 + 60.0 - self.s[X].c) / 30.0).clamp(-1.0, 1.0) }
    /// The cat moves its tail. The spring lets it swing out.
    pub fn wag(&mut self, e: &Env) { if e.cat() && !e.asleep { self.s[W].v = 8.0; self.dirty = true; } }
    /// While it thinks it looks around, up and to one side and then the other. While it talks it nods, and looks at what it says.
    pub fn muse(&mut self, e: &Env) {
        let to = if self.s[X].c > self.w / 2.0 { -4.5 } else { 4.5 };
        self.look = match self.mull { 1 => (if self.look.0 * to > 0.0 { -0.6 * to } else { to }, -4.0), _ => (to, if self.look.1 > 1.0 { -1.0 } else { 2.0 }) };
        self.aim(e, if self.mull == 1 { 9.0 } else { 20.0 });
        self.dirty = true;
    }
    /// The z of a sleeper rise, sway a little and fade away, three at a time. They have a small surface of their own, so the avatar is not drawn again for them.
    pub fn snore(&mut self, e: &Env) {
        let Some(began) = self.nap else { return };
        let t = began.elapsed().as_secs_f64();
        if self.sleepy { self.woke = None; } else if self.woke.is_none() { self.woke = Some(Instant::now()); }
        // Somebody woke it: what is still in the air goes quickly.
        let left = self.woke.map_or(1.0, |w| 1.0 - w.elapsed().as_secs_f64() / 0.25);
        let (life, gap, round) = ZZZ;
        let u = t % round;
        // After a while nobody is looking any more. The last ones still fade.
        if left <= 0.0 || self.still && u > life + 2.0 * gap || self.dot.is_none() { (self.nap, self.woke, self.zs) = (None, None, None); if let Some(d) = &self.dot { d.wl.commit(); } return; }
        if u > life + 2.0 * gap && self.sleepy { return e.later(self.id, ((round - u) * 1000.0) as u64 + 5, T::Snore); }
        let (g, to) = (self.zoom(e), if self.tail() < 0.0 { -1.0 } else { 1.0 });
        let (x0, y0) = match e.face() { "soft_cat" => (37.0, -22.0), f if f.contains("cat") => (28.0, -22.0), _ => (21.0, -18.0) };
        // Room for the whole way up.
        let (wide, tall) = (22.0, 40.0);
        if self.zs.as_ref().is_none_or(|z| z.1 != g) {
            self.zs = self.dot.as_ref().and_then(|d| Surf::part(&e.g, Id(self.id, Part::Air, e.serial()), d, (wide * g).ceil() as i32, (tall * g).ceil() as i32)).map(|s| (s, g));
        }
        let (dark, light) = (e.theme.solid, e.theme.ink);
        let (Some((s, _)), Some(d)) = (&mut self.zs, &self.dot) else { return };
        s.paint(&e.g, self.scale, false, None, |cr| {
            cr.scale(g, g); cr.translate(wide / 2.0, tall - 7.0);
            cr.set_line_cap(cairo::LineCap::Round); cr.set_line_join(cairo::LineJoin::Round);
            for n in 0..3 {
                let p = (u - n as f64 * gap) / life;
                if !(0.0..1.0).contains(&p) { continue }
                let (r, a) = (1.7 + 1.9 * p, left * (p / 0.15).min(1.0) * ((1.0 - p) / 0.5).min(1.0));
                let (x, y) = (to * 3.6 * (p * 1.5 * PI).sin(), -27.0 * (1.0 - (1.0 - p).powf(1.1)));
                // Both strokes fade as one, or the dark one would shine through.
                cr.push_group();
                for (w, c) in [(3.4, dark), (1.5, light)] {
                    cr.new_path(); cr.move_to(x - r, y - r); cr.line_to(x + r, y - r); cr.line_to(x - r, y + r); cr.line_to(x + r, y + r);
                    cr.set_line_width(w); ink(cr, c); let _ = cr.stroke();
                }
                if cr.pop_group_to_source().is_ok() { let _ = cr.paint_with_alpha(a); }
            }
        });
        let c = BOX as f64 / 2.0;
        s.shift((c + (to * x0 - wide / 2.0) * g).round() as i32, (c + (y0 - tall + 7.0) * g).round() as i32);
        d.wl.commit();
        e.later(self.id, 50, T::Snore);
    }
    fn draw_dot(&self, cr: &Context, e: &Env, cx: f64, cy: f64) {
        let (s, t) = (|k: usize| self.s[k].c, &e.theme);
        // While the computer runs on its battery, a coloured edge shows how that is doing.
        let shine = e.drain().filter(|_| s(R) > 20.0).map(|n| charge(t, n as f64));
        // On an empty screen everything is `g` times as large, and `a` says how much of the wall clock is out.
        let (g, a, face) = (self.zoom(e), (s(G) * 1.6 - 0.6).clamp(0.0, 1.0), e.face());
        if e.cat() {
            let kind = cat::Kind::of(e.face()).unwrap_or(cat::Kind::Light);
            let _ = cr.save();
            cr.translate(cx, cy);
            cr.scale(g, g);
            if a > 0.0 { wall::dial(cr, t, face, a); }
            let side = self.tail();
            // The two dials of the black cat need larger eyes.
            let eye = if kind == cat::Kind::Black { 1.0 + 0.55 * s(G) } else { 1.0 };
            let pose = cat::Pose { r: s(R).max(1.0), side, sway: [s(W), s(TIP)], eyes: [[s(AX), s(AY), s(AW) * eye, s(AH) * eye], [s(BX), s(BY), s(BW) * eye, s(BH) * eye]], open: s(B).clamp(0.12, 1.1), happy: self.wide > 0.0 && !e.asleep, iris: if self.red(e) { t.alert } else { cat::fur(t, kind).2 }, kind, props: [s(PROP), s(PROP + 1), s(PROP + 2)], perk: s(PERK).clamp(0.0, 1.3), shade: shine };
            let (half, z, u) = (SPOT as f64, self.scale, self.scale * g);
            if pose.sway == [0.0; 2] && self.s[PROP..].iter().chain(&self.s[X..=R]).all(|s| s.c == s.t) && self.s[G].c == self.s[G].t && pose.r == 26.0 {
                // The picture starts at a whole pixel of the screen, whatever the scale is. Anywhere else it would look soft.
                let from = [cx, cy].map(|v| (v * z - half * u).floor());
                let mid = [cx * z - from[0], cy * z - from[1]];
                let (mut c, key) = (self.coat.borrow_mut(), ((pose.side * 100.0) as i32, kind, t.age, [u, mid[0], mid[1], shine.map_or(-1.0, |_| e.drain().unwrap_or(0) as f64)].map(f64::to_bits), [pose.props[0], pose.props[1], pose.props[2], pose.perk]));
                if c.as_ref().is_none_or(|c| c.0 != key) {
                    let n = (2.0 * half * u).ceil() as i32 + 1;
                    *c = ImageSurface::create(Format::ARgb32, n, n).ok().map(|s| { if let Ok(q) = Context::new(&s) { q.translate(mid[0], mid[1]); q.scale(u, u); cat::coat(&q, t, &pose); } (key, s) });
                }
                if let Some((_, s)) = &*c { let _ = cr.save(); cr.scale(1.0 / u, 1.0 / u); if cr.set_source_surface(s, -mid[0], -mid[1]).is_ok() { let _ = cr.paint(); } let _ = cr.restore(); }
            } else { cat::coat(cr, t, &pose); }
            cat::eyes(cr, &pose);
            if kind == cat::Kind::Black && a > 0.0 && s(B) > 0.6 && !pose.happy && !e.asleep { wall::slits(cr, t, pose.eyes, a); }
            let _ = cr.restore();
            let (k, l) = (s(TS), self.label(e));
            if g > 1.0 { return self.tell(cr, e, (cx, cy), (kind.text(side), s(TY)), if l.chars().count() > 5 { 13.0 } else { 15.0 } * k, &l, cat::fur(t, kind).1); }
            if k > 0.2 { e.labels.borrow_mut().put(cr, &t.font, &l, (cx + kind.text(side), (cy + s(TY)).round()), ((if l.chars().count() > 5 { 13.0 } else { 15.0 }) * k * 8.0).round() / 8.0, 1.0, self.scale, cat::fur(t, kind).1); }
            return;
        }
        let _ = cr.save();
        cr.translate(cx, cy);
        cr.scale(g, g);
        shade(cr, shine, self.tail(), |cr| {
            cr.new_path();
            cr.arc(0.0, 0.0, s(R) + 0.5, 0.0, 2.0 * PI);
            ink(cr, t.solid);
            let _ = cr.fill_preserve();
            ink(cr, mix(t.solid, t.line, 0.6));
            cr.set_line_width(1.0 / g);
            let _ = cr.stroke();
        });
        if a > 0.0 { wall::dial(cr, t, face, a); }
        ink(cr, if self.red(e) { t.alert } else { t.accent });
        let b = s(B).clamp(0.12, 1.2);
        for (x, y, w, h) in [(AX, AY, AW, AH), (BX, BY, BW, BH)] { let (w, h) = (s(w).max(0.0), (s(h) * b).max(0.0)); round(cr, s(x) - w / 2.0, s(y) - h / 2.0, w, h, [20.0; 4]); let _ = cr.fill(); }
        let _ = cr.restore();
        let k = s(TS);
        if k > 0.2 || g > 1.0 {
            let l = self.label(e);
            let (mut l, mut px) = (l, 15.0 * k);
            // With the colon face the two dots stand in for the colon, so the hour ends before them and the minute starts after them.
            if e.face() == "colon" && self.flash.is_empty() && self.sig.is_empty() { l = l.replace(':', "|"); } else if l.chars().count() > 5 { px = 11.5 * k; }
            if g > 1.0 { return self.tell(cr, e, (cx, cy), (0.0, s(TY)), px, &l, t.ink); }
            let (mut labels, y, px) = (e.labels.borrow_mut(), (cy + s(TY)).round(), (px * 8.0).round() / 8.0);
            match l.split_once('|') {
                Some((h, m)) => for (l, side) in [(h, -1.0), (m, 1.0)] { labels.beside(cr, &t.font, l, (cx + side * GAP * px, y), px, 1.0, self.scale, t.ink, side) },
                None => labels.put(cr, &t.font, &l, (cx, y), px, 1.0, self.scale, t.ink),
            }
        }
    }
    /// The time and the date of the wall clock. They are drawn once at their full size and scaled while it grows, never set in a new size.
    fn tell(&self, cr: &Context, e: &Env, (cx, cy): (f64, f64), at: (f64, f64), px: f64, l: &str, c: Rgb) {
        let (t, g, k, face, full) = (&e.theme, self.zoom(e), self.s[G].c.clamp(0.0, 1.2), e.face(), wall::size(e.face(), self.w, self.h));
        let mut labels = e.labels.borrow_mut();
        // `size` is the one it has when the dot is large, `now` the one of this moment, both in units of the small dot.
        let put = |labels: &mut Labels, l: &str, (x, y): (f64, f64), size: f64, now: f64, c: Rgb| { let px = (size * full * 8.0).round() / 8.0; if now > 0.5 { labels.put(cr, &t.font, l, (cx + x * g, cy + y * g), px, now * g / px, self.scale, c); } };
        let out = wall::time(face);
        // On the bare wallpaper a dark copy behind it keeps the text readable.
        let bare = |labels: &mut Labels, l: &str, (x, y): (f64, f64), size: f64, now: f64, c: Rgb| { if !e.scene() { put(labels, l, (x + 0.5, y + 0.6), size, now, t.solid); } put(labels, l, (x, y), size, now, c); };
        match out {
            Some((y, big)) => { let big = if l.chars().count() > 5 { big * 0.62 } else { big }; bare(&mut labels, l, (at.0 * (1.0 - k), at.1 + (y - at.1) * k), big, px + (big - px) * k, t.ink) }
            None if px <= 2.0 => {}
            None => match l.split_once('|') {
                Some((h, m)) => for (l, side) in [(h, -1.0), (m, 1.0)] { let big = (px * full * 8.0).round() / 8.0; labels.beside(cr, &t.font, l, (cx + (at.0 + side * GAP * px) * g, cy + at.1 * g), big, px * g / big, self.scale, c, side) },
                None => put(&mut labels, l, at, px, px, c),
            },
        }
        let (y, size) = wall::date(face);
        let day = short_date();
        let now = size * (k * 1.6 - 0.6).clamp(0.0, 1.0);
        if e.scene() { put(&mut labels, &day, (0.0, y + 1.6), size, now, mix(t.mute, t.ink, 0.4)) } else if out.is_some() { bare(&mut labels, &day, (0.0, y), size, now, t.ink) } else { put(&mut labels, &day, (0.0, y), size, now, mix(c, t.mute, 0.5)) }
    }
    fn arc(&self, cr: &Context, r: f64, d0: f64, d1: f64, p: f64, w: f64, c: Rgb) {
        let f = |d: f64| self.mid + self.dir * d * DEG * p.min(1.0);
        let (a, b) = (f(d0), f(d1));
        cr.new_path();
        cr.arc(self.s[X].c - self.org.0, self.s[Y].c - self.org.1, r.max(1.0), a.min(b), a.max(b));
        cr.set_line_cap(cairo::LineCap::Round);
        cr.set_line_width(w.max(0.1));
        ink(cr, c);
        let _ = cr.stroke();
    }
    fn spot(&self, deg: f64, r: f64, p: f64) -> (f64, f64) { let a = self.mid + self.dir * deg * DEG * p.min(1.0); (self.s[X].c - self.org.0 + a.cos() * r, self.s[Y].c - self.org.1 + a.sin() * r) }
    /// Where a place on the ring is, `off` steps from the top. Later ones follow clockwise.
    fn cell(&self, off: f64, p: f64) -> (f64, f64) {
        let a = off * if self.tones > 0 { 360.0 / self.tones as f64 } else { TURN } * DEG * p.min(1.0) - PI / 2.0;
        (self.s[X].c + a.cos() * RING * p, self.s[Y].c + a.sin() * RING * p)
    }
    fn draw_fan(&self, cr: &Context, e: &Env) {
        let (t, g, s) = (&e.theme, self.g, |k: usize| self.s[k].c);
        let (cx, cy) = (s(X) - self.org.0, s(Y) - self.org.1);
        let ic = &mut *e.icons.borrow_mut();
        let mut labels = e.labels.borrow_mut();
        let fade = |o: f64, f: &mut dyn FnMut()| { if o >= 0.99 { f() } else if o > 0.01 { cr.push_group(); f(); if cr.pop_group_to_source().is_ok() { let _ = cr.paint_with_alpha(o); } } };
        let band = |r: f64, a: f64, b: f64, w: f64, p: f64| if p > 0.01 { self.arc(cr, r * g * p, a, b, p, w * g * p, t.line); self.arc(cr, r * g * p, a, b, p, (w * g - 2.0) * p, t.raised); };
        // Workspaces: the wide arc, with an amber mark that slides to the current one.
        let p = s(P2);
        band(WIDE, outer(0.0), outer(9.0), 36.0, p);
        if p > 0.1 {
            let r = WIDE * g * p;
            let (mx, my) = self.spot(outer(s(M)), r, p);
            cr.new_path(); cr.arc(mx, my, 12.5 * g * p.min(1.1), 0.0, 2.0 * PI); ink(cr, t.accent); let _ = cr.fill();
            let none = vec![];
            for (i, w) in self.desk["list"].as_array().unwrap_or(&none).iter().enumerate().take(10) {
                let (x, y) = self.spot(outer(i as f64), r, p);
                let here = (i as f64 - s(M)).abs() < 0.5;
                let k = g * p.min(1.1);
                if self.hover == Hover::Space(i) && !here { cr.new_path(); cr.arc(x, y, 12.0 * k, 0.0, 2.0 * PI); ink(cr, t.hover); let _ = cr.fill(); }
                if self.keyed && self.hover == Hover::Space(i) { cr.new_path(); cr.arc(x, y, 14.0 * k, 0.0, 2.0 * PI); ink(cr, t.ink); cr.set_line_width(2.0 * k); let _ = cr.stroke(); }
                match w["app"].as_str().filter(|a| !a.is_empty()) {
                    Some(a) => icon(cr, ic, &apps::icon_for(&e.apps, a), x, y, 15.0 * k, if here { t.on_accent } else { t.ink }),
                    None => { cr.new_path(); cr.arc(x, y, 2.0 * k, 0.0, 2.0 * PI); ink(cr, if here { t.on_accent } else { t.mute }); let _ = cr.fill(); }
                }
            }
        }
        // Status: the narrow arc. Its background is the battery, filled from the side of the Wi-Fi.
        let (p, g) = (s(P1), self.hub());
        band(82.0 * g / self.g, INNER[0].1, INNER[3].1, 44.0 * g / self.g, p);
        let mut row = |full: bool| if p > 0.1 {
            let k = g * p.min(1.1);
            for (i, (n, d)) in INNER.iter().enumerate() {
                let (x, y) = self.spot(*d, 82.0 * g * p, p);
                let (net, a) = (&e.st["network"], &e.st["audio"]);
                let up = match *n { "wifi" => net["wifi"] == true, "bt" => e.st["bluetooth"]["on"] == true, _ => false };
                // What is chosen looks the same on the full and on the empty part.
                let over = self.hover == Hover::Ring(i);
                if up || over { cr.new_path(); cr.arc(x, y, 18.0 * k, 0.0, 2.0 * PI); ink(cr, if up { if over { mix(t.ink, t.raised, 0.15) } else { t.ink } } else { t.hover }); let _ = cr.fill(); }
                if matches!((*n, self.mode), ("wifi", Net) | ("bt", Blue) | ("bell", Msg)) || self.keyed && over { cr.new_path(); cr.arc(x, y, 19.0 * k, 0.0, 2.0 * PI); ink(cr, if up && full { t.solid } else { t.accent }); cr.set_line_width(2.5 * k); let _ = cr.stroke(); }
                let c = if up || full && !over { t.solid } else { t.ink };
                match *n {
                    "vol" => { glyph(cr, if a["muted"] == true || e.vol == 0 { "mute" } else { "sound" }, x, y - 6.5 * k, 16.0 * k, c); labels.put(cr, &t.font, &e.vol.to_string(), if k == 1.0 { (x.round(), (y + 8.0).round()) } else { (x, y + 8.0 * k) }, 13.0, k, self.scale, c); }
                    "bell" => { glyph(cr, "bell", x, y, 18.0 * k, c); if e.st["notifications"]["list"].as_array().is_some_and(|l| !l.is_empty()) { cr.new_path(); cr.arc(x + 12.0 * k, y - 12.0 * k, 4.5 * k, 0.0, 2.0 * PI); ink(cr, if full && !over { t.solid } else { t.accent }); let _ = cr.fill(); } }
                    n => glyph(cr, n, x, y, 18.0 * k, c),
                }
            }
        };
        row(false);
        if let Some(n) = e.load["battery"]["level"].as_f64().filter(|_| p > 0.01) {
            // The round ends belong to it, so that full means all of it.
            let (cap, c) = ((22.0f64 / 82.0).asin() / DEG, charge(t, n));
            let (from, all) = (INNER[0].1 - cap, INNER[3].1 - INNER[0].1 + 2.0 * cap);
            let at = |d: f64| self.mid + self.dir * d * DEG * p.min(1.0);
            // It empties from the top, whichever end of the row that is.
            let high = at(from).sin() < at(from + all).sin() - 0.2;
            let part = |more: f64| { let fill = all * n / 100.0 + more; let (a, b) = if high { (at(from + all - fill), at(from + all)) } else { (at(from), at(from + fill)) }; cr.new_path(); cr.move_to(cx, cy); cr.arc(cx, cy, 82.0 * g * p + 40.0, a.min(b), a.max(b)); cr.close_path(); cr.clip(); };
            let _ = cr.save();
            part(0.0);
            self.arc(cr, 82.0 * g * p, INNER[0].1, INNER[3].1, p, (44.0 * g - 2.0) * p, c);
            let _ = cr.restore();
            let _ = cr.save();
            // What stands on it is drawn again in dark, so that it can be read on both parts. One pixel further and with a hard end, or a line would show through.
            cr.set_antialias(cairo::Antialias::None); part(1.0); cr.set_antialias(cairo::Antialias::Default);
            row(true);
            let _ = cr.restore();
        }
        // The place in a track.
        let p = s(P3);
        band(130.0, -SPAN, SPAN, 44.0, p);
        if p > 0.3 {
            let share = self.seek.unwrap_or(e.tune(&self.who).map_or(0.0, |t| { let (at, len) = e.played(t); if len > 0.0 { at / len } else { 0.0 } }));
            let (r, at) = (130.0 * g * p, -SPAN + share * 2.0 * SPAN);
            self.arc(cr, r, -SPAN, SPAN, p, 6.0, t.line);
            self.arc(cr, r, -SPAN, at.max(-SPAN + 0.1), p, 6.0, t.ink);
            let (x, y) = self.spot(at, r, p);
            cr.new_path(); cr.arc(x, y, 11.0 * p.min(1.1), 0.0, 2.0 * PI); ink(cr, t.accent); let _ = cr.fill();
        }
        // Changing workspace: five blades that turn like a wheel. The one in the middle is amber.
        let p = s(P4);
        if p > 0.01 { for i in 0..10 {
            let d = i as f64 - s(M);
            let (n, near) = (d.abs(), (1.0 - d.abs()).clamp(0.0, 1.0));
            let o = (2.75 - n).clamp(0.0, 1.0) * (p * 1.6 - 0.5).clamp(0.0, 1.0);
            if o < 0.02 { continue }
            let a = self.mid + self.dir * d * 25.0 * DEG * p.min(1.0);
            let r = (56.0 + 7.0 * near) * p;
            let k = p.clamp(0.0, 1.1) * (0.9 + 0.1 * near);
            let _ = cr.save();
            cr.translate(cx + a.cos() * r, cy + a.sin() * r);
            cr.rotate(a);
            cr.scale(k, k);
            // Fading needs a temporary picture. The clip keeps it as small as the blade.
            cr.rectangle(-2.0, -14.0, 70.0, 28.0);
            cr.clip();
            fade(o, &mut || {
                round(cr, 0.0, -12.0, 66.0, 24.0, [12.0; 4]);
                ink(cr, mix(t.raised, t.accent, near));
                let _ = cr.fill_preserve();
                ink(cr, mix(t.line, t.accent, near));
                cr.set_line_width(1.0);
                let _ = cr.stroke();
                let c = if near > 0.5 { t.on_accent } else { t.ink };
                let w = &self.desk["list"][i];
                for (x, first) in [(18.0, true), (50.0, false)] {
                    let _ = cr.save();
                    cr.translate(x, 0.0);
                    cr.rotate(-a);
                    if !first { labels.put(cr, &t.font, &w["id"].as_i64().unwrap_or(i as i64 + 1).to_string(), (0.0, 0.0), 15.0, 1.0, self.scale, if near > 0.5 { t.on_accent } else { t.ink }); }
                    else if let Some(app) = w["app"].as_str().filter(|a| !a.is_empty()) { icon(cr, ic, &apps::icon_for(&e.apps, app), 0.0, 0.0, 15.0, c); }
                    else { cr.new_path(); cr.arc(0.0, 0.0, 2.0, 0.0, 2.0 * PI); ink(cr, mix(c, t.raised, 0.4)); let _ = cr.fill(); }
                    let _ = cr.restore();
                }
            });
            let _ = cr.restore();
        } }
        // The calendar: a ring of days that turns as one. They fade where its two ends meet, on the far side.
        let p = s(P5);
        if p > 0.01 && self.tones > 0 {
            // The sounds: a ring of programs, each with its volume around it.
            let (c, l) = (s(D), e.sounds());
            let n = self.tones as f64;
            for (i, v) in l.iter().enumerate().take(self.tones) {
                let off = (i as f64 - c + n / 2.0).rem_euclid(n) - n / 2.0;
                let ((x, y), near, k) = (self.cell(off, p), (1.0 - off.abs()).max(0.0), p.min(1.1));
                let (x, y, r) = (x - self.org.0, y - self.org.1, (20.0 + 3.0 * near) * k);
                let _ = cr.save();
                cr.rectangle(x - 28.0, y - 28.0, 56.0, 56.0);
                cr.clip();
                fade((p * 1.6 - 0.5).clamp(0.0, 1.0), &mut || {
                    let round = |from: f64, to: f64, w: f64, c: Rgb| { cr.new_path(); cr.arc(x, y, r, from, to); cr.set_line_width(w); ink(cr, c); let _ = cr.stroke(); };
                    cr.new_path(); cr.arc(x, y, r, 0.0, 2.0 * PI); ink(cr, if self.hover == Hover::Day(i as i64) { t.hover } else { t.raised }); let _ = cr.fill();
                    round(0.0, 2.0 * PI, 3.0, t.line);
                    if !v.muted && v.level > 0 { round(-PI / 2.0, (v.level.min(100) as f64 / 50.0 - 0.5) * PI, 3.0, if near > 0.5 { loud(t, v.level as f64) } else { t.mute }); }
                    if v.muted { glyph(cr, "mute", x, y, 19.0 * k, t.mute) } else { icon_or(cr, ic, &v.icon, "sound", x, y, 21.0 * k, t.ink) }
                });
                let _ = cr.restore();
            }
        }
        if p > 0.01 && self.tones == 0 {
            let (c, now, month, still) = (s(D), today(), date(self.day).1, p == 1.0 && self.s[D].c == self.s[D].t);
            for n in (c - 7.0).ceil() as i64..=(c + 7.0).floor() as i64 {
                let off = n as f64 - c;
                let o = (7.0 - off.abs()).clamp(0.0, 1.0) * (p * 1.6 - 0.5).clamp(0.0, 1.0);
                if o < 0.02 { continue }
                let ((x, y), (_, m, d), k) = (self.cell(off, p), date(n), p.min(1.1));
                let (x, y) = (x - self.org.0, y - self.org.1);
                // Whole pixels keep the text sharp when it comes to rest.
                let (x, y) = if still { (x.round(), y.round()) } else { (x, y) };
                let (near, today) = ((1.0 - off.abs()).max(0.0), n == now);
                let _ = cr.save();
                cr.rectangle(x - 27.0, y - 27.0, 54.0, 54.0);
                cr.clip();
                fade(o, &mut || {
                    cr.new_path(); cr.arc(x, y, (19.5 + 3.0 * near) * k, 0.0, 2.0 * PI);
                    ink(cr, if today { t.accent } else if self.hover == Hover::Day(n) { t.hover } else { t.raised });
                    let _ = cr.fill_preserve();
                    ink(cr, if near > 0.5 { if today { t.ink } else { t.accent } } else { t.line });
                    cr.set_line_width(if near > 0.5 { 2.0 } else { 1.0 });
                    let _ = cr.stroke();
                    let (a, b) = if today { (t.on_accent, t.on_accent) } else if m == month { (t.ink, t.mute) } else { (t.mute, t.mute) };
                    labels.put(cr, &t.font, &d.to_string(), (x, y - 5.0 * k), 15.0, k, self.scale, a);
                    labels.put(cr, &t.font, ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][n.rem_euclid(7) as usize], (x, y + 9.0 * k), 10.0, k, self.scale, b);
                });
                let _ = cr.restore();
            }
        }
        for p in &self.pieces {
            let (Some(sp), o) = (&p.sprite, p.s[3].c.clamp(0.0, 1.0)) else { continue };
            if o < 0.05 { continue }
            let _ = cr.save();
            cr.translate(p.s[0].c - self.org.0, p.s[1].c - self.org.1);
            if p.s[2].c != 0.0 { cr.rotate(p.s[2].c * DEG); }
            let k = (0.35 + 0.65 * p.s[3].c) * if p.look.shape == Shape::Pill { g } else { 1.0 };
            cr.scale(k, k);
            cr.translate(if p.side < 0.0 { -sp.w } else { 0.0 } - PAD, -sp.h / 2.0 - PAD);
            cr.scale(1.0 / sp.k, 1.0 / sp.k);
            let o = (o * 1.4 - 0.1).clamp(0.0, 1.0);
            if cr.set_source_surface(&sp.img, 0.0, 0.0).is_ok() { let _ = cr.paint_with_alpha(o); }
            let far = if sp.runs.is_empty() { 0.0 } else { self.pass(p).map_or(0.0, |x| x.0) };
            for r in &sp.runs {
                let ([x, y, w, h], far) = (r.at.map(|v| v * sp.k), far.min(r.over));
                let (x, y) = (x + PAD * sp.k, y + PAD * sp.k);
                // Soft at an end where there is more.
                let (g, soft) = (cairo::LinearGradient::new(x, 0.0, x + w, 0.0), 12.0 * sp.k / w);
                g.add_color_stop_rgba(0.0, 0.0, 0.0, 0.0, o * (1.0 - far / 8.0).max(0.0)); g.add_color_stop_rgba(soft, 0.0, 0.0, 0.0, o);
                g.add_color_stop_rgba(1.0 - soft, 0.0, 0.0, 0.0, o); g.add_color_stop_rgba(1.0, 0.0, 0.0, 0.0, o * (1.0 - (r.over - far) / 8.0).max(0.0));
                let _ = cr.save();
                cr.rectangle(x, y, w, h); cr.clip();
                if cr.set_source_surface(&r.img, x - far * sp.k, y).is_ok() { let _ = cr.mask(&g); }
                let _ = cr.restore();
            }
            let _ = cr.restore();
        }
        for (c, _, _, x, y) in self.hints() {
            let (x, y) = ((x - self.org.0).round(), (y - self.org.1).round());
            cr.new_path(); cr.arc(x, y, 9.5, 0.0, 2.0 * PI); ink(cr, t.accent); let _ = cr.fill_preserve(); ink(cr, t.solid); cr.set_line_width(1.5); let _ = cr.stroke();
            labels.put(cr, &t.font, &c.to_string(), (x, y), 13.0, 1.0, self.scale, t.on_accent);
        }
        drop(labels);
        self.draw_dot(cr, e, cx, cy);
    }

    /// What lies under a point on the monitor, and what a click there does.
    pub fn hit(&self, x: f64, y: f64) -> (Hover, Option<Act>) {
        let (dx, dy) = (x - self.s[X].c, y - self.s[Y].c);
        let r = dx.hypot(dy);
        if r < 28.0 { return (Hover::Dot, Some((":dot".into(), Value::Null))); }
        if self.open && self.s[P3].t > 0.0 && (r - 130.0 * self.g).abs() < 26.0 && self.angle(x, y).abs() < SPAN + 9.0 { return (Hover::Dial, None); }
        let near = |d: f64, q: f64, m: f64| { let (px, py) = self.spot(d, q * self.g, 1.0); (px + self.org.0 - x).hypot(py + self.org.1 - y) < m * self.g };
        if self.open && !self.card() { for (i, (n, d)) in INNER.iter().enumerate() { if near(*d, 82.0 * self.hub() / self.g, 20.0) { return (Hover::Ring(i), Some((format!(":{n}"), Value::Null))); } } }
        if self.open && self.mode == Fan { for i in 0..10 { if near(outer(i as f64), WIDE, 12.6) { return (Hover::Space(i), Some((":space".into(), json!(i)))); } } }
        if self.round() && self.tones > 0 && r < RING + 26.0 {
            let on = (0..self.tones as i64).find(|n| { let (px, py) = self.cell(*n as f64 - self.s[D].c, 1.0); (px - x).hypot(py - y) < 25.0 });
            return on.map_or((Hover::None, Some((":none".into(), Value::Null))), |n| (Hover::Day(n), Some((":sound".into(), json!(n)))));
        }
        if self.round() && r < RING + 26.0 {
            let c = self.s[D].c;
            let on = (c.round() as i64 - 6..=c.round() as i64 + 6).find(|n| { let (px, py) = self.cell(*n as f64 - c, 1.0); (px - x).hypot(py - y) < 22.0 });
            // Between two days nothing happens. A near miss should not close the calendar.
            return on.map_or((Hover::None, Some((":none".into(), Value::Null))), |n| (Hover::Day(n), Some((":day".into(), json!(n)))));
        }
        for p in self.pieces.iter().filter(|p| p.live) {
            let Some(s) = &p.sprite else { continue };
            let (a, k) = (-p.s[2].c * DEG, (0.35 + 0.65 * p.s[3].t) * if p.look.shape == Shape::Pill { self.g } else { 1.0 });
            let (px, py) = (x - p.s[0].c, y - p.s[1].c);
            let lx = (px * a.cos() - py * a.sin()) / k + if p.side < 0.0 { s.w } else { 0.0 };
            let ly = (px * a.sin() + py * a.cos()) / k + s.h / 2.0;
            if lx < 0.0 || ly < 0.0 || lx > s.w || ly > s.h { continue }
            for (b, n) in &s.hits { if lx >= b[0] && ly >= b[1] && lx <= b[0] + b[2] && ly <= b[1] + b[3] { if let Some(a) = &p.look.items[*n].act { return (Hover::Piece(p.id.clone(), *n), Some(a.clone())); } } }
            return (Hover::Piece(p.id.clone(), usize::MAX), Some((":none".into(), Value::Null)));
        }
        (Hover::None, None)
    }
    /// Degrees from the middle of the fan, growing in reading direction.
    fn angle(&self, x: f64, y: f64) -> f64 { let a = (y - self.s[Y].c).atan2(x - self.s[X].c) - self.mid; a.sin().atan2(a.cos()) * self.dir / DEG }
    /// How far along the bar of the volume a point is, from 0 to 1.
    pub fn along(&self, x: f64) -> f64 { self.pieces.iter().find(|p| p.live && p.id == "sound").map_or(0.0, |p| ((x - p.s[0].t) / CARD).clamp(0.0, 1.0)) }
    /// Where on the dial a point is, from 0 to 1.
    pub fn share(&self, x: f64, y: f64) -> f64 { ((self.angle(x, y) + SPAN) / (2.0 * SPAN)).clamp(0.0, 1.0) }
    /// The key of every button while Alt is held, all of them on the left half of the keyboard. In a list the rows are numbered.
    pub fn hints(&self) -> Vec<(char, Hover, Act, f64, f64)> {
        let Some(shift) = self.hint.filter(|_| self.open && !self.round()) else { return vec![] };
        let fan = self.mode == Fan;
        let mut spare = SPARE.iter();
        self.stops(true).into_iter().filter(|s| fan || matches!(s.0, Hover::Piece(..))).enumerate().filter_map(|(n, (h, a, x, y))| {
            let c = match h {
                _ if !fan => char::from_digit(n as u32 + 1, 10).filter(|_| n < 5)?,
                Hover::Space(i) => char::from_digit(i as u32 % 5 + 1, 10).filter(|_| (i > 4) == shift)?,
                _ => match KEYS.iter().find(|k| k.0 == a.0) { Some(k) => k.1, None => *spare.next()? },
            };
            let (x, y) = match h { Hover::Ring(_) => (x + 14.0, y - 14.0), _ => (x, y) };
            Some((c, h, a, x, y))
        }).collect()
    }
    /// Everything the keyboard can reach, with its place on the monitor: the middle of it, or with `label` where its key goes, at the end of a text and beside an icon.
    fn stops(&self, label: bool) -> Vec<(Hover, Act, f64, f64)> {
        let (cx, cy) = (self.s[X].t, self.s[Y].t);
        let on = |deg: f64, r: f64| { let a = self.mid + self.dir * deg * DEG; (cx + a.cos() * r * self.g, cy + a.sin() * r * self.g) };
        let mut l = vec![];
        for p in self.pieces.iter().filter(|p| p.live) {
            let Some(s) = &p.sprite else { continue };
            let (a, k) = (p.s[2].t * DEG, (0.35 + 0.65 * p.s[3].t) * if p.look.shape == Shape::Pill { self.g } else { 1.0 });
            for (b, n) in &s.hits { if let Some(act) = p.look.items[*n].act.clone().filter(|a| a.0 != ":none") {
                let (wide, key) = (b[2].min(s.w - b[0]), matches!(p.look.items[*n].kind, Kind::Key | Kind::KeyOn));
                let (x, y) = ((b[0] + if label && !key { wide - 15.0 } else { wide / 2.0 } - if p.side < 0.0 { s.w } else { 0.0 }) * k, (b[1] + b[3] / 2.0 - s.h / 2.0 - if label && key { 19.0 } else { 0.0 }) * k);
                l.push((Hover::Piece(p.id.clone(), *n), act, p.s[0].t + x * a.cos() - y * a.sin(), p.s[1].t + x * a.sin() + y * a.cos()));
            } }
        }
        if self.mode == Fan { for i in 0..10 { let (x, y) = on(outer(i as f64), WIDE); l.push((Hover::Space(i), (":space".into(), json!(i)), x, y)); } }
        if !self.card() { for (i, (n, d)) in INNER.iter().enumerate() { let (x, y) = on(*d, 82.0 * self.hub() / self.g); l.push((Hover::Ring(i), (format!(":{n}"), Value::Null), x, y)); } }
        l
    }
    /// What Enter does to the thing chosen with the keyboard.
    pub fn chosen(&self) -> Option<Act> { if !self.keyed { return None; } self.stops(false).into_iter().find(|s| s.0 == self.hover).map(|s| s.1) }
    /// Moves the choice to the nearest thing in a direction, or with (0, n) one further in the row.
    pub fn choose(&mut self, dx: f64, dy: f64, step: i64) {
        let l = self.stops(false);
        if l.is_empty() { return; }
        let now = l.iter().position(|s| self.keyed && s.0 == self.hover);
        let i = if step != 0 { now.map_or(if step > 0 { 0 } else { l.len() - 1 }, |i| (i as i64 + step).rem_euclid(l.len() as i64) as usize) } else {
            let (x, y) = now.map_or((self.s[X].t, self.s[Y].t), |i| (l[i].2, l[i].3));
            let far = |s: &(Hover, Act, f64, f64)| { let (a, b) = (s.2 - x, s.3 - y); let along = a * dx + b * dy; (along > 5.0).then(|| along + 2.2 * (a * dy - b * dx).abs()) };
            let best = (0..l.len()).filter_map(|i| Some((far(&l[i])?, i))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|b| b.1);
            // The first press always finds something, even if it points away from the fan.
            match (best, now) { (Some(b), _) => b, (_, Some(n)) => n, _ => (0..l.len()).min_by(|a, b| (l[*a].2 - x).hypot(l[*a].3 - y).total_cmp(&(l[*b].2 - x).hypot(l[*b].3 - y))).unwrap_or(0) }
        };
        (self.keyed, self.hover) = (true, l[i].0.clone());
        self.glance(l[i].2, l[i].3);
    }
    /// Looks toward a point.
    pub fn glance(&mut self, x: f64, y: f64) { let (dx, dy) = (x - self.s[X].c, y - self.s[Y].c); let d = dx.hypot(dy).max(1.0); self.look = (dx / d * 4.5, dy / d * 3.0); }
    /// First the way the wheel turns, then at the blade that landed.
    pub fn look_turn(&mut self, landed: bool) { let (c, n) = (self.mid.cos(), self.mid.sin()); let k = self.dir * self.turn; self.look = if landed { (c * 4.5, n * 3.0) } else { (-n * k * 4.5, c * k * 3.0) }; }
}
/// Which way round to lay things out, so that they read from top to bottom or left to right.
/// The way around in which a list runs from top to bottom.
fn down(a: f64) -> f64 { if a.cos().abs() > 0.01 { a.cos().signum() } else { flip(a) } }
fn flip(a: f64) -> f64 { if a.sin() > 0.01 || (a.sin().abs() < 0.01 && a.cos() < 0.0) { -1.0 } else { 1.0 } }

/// Today as "Mon, 28 Dec", which nobody can read as another day.
fn short_date() -> String {
    let t = crate::ui::clock();
    format!("{}, {} {}", ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][t.tm_wday as usize % 7], t.tm_mday, ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][t.tm_mon as usize % 12])
}
/// Today, in days since 1970.
pub fn today() -> i64 { let t = crate::ui::clock(); days(t.tm_year as i64 + 1900, t.tm_mon as i64 + 1, t.tm_mday as i64) }
/// A time in a track: 3:07, or 1:02:09.
fn span(s: f64) -> String { let s = s.max(0.0) as u64; if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) } }
fn pill(items: Vec<Item>, max: f64) -> Look { Look { shape: Shape::Pill, items, width: None, max, tail: 0, lit: false, up: 0 } }
fn notes(e: &Env) -> &[Value] { e.st["notifications"]["list"].as_array().map_or(&[], |a| a) }
/// The card of a password: what it is for, and a lock that looks like the avatar.
fn lock(e: &Env, text: String, what: String, bad: bool) -> Item { Item { at: bad as usize, ..Item::new(Kind::Text, if e.cat() { "@lockcat" } else { "@lock" }, text).note(what) } }
/// The well-known long sentences, said shortly. Anything else is shown as it came, because it may matter.
fn brief(title: &str, text: &str) -> (String, String) {
    let t = text.trim();
    if let Some(r) = ["Authentication is required to ", "Authentication is needed to "].iter().find_map(|p| t.strip_prefix(p)) {
        let mut c = r.trim_end_matches('.').chars();
        return (c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default(), String::new());
    }
    if title.is_empty() || title == t { return (t.into(), String::new()); }
    if t == "The login keyring did not get unlocked when you logged into your computer." { return (title.into(), String::new()); }
    let name = t.strip_prefix("An application wants access to the keyring ").and_then(|r| r.strip_suffix(", but it is locked"));
    (title.into(), name.unwrap_or(t).into())
}
fn heading(n: &Value) -> &str { n["title"].as_str().filter(|t| !t.is_empty()).or(n["app"].as_str()).unwrap_or("Message") }
/// A message on a blade.
fn note(n: &Value, e: &Env, lines: usize, max: f64) -> (String, Look) {
    let s = |k: &str| n[k].as_str().unwrap_or("");
    let icon = if s("icon").starts_with('/') { s("icon").to_string() } else { apps::icon_for(&e.apps, if s("icon").is_empty() { s("app") } else { s("icon") }) };
    let mut i = Item::new(Kind::Note, &icon, heading(n).replace('\n', " ")).note(s("body").split_whitespace().collect::<Vec<_>>().join(" ")).act(":note", json!(n["id"]));
    i.at = lines;
    // A message about a picture shows the picture.
    if n["picture"] == true { i = Item { kind: Kind::Cover, icon: s("icon").into(), at: 60, ..i }; }
    (format!("m{}", n["id"]), pill(vec![i], max))
}
/// What can be done with a message: open it, its own buttons, dismiss it.
fn answers(n: &Value) -> Vec<Item> {
    let id = &n["id"];
    let go = |a: &Value, icon: &str, t: &str| Item::new(Kind::Text, icon, t).act("notification.act", json!({ "id": id, "key": a["key"] }));
    let l: Vec<&Value> = n["actions"].as_array().into_iter().flatten().collect();
    let mut v: Vec<Item> = l.iter().filter(|a| a["key"] == "default").map(|a| go(a, "", "Open")).collect();
    v.extend(l.iter().filter(|a| a["key"] != "default").take(3).map(|a| go(a, "", a["label"].as_str().unwrap_or(""))));
    v.push(Item::new(Kind::Text, "@close", "Dismiss").act("notification.close", json!({ "id": id })));
    v
}

#[cfg(test)]
mod tests {
    #[test]
    fn short_words() {
        let b = |t: &str, x: &str| super::brief(t, x);
        let s = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(b("", "Authentication is required to install software."), s("Install software", ""));
        assert_eq!(b("", "Authentication is needed to run `/usr/bin/true' as the super user"), s("Run `/usr/bin/true' as the super user", ""));
        assert_eq!(b("Unlock Keyring", "An application wants access to the keyring \u{201c}Work\u{201d}, but it is locked"), s("Unlock Keyring", "\u{201c}Work\u{201d}"));
        assert_eq!(b("Unlock Login Keyring", "The login keyring did not get unlocked when you logged into your computer."), s("Unlock Login Keyring", ""));
        // What is not known is never cut.
        assert_eq!(b("New", "Something else entirely."), s("New", "Something else entirely."));
        assert_eq!(b("", "Fahrwerk entsperren"), s("Fahrwerk entsperren", ""));
    }
}
