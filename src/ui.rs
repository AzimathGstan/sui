//! The drawing side: listens to the daemon and to Wayland, and keeps one dot per monitor.
use crate::{apps, dot::{Hover, Mode, Mon, B, BOX, EDGE, X, Y}, icons::Icons, paint::{busy, Act, Item, Labels, Look, Shape, Theme}, surface::*, util::*};
use serde_json::{json, Map, Value};
use std::{cell::{Cell, RefCell}, collections::HashSet, io::{Read, Write}, os::{fd::{AsRawFd, FromRawFd, OwnedFd}, unix::net::UnixStream}, sync::{atomic::{AtomicBool, Ordering}, Arc}, time::{Duration, Instant, SystemTime}};
use wayland_client::{delegate_noop, globals::{registry_queue_init, GlobalListContents}, protocol::{wl_buffer, wl_callback, wl_compositor, wl_keyboard, wl_output, wl_pointer, wl_region, wl_registry, wl_seat, wl_shm, wl_shm_pool, wl_subcompositor, wl_subsurface, wl_surface}, Connection, Dispatch, Proxy, QueueHandle, WEnum};
use wayland_protocols::{ext::{idle_notify::v1::client::{ext_idle_notification_v1 as idle, ext_idle_notifier_v1::ExtIdleNotifierV1}, session_lock::v1::client::{ext_session_lock_manager_v1::ExtSessionLockManagerV1, ext_session_lock_surface_v1 as sl, ext_session_lock_v1 as lock}},
    wp::{cursor_shape::v1::client::{wp_cursor_shape_device_v1::{Shape as Cursor, WpCursorShapeDeviceV1}, wp_cursor_shape_manager_v1::WpCursorShapeManagerV1}, fractional_scale::v1::client::{wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1, wp_fractional_scale_v1 as frac},
        relative_pointer::zv1::client::{zwp_relative_pointer_manager_v1::ZwpRelativePointerManagerV1, zwp_relative_pointer_v1 as rel}, text_input::zv3::client::{zwp_text_input_manager_v3::ZwpTextInputManagerV3, zwp_text_input_v3 as ime}, viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter}},
    xdg::xdg_output::zv1::client::{zxdg_output_manager_v1::ZxdgOutputManagerV1, zxdg_output_v1 as xo}};
use wayland_protocols_wlr::{layer_shell::v1::client::{zwlr_layer_shell_v1::ZwlrLayerShellV1, zwlr_layer_surface_v1 as ls}, screencopy::v1::client::{zwlr_screencopy_frame_v1 as cap, zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1}};
use xkbcommon::xkb;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum T { Blink, Open, Look, Think, Unroll, Land, Bye, Flash, Peek, Meters, Lists, Count, Repeat, Watch, Power, Again, Save, Sit, Shut, Free, Still, Blow, Read, Snore, Mull }

/// A search for a clear place: tiny captures, one at a time, so that no frame is held up.
pub struct Scan { todo: Vec<(f64, f64)>, got: Vec<((f64, f64), f64)>, tried: usize, buf: Option<Buf>, now: (f64, f64) }

pub struct Sound { pub id: String, pub name: String, pub icon: String, pub level: i64, pub muted: bool }
/// Everything the dots share.
pub struct Env {
    pub g: Tools, pub st: Map<String, Value>, pub theme: Theme, pub icons: RefCell<Icons>, pub labels: RefCell<Labels>, pub apps: Vec<apps::App>, apps_at: Option<SystemTime>, pub asleep: bool, /// The screen is locked, or just about to be. Only the clock and the password card are there.
    pub locked: bool, pub vol: i64, pub load: Value, cpu: (u64, u64),
    pub unread: HashSet<u64>, timers: RefCell<Vec<(Instant, u32, T)>>, n: Cell<u32>, sock: UnixStream, calls: Cell<u64>, chat: Cell<Option<(u64, u64, u32)>>, menu: Option<(u64, u32)>, /// Networks and devices, only known while their fan is open.
    pub nets: Value, pub blues: Value, pub clips: Value, pub tunes: Value, tuned: Instant, copying: Option<u64>, asked: Option<(u64, Mode)>, looks: u32, busy: Option<(u64, String)>, trouble: Option<(String, String)>, vol_busy: Option<u64>, vol_next: Option<(String, i64)>, vol_app: (String, i64), vol_mine: Instant,
}
impl Env {
    pub fn cat(&self) -> bool { crate::cat::Kind::of(self.face()).is_some() }
    /// The battery is nearly empty and nothing is charging it. The eyes show it.
    pub fn low(&self) -> bool { self.load["battery"]["low"] == true }
    /// What a cat reacts to: a program listens, a program watches, music plays. There is room for one thing on its head, and the camera matters more.
    pub fn props(&self) -> [bool; 3] {
        let used = |k: &str| self.cat() && self.st[k].as_array().is_some_and(|l| !l.is_empty());
        let camera = used("camera");
        [used("microphone"), camera, !camera && self.cat() && self.st["media"]["playing"] == true]
    }
    /// How full the battery is while nothing charges it.
    pub fn drain(&self) -> Option<i64> { let b = &self.load["battery"]; if b["plugged"] == false { b["level"].as_i64() } else { None } }
    pub fn face(&self) -> &str { self.st["config"]["face"].as_str().unwrap_or("eyes") }
    /// The avatar draws the wallpaper itself.
    pub fn scene(&self) -> bool { self.st["config"]["avatar_theme"] == true && crate::scene::colors(self.face()).is_some() }
    pub fn asks(&self) -> &[Value] { self.st["asks"].as_array().map_or(&[], |a| a) }
    /// The chosen player, or the first one.
    pub fn tune(&self, who: &str) -> Option<&Value> { let l = self.tunes.as_array()?; l.iter().find(|p| p["player"] == who).or(l.first()) }
    /// How far a track is, and how long. Players only tell when asked, so the time since then is added here.
    pub fn played(&self, p: &Value) -> (f64, f64) {
        let len = p["length"].as_f64().filter(|l| *l < 1e6 && p["can_seek"] == true).unwrap_or(0.0);
        let at = p["position"].as_f64().unwrap_or(0.0) + if p["playing"] == true { self.tuned.elapsed().as_secs_f64() } else { 0.0 };
        (if len > 0.0 { at.min(len) } else { at }, len)
    }
    /// A blade for something that can be joined, with how that is going.
    pub fn entry(&self, id: String, mut i: Item) -> (String, Look) {
        if self.busy.as_ref().is_some_and(|b| b.1 == id) { i.note = "Connecting\u{2026}".into(); i.alt.clear(); i.act = Some((":none".into(), Value::Null)); }
        else if let Some(t) = self.trouble.as_ref().filter(|t| t.0 == id) { i.note = t.1.clone(); i.warn = true; }
        (id, Look { shape: Shape::Pill, items: vec![i], width: None, max: 170.0, tail: 0, lit: false, up: 0 })
    }
    pub fn serial(&self) -> u32 { self.n.set(self.n.get() + 1); self.n.get() }
    pub fn later(&self, mon: u32, ms: u64, t: T) { self.cancel(mon, t); self.timers.borrow_mut().push((Instant::now() + Duration::from_millis(ms), mon, t)); }
    pub fn cancel(&self, mon: u32, t: T) { self.timers.borrow_mut().retain(|x| (x.1, x.2) != (mon, t)); }
    fn call(&self, action: &str, args: Value) -> u64 {
        let id = self.calls.get() + 1;
        self.calls.set(id);
        let _ = (&self.sock).write_all(format!("{}\n", json!({ "id": id, "op": "call", "action": action, "args": args, "from": "person" })).as_bytes());
        id
    }
    /// A question for the cat. The answer comes in pieces, to the last line of the talk on that monitor.
    fn chat(&self, mon: u32, line: u64, text: &str, past: &[(String, String)]) {
        let id = self.calls.get() + 1;
        self.calls.set(id);
        self.chat.set(Some((id, line, mon)));
        let _ = (&self.sock).write_all(format!("{}\n", json!({ "id": id, "op": "chat", "text": text, "past": past })).as_bytes());
    }
    /// Nobody waits for the answer any more, so the program that writes it can stop.
    fn drop_chat(&self, mon: u32) { if self.chat.get().is_some_and(|c| c.2 == mon) { self.chat.set(None); let _ = (&self.sock).write_all(b"{\"op\":\"hush\"}\n"); } }
    /// Answers the program that waits for a password: with one, or with no.
    fn unlock(&self, p: Option<&str>, tick: Option<bool>) { let _ = (&self.sock).write_all(format!("{}\n", json!({ "op": "unlock", "lock": self.st["unlock"]["id"], "password": p, "tick": tick })).as_bytes()); }
    /// While the dial turns, only one request is on its way at a time, and only the newest level is kept.
/// An empty name is the sound output, so everything. While one change is on its way, only the newest of the later ones is kept.
    fn volume(&mut self, app: &str, n: i64) {
        if app.is_empty() { self.vol = n } else { self.vol_app = (app.into(), n) }
        self.vol_mine = Instant::now();
        if self.vol_busy.is_some() { self.vol_next = Some((app.into(), n)); return; }
        self.vol_busy = Some(self.call("audio.set_volume", if app.is_empty() { json!({ "level": n }) } else { json!({ "level": n, "app": app }) }));
    }
    /// The ring of sounds: everything first, then each program.
    pub fn sounds(&self) -> Vec<Sound> {
        let a = &self.st["audio"];
        let mut l = vec![Sound { id: String::new(), name: "All sound".into(), icon: "@sound".into(), level: self.vol, muted: a["muted"] == true }];
        for p in a["apps"].as_array().into_iter().flatten() {
            let id = p["app"].as_str().unwrap_or("");
            let app = crate::apps::find(&self.apps, id);
            l.push(Sound { id: id.into(), name: app.map_or(p["name"].as_str().unwrap_or(id), |a| &a.name).into(), icon: app.map_or(id.to_lowercase(), |a| a.icon.clone()), level: if self.vol_app.0 == id { self.vol_app.1 } else { p["level"].as_i64().unwrap_or(0) }, muted: p["muted"] == true });
        }
        l
    }
    fn level(&self, app: &str) -> i64 { self.sounds().iter().find(|s| s.id == app).map_or(self.vol, |s| s.level) }
    fn read_apps(&mut self) {
        let t = data_dirs().iter().filter_map(|d| d.join("applications").metadata().ok()?.modified().ok()).max();
        if t != self.apps_at || self.apps.is_empty() { self.apps_at = t; self.apps = apps::list(); }
    }
    fn rand(&self) -> f64 { let mut b = [0u8; 2]; unsafe { libc::getrandom(b.as_mut_ptr().cast(), 2, 0); } u16::from_le_bytes(b) as f64 / 65536.0 }
}
pub fn clock() -> libc::tm { unsafe { let mut t = std::mem::zeroed(); libc::localtime_r(&libc::time(std::ptr::null_mut()), &mut t); t } }

#[derive(Default)]
struct Pointer { on: Option<Id>, x: f64, y: f64, down: Option<(f64, f64)>, far: (f64, f64), serial: u32, wheel: f64 }
struct Keys { ctx: xkb::Context, state: Option<xkb::State>, rate: (i32, i32), held: Option<u32>, focus: bool }
pub struct Ui {
    e: Env, mons: Vec<Mon>, xdg: ZxdgOutputManagerV1, capture: Option<ZwlrScreencopyManagerV1>, ptr: Pointer, keys: Keys, shape: Option<WpCursorShapeDeviceV1>, shapes: Option<WpCursorShapeManagerV1>, rels: Option<ZwpRelativePointerManagerV1>,
    _ime: Option<ime::ZwpTextInputV3>, ime_next: (Option<String>, Option<String>, u32), notifier: Option<ExtIdleNotifierV1>, idle: Option<idle::ExtIdleNotificationV1>, seat: wl_seat::WlSeat, uid: u64, homes: Value, first: bool,
    /// What locks the screen, the lock itself, and whether the compositor said that it holds.
    locker: Option<ExtSessionLockManagerV1>, held: Option<lock::ExtSessionLockV1>, shut: bool, conn: Connection,
}

fn way(k: xkb::Keysym) -> (f64, f64) { match k { xkb::Keysym::Left => (-1.0, 0.0), xkb::Keysym::Right => (1.0, 0.0), xkb::Keysym::Up => (0.0, -1.0), _ => (0.0, 1.0) } }
/// Where the dot goes when it is in the way, always at an edge. The right one is searched first, the rest only when nothing is clear there.
const SPOTS: [&[(f64, f64)]; 2] = [&[(1., 0.), (1., 0.17), (1., 0.33), (1., 0.5), (1., 0.67), (1., 0.83), (1., 1.)],
    &[(0., 0.), (0.25, 0.), (0.5, 0.), (0.75, 0.), (0., 1.), (0.25, 1.), (0.5, 1.), (0.75, 1.), (0., 0.35), (0., 0.65)]];

impl Ui {
    fn mon(&mut self, id: u32) -> Option<usize> { self.mons.iter().position(|m| m.id == id) }
    fn focused(&self) -> usize { self.mons.iter().position(|m| m.desk["focused"] == true).unwrap_or(0) }
    fn redo(&mut self, i: usize) { let (m, e) = (&mut self.mons[i], &self.e); m.area(e); m.aim(e, 18.0); if m.askew() { m.area(e); m.aim(e, 18.0); } }

    // The wall clock
    /// On a screen without windows the dot becomes large and sits on the wallpaper. It waits a moment, because a window often follows.
    fn rest(&mut self, i: usize) {
        self.calm(i);
        let (m, e) = (&mut self.mons[i], &self.e);
        if m.open || m.peek || m.roll { return; }
        if e.locked { (m.perch, m.sit, m.scan) = (true, true, None); return m.aim(e, 9.0); }
        if e.st["config"]["wall_clock"] == true && m.desk["empty"] == true && !m.full { if !m.sit { e.later(m.id, 600, T::Sit); } return; }
        e.cancel(m.id, T::Sit);
        if m.perch { (m.perch, m.sit, m.at) = (false, false, m.home); m.aim(e, 14.0); }
    }

    // The wind in the scene of an avatar
    /// Whether the wallpaper of a monitor can be seen.
    fn bare(&self, i: usize) -> bool { self.e.locked || self.mons[i].desk["empty"] == true }
    /// The wind blows while somebody may be looking, but not on the battery.
    fn airy(&self, i: usize) -> bool { let m = &self.mons[i]; !m.air.is_empty() && self.bare(i) && !m.still && self.e.drain().is_none() }
    /// Lets the wind rise if it should.
    fn calm(&mut self, i: usize) { if self.airy(i) && self.mons[i].blew.is_none() { self.mons[i].blew = Some(Instant::now()); self.blow(i); } }
    /// One step of the wind, 15 times a second. Only the grass is drawn, never the wallpaper.
    fn blow(&mut self, i: usize) {
        let (on, seen) = (self.airy(i), self.bare(i));
        let (m, e) = (&mut self.mons[i], &self.e);
        let Some(last) = m.blew else { return };
        let more = m.wind.blow(last.elapsed().as_secs_f64().min(0.2), on);
        // Behind windows it does not have to die down.
        if !more || !seen { m.blew = None; } else { m.blew = Some(Instant::now()); e.later(m.id, 66, T::Blow); }
        if seen { Self::air(m, e); if let Some(w) = &m.wall { w.commit(&e.g, false); } }
    }
    fn air(m: &mut Mon, e: &Env) {
        let (size, wind, k) = ((m.w, m.h), m.wind, m.scale);
        for (n, s) in m.air.iter_mut().enumerate() {
            let Some(([x, y, ..], by)) = crate::scene::room(e.face(), n, size, wind) else { continue };
            let stiff = crate::scene::stiff(n);
            if !(s.drawn && stiff) && !s.paint(&e.g, k, false, None, |cr| { cr.translate(-x as f64 - if stiff { by } else { 0.0 }, -y as f64); crate::scene::draw_bit(cr, e.face(), n, size, wind); }) { continue; }
            if stiff { s.shift(x + 1, y); s.nudge(k, by); } else { s.shift(x, y); }
        }
    }

    // Opening and closing
    fn open(&mut self, i: usize, mode: Mode) {
        for j in 0..self.mons.len() { if j != i { self.close(j) } }
        self.e.read_apps();
        self.e.load = crate::daemon::system(&mut self.e.cpu);
        let (m, e) = (&mut self.mons[i], &mut self.e);
        // The fan surface may exist already without the keyboard, for the workspace wheel or a message.
        if !m.open { if m.fan.take().is_some() { m.back(e); } m.waiting = false; }
        m.scan = None;
        for s in [X, Y] { m.s[s].v = 0.0; }
        // Opening while it glides: stop here instead of running away from the pointer.
        if m.w > 0.0 && !m.full && !m.away { m.at = (((m.s[X].c - EDGE) / (m.w - 2.0 * EDGE)).clamp(0.0, 1.0), ((m.s[Y].c - EDGE) / (m.h - 2.0 * EDGE)).clamp(0.0, 1.0)); }
        (m.open, m.roll, m.peek, m.mode, m.wide, m.look, m.sel, m.cur) = (true, false, false, mode, 0.0, (0.0, 0.0), 0, 0);
        m.q.clear(); m.pre.clear(); m.talk.clear(); m.past.clear(); m.mull = 0; m.hover = Hover::None; m.mid_id.clear(); m.mid_at = 0; m.lit = false; m.step_by = 0; m.day = crate::dot::today(); m.keyed = false; m.seek = None;
        m.flash.clear();
        if mode == Mode::Msg { e.unread.clear(); }
        for t in [T::Unroll, T::Land, T::Peek, T::Bye, T::Flash] { e.cancel(m.id, t); }
        if m.catch.is_none() && !e.locked { m.catch = Some(Surf::new(&e.g, Id(m.id, Part::Catch, e.serial()), &m.out, None, false)); }
        e.later(m.id, 2000, T::Meters);
        self.signs();
        self.redo(i);
        self.blink(i);
        // A click on any other monitor closes the fan too.
        for j in 0..self.mons.len() { if j != i { let (m, e) = (&mut self.mons[j], &self.e); if m.catch.is_none() && !e.locked { m.catch = Some(Surf::new(&e.g, Id(m.id, Part::Catch, e.serial()), &m.out, None, false)); } } }
    }
    fn close(&mut self, i: usize) {
        let (m, e) = (&mut self.mons[i], &self.e);
        m.catch = None;
        if !m.open && !m.peek { return; }
        let was = m.open;
        e.drop_chat(m.id);
        // Leaving the password card in any way means no.
        if was && m.mode == Mode::Unlock && !e.st["unlock"].is_null() { e.unlock(None, None); }
        // So does leaving a list that a program waits for.
        if let Some(l) = m.list.first().filter(|l| was && m.mode == Mode::List && l.2 .0 == ":answer") { if e.asks().iter().any(|a| a["id"] == l.2 .1["id"] && a["firm"] == true) { e.call("dot.answer", json!({ "id": l.2 .1["id"], "choice": -1 })); } }
        (m.open, m.peek, m.mode, m.look) = (false, false, Mode::Fan, (0.0, 0.0));
        m.q.clear(); m.pre.clear(); m.cur = 0; m.talk.clear(); m.past.clear(); m.mull = 0; m.list.clear(); m.flash.clear(); m.hover = Hover::None; m.dial = false; m.seek = None; m.keyed = false; m.hint = None;
        for t in [T::Bye, T::Meters, T::Lists, T::Count, T::Peek, T::Flash] { e.cancel(m.id, t); }
        if was { e.icons.borrow_mut().thumbs.clear(); }
        // Let go of the keyboard at once, not when the animation ends.
        if let Some(f) = m.fan.as_ref().filter(|_| was) { f.quiet(); f.region(&e.g, &[]); }
        m.sit = false;
        m.area(e);
        m.aim(e, 24.0);
        e.later(m.id, 900, T::Think);
        self.rest(i);
        if was { (self.e.clips, self.e.tunes) = (Value::Null, Value::Null); for m in &mut self.mons { m.catch = None; } }
    }
    /// A click elsewhere. It folds everything away, but not a password card: that one is too easily lost, and only Escape or the dot refuses.
    fn leave(&mut self) { match self.mons.iter_mut().find(|m| m.open && m.mode == Mode::Unlock) { Some(m) => m.nope(), None => self.close_all() } }
    fn close_all(&mut self) { for i in 0..self.mons.len() { self.close(i) } }
    fn mode(&mut self, i: usize, mode: Mode) {
        let m = &mut self.mons[i];
        self.e.drop_chat(m.id);
        m.mode = mode; m.q.clear(); m.pre.clear(); m.cur = 0; m.talk.clear(); m.past.clear(); m.mull = 0; m.sel = 0; m.mid_id.clear(); m.mid_at = 0; m.lit = mode == Mode::Clip; m.step_by = 0; m.day = if mode == Mode::Vol { 0 } else { crate::dot::today() }; m.seek = None;
        if mode == Mode::Vol { m.who.clear(); }
        if m.keyed { (m.keyed, m.hover) = (false, Hover::None); }
        m.flash = if mode == Mode::Vol { format!("{}%", self.e.vol) } else { String::new() };
        if mode == Mode::Msg { self.e.unread.clear(); self.signs(); }
        self.typing_by(mode);
        if matches!(mode, Mode::Media | Mode::Clip) { (self.e.clips, self.e.tunes, self.e.looks) = (Value::Null, Value::Null, 0); self.lists(i); }
        if matches!(mode, Mode::Net | Mode::Blue) { (self.e.nets, self.e.blues, self.e.looks, self.e.trouble) = (Value::Null, Value::Null, 0, None); self.lists(i); }
        self.redo(i);
    }
    /// Opens a fan from another one, or goes back if it is that one already.
    fn go(&mut self, i: usize, to: Mode) { let to = if self.mons[i].mode == to { Mode::Fan } else { to }; if to == Mode::Media { self.mons[i].who.clear(); } self.mode(i, to) }
    /// An input method must not see passwords, or offer words for them. Where W, A, S and D are arrows, it would swallow them.
    fn typing_by(&self, mode: Mode) {
        let Some(t) = &self._ime else { return };
        if (matches!(mode, Mode::Pass | Mode::Unlock) || mode.steers()) { t.disable(); } else { t.enable(); t.set_content_type(ime::ContentHint::None, ime::ContentPurpose::Normal); }
        t.commit();
    }
    /// A program waits for a password.
    fn unlock(&mut self) {
        if self.mons.is_empty() { return; }
        let i = self.mons.iter().position(|m| m.open).unwrap_or(self.focused());
        if !self.mons[i].open { self.open(i, Mode::Fan) }
        self.e.cancel(self.mons[i].id, T::Bye);
        self.mode(i, Mode::Unlock);
        (self.mons[i].tick, self.mons[i].first, self.mons[i].oops) = (self.e.st["unlock"]["extra"]["choice"]["on"] == true, None, "");
        self.redo(i);
        self.count(i);
    }
    /// The seconds that are left, at the dot.
    fn count(&mut self, i: usize) {
        let (m, e) = (&mut self.mons[i], &self.e);
        if m.mode != Mode::Unlock || e.locked { return; }
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_secs();
        m.flash = format!("0:{:02}", e.st["unlock"]["until"].as_u64().unwrap_or(0).saturating_sub(now).min(59));
        m.aim(e, 0.0);
        e.later(m.id, 1000, T::Count);
    }
    /// The player only tells how far it is when asked: at once, and then every five seconds.
    fn tune_again(&mut self, i: usize, ms: u64) { self.e.looks = 0; self.e.later(self.mons[i].id, ms, T::Lists); }
    fn seek(&mut self, i: usize, to: impl Fn(f64, f64) -> f64) {
        let Some(p) = self.e.tune(&self.mons[i].who).cloned() else { return };
        let (at, len) = self.e.played(&p);
        if len <= 0.0 { return; }
        let to = to(at, len).clamp(0.0, len);
        self.e.call("media.seek", json!({ "player": p["player"], "position": to }));
        // Show the new place now. The player is asked again a moment later.
        if let Some(q) = self.e.tunes.as_array_mut().into_iter().flatten().find(|q| q["player"] == p["player"]) { q["position"] = json!(to - if p["playing"] == true { self.e.tuned.elapsed().as_secs_f64() } else { 0.0 }); }
        self.tune_again(i, 400);
        self.redo(i);
    }
    /// Moves the dot to the next corner or edge in a direction, with the fan still open.
    fn shove(&mut self, i: usize, dx: f64, dy: f64) {
        let (m, e) = (&mut self.mons[i], &self.e);
        let next = |v: f64, d: f64| if d > 0.0 { [0.0, 0.5, 1.0].into_iter().find(|s| *s > v + 0.01).unwrap_or(1.0) } else if d < 0.0 { [1.0, 0.5, 0.0].into_iter().find(|s| *s < v - 0.01).unwrap_or(0.0) } else { v };
        let to = (next(m.at.0, dx), next(m.at.1, dy));
        if to == m.at { return; }
        (m.at, m.home, m.fan, m.waiting, m.seat) = (to, to, None, false, None);
        m.pieces.clear();
        m.aim(e, 18.0);
        m.snap(e);
        self.homes[&m.name] = json!([to.0, to.1]);
        self.homes[format!("{} wall", m.name)] = Value::Null;
        e.later(m.id, 400, T::Save);
        self.redo(i);
    }
    /// Asks what is in range, again and again while that fan is open.
    fn lists(&mut self, i: usize) {
        let (m, e) = (&self.mons[i], &mut self.e);
        let find = json!({ "find": m.mode == Mode::Blue || e.looks.is_multiple_of(5) });
        let (what, args, on, ms) = match m.mode { Mode::Net => ("network.list", find, e.st["network"]["wifi"] == true, 2500), Mode::Blue => ("bluetooth.list", find, e.st["bluetooth"]["on"] == true, 2500),
            Mode::Clip => ("clipboard.list", json!({}), true, 0), Mode::Media => ("media.list", json!({}), e.looks.is_multiple_of(5), 1000), _ => return };
        if on { e.asked = Some((e.call(what, args), m.mode)); }
        e.looks += 1;
        if ms > 0 { e.later(m.id, ms, T::Lists); }
        if m.mode == Mode::Media { self.redo(i); }
    }
    fn join(&mut self, i: usize, id: String, action: &str, args: Value) { self.e.trouble = None; self.e.busy = Some((self.e.call(action, args), id)); self.redo(i); }
    fn password(&mut self, i: usize, name: &str, why: &str) { let m = &mut self.mons[i]; (m.who, m.prompt) = (name.into(), why.into()); self.mode(i, Mode::Pass); }
    fn blink(&mut self, i: usize) {
        let (m, e) = (&mut self.mons[i], &self.e);
        if e.asleep || (m.full && !m.open) { return; }
        m.s[B].t = 0.1; m.dirty = true;
        // Often would be restless, and every swing costs a second of drawing. A large cat costs more, so it does it less.
        if m.open || e.cat() && e.rand() < if m.sit { 0.02 } else { 0.06 } { m.wag(e); }
        e.later(m.id, 95, T::Open);
    }
    fn hop(&mut self, i: usize) { let (m, e) = (&mut self.mons[i], &self.e); if !e.locked && !m.full && !m.open && !m.peek { m.aim(e, 15.0); m.s[Y].v = if m.s[Y].t > 60.0 { -420.0 } else { 420.0 }; } }
    /// The dot shows at most one sign. Questions come before messages.
    fn signs(&mut self) {
        let (n, approve, pick) = (self.focused(), self.e.asks().iter().any(|a| a["approval"] == true), self.e.asks().iter().any(|a| a["approval"] != true));
        for (i, m) in self.mons.iter_mut().enumerate() {
            let s = if self.e.locked { "" } else if i != n && m.sig.is_empty() { "" } else if approve { "ask" } else if pick { "pick" } else if !self.e.unread.is_empty() { "msg" } else { "" };
            if m.sig != s { m.sig = s.into(); m.aim(&self.e, 15.0); }
        }
    }

    // What the daemon says
    fn changed(&mut self, key: &str, v: Value) {
        let held = self.e.props();
        let old = self.e.st.insert(key.into(), v).unwrap_or(Value::Null);
        if key == "config" {
            let look = |c: &Value| (c["wallpaper"].clone(), Some(c["face"].clone()).filter(|f| c["avatar_theme"] == true && crate::scene::colors(f.as_str().unwrap_or("")).is_some()));
            let c = &self.e.st["config"];
            let other = look(&old) != look(c);
            self.e.theme = Theme::read(c, self.e.theme.age + 1);
            self.e.labels.borrow_mut().clear();
            let k = self.mons.iter().fold(1.0f64, |a, m| a.max(m.scale));
            self.e.icons.borrow_mut().setup(c["icon_theme"].as_str().unwrap_or(""), k);
            self.sleep_timer();
            for i in 0..self.mons.len() { if other { self.wallpaper(i); } self.redo(i); self.rest(i); }
            return;
        }
        if self.e.props() != held { for m in &mut self.mons { m.aim(&self.e, 0.0); m.wag(&self.e); m.dirty = true; } }
        match key {
            "desktop" => self.desktop(),
            "lock" => self.lock_says(&old),
            "audio" => {
                let (a, now) = (&self.e.st["audio"], self.e.vol_mine.elapsed() > Duration::from_millis(400) && self.e.vol_busy.is_none());
                let muted = a["muted"] == true;
                if now { self.e.vol = a["level"].as_i64().unwrap_or(0); self.e.vol_app.0.clear(); }
                // Changed by a key or another program: show it at the dot, like an on-screen display.
                if !old.is_null() && !a.is_null() && (old["level"] != a["level"] || old["muted"] != a["muted"]) && !self.mons.iter().any(|m| m.open) && !self.mons.is_empty() {
                    let t = if muted { "Muted".into() } else { format!("{}%", a["level"]) };
                    self.flash(t);
                }
                for i in 0..self.mons.len() { if self.mons[i].open { if self.mons[i].mode == Mode::Vol { self.sound(i) } self.mons[i].dirty = true; } }
            }
            "notifications" => self.notes(&old),
            "unlock" => {
                let (now, at) = (&self.e.st["unlock"], self.mons.iter().position(|m| m.open && m.mode == Mode::Unlock));
                match at {
                    Some(i) if now.is_null() => { self.close(i); self.signs(); }
                    Some(i) if now["id"] == old["id"] => {
                        let wrong = old["busy"] == true && now["busy"] != true && now["note"].as_str().is_some_and(|n| !n.is_empty());
                        self.redo(i); self.count(i);
                        if wrong { self.mons[i].nope(); }
                    }
                    _ => if !now.is_null() { self.unlock() },
                }
            }
            "asks" => {
                let had: HashSet<String> = old.as_array().into_iter().flatten().map(|a| a["id"].to_string()).collect();
                let new = self.e.asks().iter().find(|a| !had.contains(&a["id"].to_string())).cloned();
                self.signs();
                for i in 0..self.mons.len() { if self.mons[i].open && (self.mons[i].mode == Mode::Ask || self.mons[i].mode == Mode::List && self.mons[i].list.first().is_some_and(|l| l.2 .0 == ":answer" && !self.e.asks().iter().any(|a| a["id"] == l.2 .1["id"]))) && new.is_none() { self.close(i); } }
                if let Some(a) = new { if !self.mons.is_empty() { let i = self.focused(); if a["approval"] == true { self.hop(i) } else if !self.mons.iter().any(|m| m.open && m.mode == Mode::Unlock) { self.ask(i) } } }
            }
            "media" => for i in 0..self.mons.len() { if self.mons[i].open { if self.mons[i].mode == Mode::Media { self.tune_again(i, 100) } else if self.mons[i].mode == Mode::Fan { self.redo(i) } } },
            _ => for i in 0..self.mons.len() { if self.mons[i].open && matches!(self.mons[i].mode, Mode::Fan | Mode::Net | Mode::Blue) {
                if self.mons[i].mode != Mode::Fan && ["network", "bluetooth"].contains(&key) { self.e.later(self.mons[i].id, 150, T::Lists); }
                self.redo(i)
            } },
        }
    }
    fn flash(&mut self, t: String) {
        let i = self.focused();
        let (m, e) = (&mut self.mons[i], &self.e);
        if m.full { return; }
        m.flash = t;
        m.aim(e, 20.0);
        e.later(m.id, 1300, T::Flash);
    }
    fn notes(&mut self, old: &Value) {
        let ids = |v: &Value| -> HashSet<u64> { v["list"].as_array().into_iter().flatten().filter_map(|n| n["id"].as_u64()).collect() };
        let (had, now) = (ids(old), ids(&self.e.st["notifications"]));
        self.e.unread.retain(|i| now.contains(i));
        let new: Vec<u64> = now.difference(&had).copied().collect();
        if !old.is_null() && !new.is_empty() && !self.mons.is_empty() {
            self.e.unread.extend(&new);
            let i = self.focused();
            let last = self.e.st["notifications"]["list"].as_array().and_then(|l| l.last()).cloned().unwrap_or(Value::Null);
            self.signs();
            let (m, urgent) = (&mut self.mons[i], last["urgency"] == 2);
            if !m.open && !self.e.locked && self.e.st["config"]["popups"] == true && last["urgency"] != 0 && (!m.full || urgent) {
                if m.roll { m.fan = None; m.waiting = false; m.roll = false; }
                (m.peek, m.mode) = (true, Mode::Peek);
                if !urgent { self.e.later(m.id, 6000, T::Peek) }
                self.redo(i);
            } else { self.hop(i); }
        } else { self.signs(); }
        for i in 0..self.mons.len() {
            if self.mons[i].open && matches!(self.mons[i].mode, Mode::Msg | Mode::One) { if now.is_empty() { self.close(i) } else if self.mons[i].mode == Mode::One && !now.contains(&self.mons[i].one) { self.mode(i, Mode::Msg) } else { self.e.unread.clear(); self.redo(i) } }
            else if self.mons[i].open && self.mons[i].mode == Mode::Fan { self.redo(i) }
            else if self.mons[i].peek { if new.is_empty() && now.len() < had.len() { self.close(i) } else { self.redo(i) } }
        }
    }
    // The lock
    /// The daemon says: lock, that password was wrong, open, or it is over.
    fn lock_says(&mut self, old: &Value) {
        let now = self.e.st["lock"].clone();
        if now.is_null() {
            if !self.e.locked { return; }
            (self.held, self.shut) = (None, false);
            for m in &mut self.mons { m.lock = None; }
            self.close_all();
            self.e.locked = false;
            self.sleep_timer();
            // The screen is looked at as if for the first time, so no workspace wheel turns.
            for m in &mut self.mons { m.desk = Value::Null; }
            self.desktop();
            return self.signs();
        }
        if !self.e.locked {
            self.close_all();
            self.e.locked = true;
            self.signs();
            for i in 0..self.mons.len() {
                let (m, e) = (&mut self.mons[i], &self.e);
                for t in [T::Sit, T::Land, T::Unroll, T::Flash] { e.cancel(m.id, t); }
                (m.roll, m.full, m.drag) = (false, false, false);
                m.look = (0.0, 0.0); m.flash.clear();
                self.rest(i);
            }
            self.sleep_timer();
            // The windows slide away first. After a crash, or before the computer sleeps, there is no time for that.
            match self.mons.first() { Some(m) if now["quick"] != true => self.e.later(m.id, 420, T::Shut), _ => self.shut() }
        }
        if now["phase"] == "off" { return self.free(); }
        if let Some(i) = self.mons.iter().position(|m| m.open) {
            self.redo(i);
            if old["busy"] == true && now["busy"] != true { self.mons[i].nope(); }
        }
    }
    fn tell(&self, v: Value) { let _ = (&self.e.sock).write_all(format!("{v}\n").as_bytes()); }
    fn shut(&mut self) {
        if self.held.is_some() || !self.e.locked { return; }
        let Some(l) = &self.locker else { return self.tell(json!({ "op": "lock_over", "failed": true })) };
        self.held = Some(l.lock(&self.e.g.qh, ()));
        for i in 0..self.mons.len() { self.cover(i); }
    }
    /// The lock of one monitor is a plain, solid colour. The wallpaper and the dot are the usual ones, which Hyprland shows above it, so nothing is
    /// drawn or kept twice, and it looks like an empty workspace.
    fn cover(&mut self, i: usize) {
        let (m, e) = (&mut self.mons[i], &self.e);
        if let Some(l) = self.held.as_ref().filter(|_| m.lock.is_none()) { m.lock = Some(Surf::lock(&e.g, Id(m.id, Part::Lock, e.serial()), &m.out, l)); }
    }
    /// The password was right. The card folds, and then the lock goes.
    fn free(&mut self) {
        if !self.shut { return; }
        self.close_all();
        match self.mons.first() { Some(m) => self.e.later(m.id, 260, T::Free), None => self.release() }
    }
    fn release(&mut self) {
        if let Some(l) = self.held.take() { l.unlock_and_destroy(); }
        for m in &mut self.mons { m.lock = None; }
        self.shut = false;
        // The lock has to be gone before the windows slide back, or nobody would see them do it.
        let _ = self.conn.flush();
        self.tell(json!({ "op": "lock_over" }));
    }
    /// Opens the password card, on the monitor with the pointer.
    fn card(&mut self) {
        if self.mons.is_empty() || self.e.st["lock"]["phase"] != "on" { return; }
        let i = self.ptr.on.and_then(|p| self.mon(p.0)).unwrap_or(self.focused());
        self.open(i, Mode::Unlock);
        self.typing_by(Mode::Unlock);
    }
    /// At the lock every letter opens the card and already counts. Super opens and folds it. Returns whether the key still has to be typed.
    fn wakes(&mut self, sym: xkb::Keysym, text: &str) -> bool {
        use xkb::Keysym as K;
        let at = self.mons.iter().position(|m| m.open);
        if matches!(sym, K::Super_L | K::Super_R) { match at { Some(i) => self.close(i), None => self.card() } return false; }
        if at.is_some() { return true; }
        let letter = !text.is_empty() && !text.chars().any(char::is_control);
        if letter || matches!(sym, K::Return | K::KP_Enter) { self.card(); }
        letter && text != " " && self.mons.iter().any(|m| m.open)
    }

    fn desktop(&mut self) {
        if self.e.locked { return; }
        let l = self.e.st["desktop"]["monitors"].as_array().cloned().unwrap_or_default();
        for i in 0..self.mons.len() {
            let Some(d) = l.iter().find(|d| d["name"] == self.mons[i].name.as_str()) else { continue };
            let (m, e) = (&mut self.mons[i], &self.e);
            if m.desk == *d { continue }
            let (first, was) = (m.desk.is_null(), m.active());
            m.desk = d.clone();
            let full = d["full"] == true;
            if full != m.full { m.full = full; if full { m.at = m.home; m.scan = None; } m.aim(e, 12.0); }
            let now = m.active();
            if first { m.aim(e, 0.0); m.s[18].c = m.s[18].t; }
            else if now != was {
                if !m.open && !m.peek {
                    m.wide = 0.0; m.roll = true; m.scan = None; m.turn = (now - was).signum() as f64;
                    m.aim(e, 24.0);
                    m.look_turn(false);
                    e.later(m.id, 330, T::Land);
                    e.later(m.id, 1150, T::Unroll);
                }
                m.aim(e, 24.0);
            }
            if m.open && m.mode == Mode::Fan { m.area(e); m.aim(e, 18.0); }
            e.later(m.id, if m.roll { 1900 } else { 650 }, T::Think);
            self.rest(i);
        }
    }

    // Lists: tray menus, power, and questions from scripts
    fn show_list(&mut self, i: usize, prompt: &str, list: Vec<(String, String, Act)>) { if !self.mons[i].open { self.open(i, Mode::Fan) } self.mode(i, Mode::List); self.mons[i].prompt = prompt.into(); self.mons[i].list = list; self.redo(i); }
    /// The history of what was copied, as a list to read and search. What is typed and chosen already stays.
    fn clips(&mut self, i: usize) {
        if self.mons[i].mode != Mode::List { self.mode(i, Mode::List); self.mons[i].prompt.clear(); }
        self.mons[i].list = self.e.clips.as_array().into_iter().flatten().map(|c| {
            let (t, pic) = (c["text"].as_str().unwrap_or(""), c["picture"] == true);
            (if pic { format!("clip:{}", c["id"]) } else { String::new() }, if pic { format!("Picture, {t}") } else { t.split_whitespace().collect::<Vec<_>>().join(" ") }, (":clip".to_string(), c["id"].clone()))
        }).collect();
        self.redo(i);
    }
    fn ask(&mut self, i: usize) {
        let Some(a) = self.e.asks().first().cloned() else { return };
        if a["approval"] == true { if self.mons[i].open { self.mode(i, Mode::Ask) } else { self.open(i, Mode::Ask) } return }
        let icon = |n: usize| match a["icons"][n].as_str().unwrap_or("") { "" => String::new(), s if s.starts_with(['@', '/']) => s.into(), s => crate::apps::icon_for(&self.e.apps, s) };
        let mut l: Vec<_> = a["options"].as_array().into_iter().flatten().enumerate().map(|(n, o)| (icon(n), o.as_str().unwrap_or("").to_string(), (":answer".to_string(), json!({ "id": a["id"], "choice": n })))).collect();
        if let Some(t) = a["tick"].as_str() { l.push((String::new(), t.into(), (":tick".into(), Value::Null))); }
        self.mons[i].tick = false;
        self.show_list(i, a["text"].as_str().unwrap_or(""), l);
    }
    fn act(&mut self, i: usize, (a, v): Act, right: bool) {
        let on = |k: &str, f: &str, st: &Map<String, Value>| st[k][f] == true;
        match a.as_str() {
            ":none" => {}
            ":dot" => if self.mons[i].open { self.close(i) } else if self.mons[i].peek { self.close(i); self.click(i) } else { self.click(i) },
            ":wifi" | ":bt" if right => { let (k, f, a) = if a == ":wifi" { ("network", "wifi", "network.set_wifi") } else { ("bluetooth", "on", "bluetooth.set_power") }; let was = on(k, f, &self.e.st); self.e.call(a, json!({ "on": !was })); }
            ":wifi" => self.go(i, Mode::Net),
            ":bt" => self.go(i, Mode::Blue),
            ":face" => { let l = crate::config::FACES.iter().filter(|f| f.0 != self.e.face()).map(|f| (if f.0.contains("cat") { "@cat" } else { "@app" }.into(), f.1.into(), ("dot.set_face".into(), json!({ "name": f.0 })))).collect(); self.show_list(i, "Which one do you like?", l) }
            ":cal" => self.go(i, Mode::Cal),
            ":clips" => self.go(i, Mode::Clip),
            ":media" if right => { self.e.call("media.toggle", json!({})); }
            ":media" => self.go(i, Mode::Media),
            ":day" => { self.mons[i].pick(v.as_i64().unwrap_or(0)); self.redo(i) }
            ":sound" => {
                let (m, n) = (&mut self.mons[i], v.as_i64().unwrap_or(0));
                // The chosen one goes silent, any other one is turned to the top.
                if right || m.nearest(n) == m.day { let id = self.e.sounds().get(n as usize).map_or(String::new(), |s| s.id.clone()); return self.hush(&id); }
                let to = m.nearest(n);
                m.turn_to(&self.e, to);
                self.sound(i)
            }
            ":louder" => { let n = self.e.level(&self.mons[i].who) + v.as_i64().unwrap_or(0); self.dial(i, n) }
            ":month" => { self.mons[i].month(v.as_i64().unwrap_or(0)); self.redo(i) }
            ":tune" => { self.mons[i].who = v.as_str().unwrap_or("").into(); self.redo(i) }
            ":clip" if right => {
                self.e.call("clipboard.delete", json!({ "id": v }));
                if let Value::Array(l) = &mut self.e.clips { l.retain(|c| c["id"] != v); }
                // The next one takes its place.
                if self.e.clips.as_array().is_some_and(|l| l.is_empty()) { self.mode(i, Mode::Clip) } else { self.clips(i) }
            }
            ":clip" => { self.e.copying = Some(self.e.call("clipboard.copy", json!({ "id": v }))); self.close(i); }
            ":net" => {
                let name = v["name"].as_str().unwrap_or("").to_string();
                let id = format!("w:{name}");
                if v["connected"] == true { self.e.call("network.disconnect", json!({})); }
                else if v["needs"] == "setup" { self.e.trouble = Some((id, "needs a login name".into())); self.redo(i) }
                else if v["needs"] == "password" { self.password(i, &name, "Type the password, then press Enter.") }
                else { self.join(i, id, "network.connect", json!({ "name": name })) }
            }
            ":blue" => { let a = v["address"].as_str().unwrap_or(""); if v["connected"] == true { self.e.call("bluetooth.disconnect", json!({ "address": a })); } else { self.join(i, format!("b:{a}"), "bluetooth.connect", json!({ "address": a })) } }
            ":note" => if right { self.e.call("notification.close", json!({ "id": v })); } else {
                self.mons[i].one = v.as_u64().unwrap_or(0);
                if self.mons[i].open { self.mode(i, Mode::One) } else { self.e.unread.clear(); self.open(i, Mode::One) }
            },
            ":vol" => if right { self.e.call("audio.set_mute", json!({})); } else { self.go(i, Mode::Vol) },
            ":bell" => if self.mons[i].mode == Mode::Msg { self.mode(i, Mode::Fan) } else { let any = self.e.st["notifications"]["list"].as_array().is_some_and(|l| !l.is_empty()); self.mode(i, if any { Mode::Msg } else { Mode::Quiet }) }
            ":space" => {
                let id = self.mons[i].desk["list"][v.as_u64().unwrap_or(0) as usize]["id"].as_i64().unwrap_or(1);
                // With separate sets of ten, the number keys count from 1 on every monitor. So does this.
                let mut sets: Vec<i64> = self.mons.iter().map(|m| (m.active() - 1) / 10).collect(); let n = sets.len(); sets.sort(); sets.dedup();
                self.e.call("workspace.go", json!({ "number": if n > 1 && sets.len() == n { (id - 1) % 10 + 1 } else { id } }));
            }
            ":row" => { self.mons[i].sel = v.as_u64().unwrap_or(0) as usize; self.enter(i, false) }
            ":answer" => {
                let (m, mut v) = (&mut self.mons[i], v);
                if m.list.iter().any(|l| l.2 .0 == ":tick") { v["tick"] = json!(m.tick); }
                // An empty list tells `close` that there is an answer.
                m.list.clear();
                self.e.call("dot.answer", v); self.close(i);
            }
            // After it, Enter means the password again.
            ":tick" => { let m = &mut self.mons[i]; (m.tick, m.keyed, m.hover) = (!m.tick, false, Hover::None); self.redo(i) }
            ":sure" => if v == true { let m = &mut self.mons[i]; (m.keyed, m.hover) = (false, Hover::None); self.e.unlock(Some(""), None) } else { self.close(i) },
            ":snip" => { self.close(i); self.e.call("screen.capture", json!({})); }
            ":power" => {
                let l = [("lock", "Lock", "system.lock"), ("moon", "Sleep", "system.sleep"), ("power", "Log out", "system.log_out"), ("power", "Restart", "system.restart"), ("power", "Shut down", "system.shut_down")];
                self.show_list(i, "What should the computer do?", l.map(|(g, t, a)| (format!("@{g}"), t.to_string(), (a.to_string(), json!({})))).to_vec());
            }
            ":tray" => if v["has_menu"] == true && (right || v["menu_only"] == true) { self.mons[i].prompt = v["title"].as_str().unwrap_or("").into(); let c = self.e.call("tray.menu", json!({ "item": v["item"] })); self.e.menu = Some((c, self.mons[i].id)); self.homes["tray"] = v["item"].clone(); }
                else { self.e.call("tray.activate", json!({ "item": v["item"] })); self.close(i); },
            _ => {
                self.e.call(&a, v);
                if a.starts_with("media.") && self.mons[i].mode == Mode::Media { self.tune_again(i, 300) }
                if matches!(self.mons[i].mode, Mode::List | Mode::Msg | Mode::One) && !a.starts_with("notification.") || a == "notification.act" { self.close(i) }
            }
        }
    }
    fn drop_dot(&mut self, i: usize) {
        let (m, e) = (&mut self.mons[i], &self.e);
        m.drag = false;
        m.reach(e, false);
        if m.perch {
            m.aim(e, 14.0);
            // It walks back to its place in the scene.
            if e.scene() { return; }
            m.seat = Some(m.at);
            self.homes[format!("{} wall", m.name)] = json!([m.at.0, m.at.1]);
            return e.later(m.id, 400, T::Save);
        }
        m.home = m.settle(m.home);
        m.at = m.home;
        m.aim(e, 14.0);
        self.homes[&m.name] = json!([m.home.0, m.home.1]);
        e.later(m.id, 400, T::Save);
        e.later(m.id, 1500, T::Think);
    }
    fn click(&mut self, i: usize) {
        if self.e.locked { return self.card(); }
        match self.mons[i].sig.as_str() { "ask" | "pick" => self.ask(i), "msg" => self.open(i, Mode::Msg), _ => self.open(i, Mode::Fan) }
    }

    // Typing
    /// `right` does what a right click would.
    fn enter(&mut self, i: usize, right: bool) {
        if let Some(a) = self.mons[i].chosen() { return self.act(i, a, right); }
        let m = &mut self.mons[i];
        match m.mode {
            Mode::Ask => { if let Some(a) = self.e.asks().iter().find(|a| a["approval"] == true) { let id = a["id"].clone(); self.act(i, (":answer".into(), json!({ "id": id, "choice": -1 })), false) } return }
            Mode::List => { let a = m.pieces.iter().filter(|p| p.live && p.id == "reply").flat_map(|p| &p.look.items).find(|x| x.kind == crate::paint::Kind::Sel).and_then(|x| x.act.clone()); if let Some(a) = a { self.act(i, a, right) } return }
            Mode::Pass => {
                let (name, p) = (m.who.clone(), std::mem::take(&mut m.q));
                if p.is_empty() { return; }
                self.mode(i, Mode::Net);
                (self.mons[i].mid_id, self.mons[i].lit) = (format!("w:{name}"), true);
                return self.join(i, format!("w:{name}"), "network.connect", json!({ "name": name, "password": p }));
            }
            Mode::Unlock => {
                if self.e.locked {
                    if self.e.st["lock"]["busy"] == true || m.q.is_empty() { return; }
                    let p = std::mem::take(&mut m.q);
                    m.cur = 0;
                    self.tell(json!({ "op": "open_lock", "password": p }));
                    return self.redo(i);
                }
                let (p, x) = (std::mem::take(&mut m.q), &self.e.st["unlock"]["extra"]);
                m.cur = 0;
                if p.is_empty() || self.e.st["unlock"]["busy"] == true { return self.redo(i); }
                m.oops = "";
                if x["fresh"] == true {
                    match m.first.take() { None => { m.first = Some(p); return self.redo(i) } Some(f) if f != p => { m.oops = "These two were not the same."; m.nope(); return self.redo(i) } _ => {} }
                }
                self.e.unlock(Some(&p), (!x["choice"].is_null()).then_some(m.tick));
                return self.redo(i)
            }
            Mode::Cal => { m.day = crate::dot::today(); return self.redo(i) }
            Mode::Vol => { let id = m.who.clone(); return self.hush(&id) }
            Mode::Media => { let id = json!({ "player": m.who }); return self.act(i, ("media.toggle".into(), id), false) }
            Mode::Net | Mode::Blue | Mode::Msg | Mode::Clip => { let a = m.pieces.iter().find(|p| p.live && p.look.lit).and_then(|p| p.look.items[0].act.clone()); if let Some(a) = a { self.act(i, a, right) } return }
            Mode::Chat => {}
            Mode::Fan => return,
            _ => return self.close(i),
        }
        let q = m.q.trim().to_string();
        if q.is_empty() { return self.close(i); }
        let sum = crate::launcher::sum(&q);
        let h = if sum.is_none() { m.hits.get(m.sel).cloned() } else { None };
        if h.as_ref().is_some_and(|h| h.act == ":ask") { return self.ask_cat(i, q); }
        let done = match (&sum, &h) { (Some(s), _) => s.clone(), (_, Some(h)) if h.act.starts_with(':') => { let a = (h.act.clone(), Value::Null); return self.act(i, a, false) } (_, Some(h)) => h.done.clone(), _ => return };
        self.uid += 1;
        m.talk.push((self.uid, q, done));
        m.q.clear(); m.cur = 0; m.sel = 0;
        let (id, quick) = (m.id, h.as_ref().is_some_and(|h| h.closes));
        if let Some(h) = h { self.e.call(&h.act, h.args); }
        // It heard you, and is glad about it for a moment.
        (m.look, m.wide) = ((0.0, 0.0), 2.5);
        self.e.later(id, 900, T::Look);
        self.redo(i);
        self.blink(i);
        self.e.later(id, if quick { 450 } else { 3200 }, T::Bye);
    }
    fn ask_cat(&mut self, i: usize, q: String) {
        self.uid += 1;
        let (m, e) = (&mut self.mons[i], &self.e);
        // One that was still being answered stays as far as it got.
        if m.mull > 0 { if let Some(t) = m.talk.last_mut() { t.2 += "…"; } }
        e.chat(m.id, self.uid, &q, &m.past[m.past.len().saturating_sub(6)..]);
        m.talk.push((self.uid, q, String::new()));
        m.q.clear(); m.cur = 0; m.sel = 0;
        (m.mull, m.wide, m.look) = (1, 0.0, (0.0, 0.0));
        for t in [T::Bye, T::Look] { e.cancel(m.id, t); }
        e.later(m.id, 250, T::Mull);
        m.wag(e);
        self.redo(i);
    }
    /// A piece of the answer, or all of it, or why there is none.
    fn heard(&mut self, (_, line, mon): (u64, u64, u32), text: Result<&str, &str>, over: bool) {
        if over { self.e.chat.set(None); }
        let Some(i) = self.mon(mon) else { return };
        let (m, e) = (&mut self.mons[i], &self.e);
        let Some(t) = m.talk.iter_mut().find(|t| t.0 == line) else { return };
        t.2 = match text { Ok(s) => s.into(), Err(s) => format!("I could not ask: {s}.") };
        if over && text.is_ok() { let t = (t.1.clone(), t.2.clone()); m.past.push(t); }
        m.mull = !over as u8 * 2;
        if !over { m.muse(e); return self.redo(i); }
        e.cancel(m.id, T::Mull);
        if text.is_err() { m.look = (0.0, 0.0); m.nope(); } else { (m.look, m.wide) = ((0.0, 0.0), 2.5); m.wag(e); }
        e.later(m.id, 1100, T::Look);
        // Time to read it. Typing, a click elsewhere or Escape end that sooner.
        e.later(m.id, 60_000, T::Bye);
        m.aim(e, 14.0);
        self.redo(i);
    }
    fn insert(&mut self, i: usize, s: &str) {
        let s: String = s.chars().filter(|c| !c.is_control()).collect();
        if s == " " && (self.mons[i].keyed || matches!(self.mons[i].mode, Mode::Media | Mode::Vol)) { return self.enter(i, false); }
        // Typing on the clipboard fan searches all of it.
        if self.mons[i].mode == Mode::Clip && !s.trim().is_empty() {
            self.clips(i);
        }
        if self.mons[i].mode.steers() { self.typing_by(Mode::Fan); }
        let m = &mut self.mons[i];
        // Typing on a fan always starts the chat.
        if (m.sub() || matches!(m.mode, Mode::Media | Mode::Cal | Mode::Vol)) && s != " " { m.mode = Mode::Fan; m.flash.clear(); }
        if m.mode == Mode::Unlock { if self.e.st["unlock"]["extra"]["confirm"] == true { return; } (m.keyed, m.hover) = (false, Hover::None); }
        if s.is_empty() || m.q.len() + s.len() > 300 || !matches!(m.mode, Mode::Fan | Mode::Chat | Mode::List | Mode::Pass | Mode::Unlock) || (m.mode == Mode::Fan && s == " ") { return; }
        m.q.insert_str(m.cur, &s);
        m.cur += s.len(); m.sel = 0;
        self.typed(i);
    }
    fn typed(&mut self, i: usize) { let m = &mut self.mons[i]; self.e.cancel(m.id, T::Bye); 
        // It listens: the eyes are on what you type, with a small nod for each letter. From a password it looks away.
        let (to, n) = (if m.s[X].c > m.w / 2.0 { -4.5 } else { 4.5 }, m.q.chars().count());
        let word = m.q.ends_with(' ') && m.cur == m.q.len();
        m.look = if n == 0 { (0.0, 0.0) } else if matches!(m.mode, Mode::Pass | Mode::Unlock) { (-to, -3.0) } else { (to, if n % 2 == 1 { 2.2 } else { 0.4 }) };
        m.aim(&self.e, 24.0);
        self.redo(i);
        if word { self.blink(i); }
    }
    fn key(&mut self, code: u32) {
        let k = xkb::Keycode::new(code + 8);
        if self.e.locked { let Some((s, t)) = self.keys.state.as_ref().map(|s| (s.key_get_one_sym(k), s.key_get_utf8(k))) else { return }; if !self.wakes(s, &t) { return; } }
        let Some(i) = self.mons.iter().position(|m| m.open) else { return };
        let Some(st) = &self.keys.state else { return };
        let (mut sym, text) = (st.key_get_one_sym(k), st.key_get_utf8(k));
        let has = |n: &str| st.mod_name_is_active(n, xkb::STATE_MODS_EFFECTIVE);
        let (ctrl, shift, other) = (has(xkb::MOD_NAME_CTRL), has(xkb::MOD_NAME_SHIFT), has(xkb::MOD_NAME_LOGO) || has(xkb::MOD_NAME_ALT));
        let alt = has(xkb::MOD_NAME_ALT) && !ctrl && !has(xkb::MOD_NAME_LOGO);
        // The key itself, whatever Shift makes of it.
        let c = st.get_keymap().key_get_syms_by_level(k, st.key_get_layout(k), 0).first().and_then(|s| s.key_char()).unwrap_or(' ').to_ascii_lowercase();
        let bar = sym == xkb::Keysym::space;
        let m = &mut self.mons[i];
        // The left hand reaches everything: these are the keys on the other side of the keyboard.
        // H, J, K and L do the same for those who know them from vim.
        let arrow = match c { 'w' | 'k' => Some(xkb::Keysym::Up), 'a' | 'h' => Some(xkb::Keysym::Left), 's' | 'j' => Some(xkb::Keysym::Down), 'd' | 'l' => Some(xkb::Keysym::Right), _ => None };
        // Where typing searches, they move until something is typed. With Shift they are letters, or nobody could look for "https".
        let vim = !shift && !text.chars().any(char::is_uppercase) && m.q.is_empty() && match m.mode { Mode::Clip => matches!(c, 'h' | 'j' | 'k' | 'l'), Mode::List => matches!(c, 'j' | 'k'), _ => false };
        if alt && (bar || c.is_ascii_alphanumeric()) {
            m.hint = Some(shift);
            if let Some((_, _, a, ..)) = m.hints().into_iter().find(|h| h.0.to_ascii_lowercase() == c) {
                // Held a little too long, the same key would already do something in the next fan.
                self.keys.held = None;
                let right = shift && m.mode == Mode::Fan && c.is_ascii_alphabetic();
                return self.act(i, a, right);
            }
            sym = match arrow { _ if bar => xkb::Keysym::Return, _ if c == 'q' => xkb::Keysym::BackSpace, Some(a) => a, None => return };
        } else if let Some(a) = arrow.filter(|_| !other && if ctrl { m.q.is_empty() && !matches!(m.mode, Mode::Pass | Mode::Unlock) } else { m.mode.steers() || vim }) { sym = a; }
        else if bar && !ctrl && !other && m.q.is_empty() && (m.keyed || m.sub() || matches!(m.mode, Mode::Media | Mode::Vol | Mode::Cal | Mode::One | Mode::List)) { return self.enter(i, shift); }
        let prev = |s: &str, c: usize| s[..c].char_indices().next_back().map_or(0, |x| x.0);
        let next = |s: &str, c: usize| s[c..].chars().next().map_or(c, |x| c + x.len_utf8());
        use xkb::Keysym as K;
        match sym {
            K::Escape => if m.mode == Mode::Pass { self.mode(i, Mode::Net) } else if matches!(m.mode, Mode::Fan | Mode::Ask | Mode::Unlock) || m.q.is_empty() { self.close(i) } else { m.q.clear(); m.cur = 0; self.typed(i) },
            K::Return | K::KP_Enter => self.enter(i, shift),
            K::Menu => self.enter(i, true),
            K::Delete if m.mode == Mode::Msg || m.clips() => self.enter(i, true),
            // One step back: to the messages, or to the main fan.
            K::BackSpace if matches!(m.mode, Mode::Net | Mode::Blue | Mode::Msg | Mode::Cal | Mode::Clip | Mode::Media | Mode::Vol | Mode::Quiet | Mode::One) || m.clips() && m.q.is_empty() => { let to = if m.mode == Mode::One { Mode::Msg } else { Mode::Fan }; self.mode(i, to) }
            K::Left | K::Right | K::Up | K::Down if ctrl && m.q.is_empty() && !matches!(m.mode, Mode::Pass | Mode::Unlock) => { let (x, y) = way(sym); self.shove(i, x, y) }
            // Both rings turn with A and D. W and S go a week back or on in the calendar, and make a sound louder or quieter.
            K::Up | K::Down if m.mode == Mode::Vol => { let n = self.e.level(&m.who) + if sym == K::Up { 5 } else { -5 }; self.dial(i, n) }
            K::Left | K::ISO_Left_Tab | K::Right | K::Tab if m.mode == Mode::Vol => { let to = m.day + if matches!(sym, K::Right | K::Tab) { 1 } else { -1 }; m.turn_to(&self.e, to); self.sound(i) }
            K::Page_Up | K::Page_Down if m.mode == Mode::Cal => { m.month(if sym == K::Page_Up { -1 } else { 1 }); self.redo(i) }
            K::Left | K::Right | K::Up | K::Down if m.mode == Mode::Cal && shift => { let (x, y) = way(sym); m.month((x + 12.0 * y) as i64); self.redo(i) }
            K::Up | K::Down if m.mode == Mode::Cal => { m.pick(m.day + if sym == K::Up { -7 } else { 7 }); self.redo(i) }
            K::Left | K::ISO_Left_Tab | K::Right | K::Tab if m.mode == Mode::Cal => { m.pick(m.day + if matches!(sym, K::Right | K::Tab) { 1 } else { -1 }); self.redo(i) }
            K::Home if m.mode == Mode::Cal => { m.day = crate::dot::today(); self.redo(i) }
            K::Left | K::Right if m.mode == Mode::Media && shift => { let id = json!({ "player": m.who }); self.act(i, (if sym == K::Left { "media.previous" } else { "media.next" }.into(), id), false) }
            K::Left | K::Right if m.mode == Mode::Media => { let d = if sym == K::Left { -5.0 } else { 5.0 }; self.seek(i, |at, _| at + d) }
            K::Up | K::Down | K::Tab if m.mode == Mode::Media => {
                let l: Vec<&str> = self.e.tunes.as_array().into_iter().flatten().filter_map(|p| p["player"].as_str()).collect();
                if let Some(n) = l.iter().position(|p| *p == m.who) { m.who = l[(n + if sym == K::Up { l.len() - 1 } else { 1 }) % l.len()].into(); self.redo(i) }
            }
            K::Left | K::Right | K::Up | K::Down if matches!(m.mode, Mode::Fan | Mode::One | Mode::Ask) => { let (x, y) = way(sym); m.choose(x, y, 0); self.redo(i) }
            K::Tab | K::ISO_Left_Tab | K::Up | K::Down if matches!(m.mode, Mode::Fan | Mode::One | Mode::Ask | Mode::Unlock) => { m.choose(0.0, 0.0, if matches!(sym, K::Tab | K::Down) { 1 } else { -1 }); self.redo(i) }
            // The first press only shows which one is chosen.
            K::Up | K::Down | K::Tab | K::Left | K::Right if m.sub() => { m.step_by = if !m.lit { 0 } else if matches!(sym, K::Up | K::Down) && m.upward() { if sym == K::Up { 1 } else { -1 } } else if matches!(sym, K::Up | K::Left) { -1 } else { 1 }; m.lit = true; self.redo(i) }
            K::Up | K::Down | K::Tab => {
                let n = if m.mode == Mode::List { let low = m.q.trim().to_lowercase(); m.list.iter().filter(|l| low.split_whitespace().all(|w| l.1.to_lowercase().contains(w))).count() } else { m.hits.len() };
                if n > 0 { m.sel = if sym == K::Up { (m.sel + n - 1) % n } else { (m.sel + 1) % n }; self.redo(i) }
            }
            K::Left => { m.cur = prev(&m.q, m.cur); self.redo(i) }
            K::Right => { m.cur = next(&m.q, m.cur); self.redo(i) }
            K::Home => { m.cur = 0; self.redo(i) }
            K::End => { m.cur = m.q.len(); self.redo(i) }
            K::BackSpace => {
                let from = if ctrl { let t = m.q[..m.cur].trim_end(); t.rfind(' ').map_or(0, |x| x + 1) } else { prev(&m.q, m.cur) };
                m.q.replace_range(from..m.cur, ""); m.cur = from; m.sel = 0; self.typed(i)
            }
            K::Delete => { let n = next(&m.q, m.cur); m.q.replace_range(m.cur..n, ""); self.typed(i) }
            K::u if ctrl => { m.q.clear(); m.cur = 0; self.typed(i) }
            _ if !ctrl && !other => self.insert(i, &text),
            _ => {}
        }
    }
    /// The knob follows the pointer. A track only jumps once it is let go.
    fn turn_dial(&mut self, i: usize) {
        let m = &mut self.mons[i];
        let (x, y) = (self.ptr.x + m.org.0, self.ptr.y + m.org.1);
        if m.mode == Mode::Vol { let n = (m.along(x) * 100.0).round() as i64; return self.dial(i, n); }
        m.seek = Some(m.share(x, y));
        self.redo(i)
    }
    /// Sets the volume of the chosen sound. Making one louder also ends its silence.
    fn dial(&mut self, i: usize, n: i64) {
        let (n, id) = (n.clamp(0, 100), self.mons[i].who.clone());
        let (was, muted) = self.e.sounds().iter().find(|s| s.id == id).map_or((n, false), |s| (s.level, s.muted));
        if muted && n > was { self.hush(&id); }
        if n != was || self.e.vol_busy.is_none() { self.e.volume(&id, n); }
        self.sound(i);
    }
    fn hush(&mut self, app: &str) { self.e.call("audio.set_mute", if app.is_empty() { json!({}) } else { json!({ "app": app }) }); }
    /// Shows the volume of the chosen sound at the dot and on its card.
    fn sound(&mut self, i: usize) {
        self.redo(i);
        let l = self.e.sounds();
        let m = &mut self.mons[i];
        let s = l.iter().find(|s| s.id == m.who).unwrap_or(&l[0]);
        m.flash = if s.muted { "Muted".into() } else { format!("{}%", s.level) };
        m.aim(&self.e, 18.0);
    }

    // Finding a clear place
    fn think(&mut self, i: usize) {
        let (m, e) = (&mut self.mons[i], &self.e);
        if self.capture.is_none() || e.st["config"]["dodge"] != true || m.scan.is_some() || m.open || m.peek || m.roll || m.full || m.perch || m.drag || m.over || e.asleep || m.dot.is_none() || m.waiting || m.s[X].c != m.s[X].t { return; }
        let mut todo = vec![m.at];
        if m.at != m.home { todo.push(m.home); }
        m.scan = Some(Scan { todo, got: vec![], tried: 0, buf: None, now: (0.0, 0.0) });
        self.look(i);
    }
    fn look(&mut self, i: usize) {
        let (m, e) = (&mut self.mons[i], &self.e);
        let Some(s) = &mut m.scan else { return };
        if let Some(p) = s.todo.pop() {
            s.now = p;
            let (cx, cy) = (EDGE + p.0 * (m.w - 2.0 * EDGE), EDGE + p.1 * (m.h - 2.0 * EDGE));
            self.capture.as_ref().unwrap().capture_output_region(0, &m.out, (cx - 36.0).round() as i32, (cy - 36.0).round() as i32, 72, 72, &e.g.qh, m.id);
            return;
        }
        let at = |p: (f64, f64)| s.got.iter().find(|g| g.0 == p).map_or(100.0, |g| g.1);
        let (now, home) = (at(m.at), at(m.home));
        let to = if m.at != m.home && home < 0.6 { Some(m.home) }
            else if now < 1.5 || m.moved.is_some_and(|t| t.elapsed() < Duration::from_secs(4)) { None }
            else {
                // Close to home is a little better than far away.
                let cost = |g: &((f64, f64), f64)| g.1 + 0.8 * (g.0 .0 - m.home.0).hypot(g.0 .1 - m.home.1);
                let best = s.got.iter().min_by(|a, b| cost(a).total_cmp(&cost(b))).filter(|b| b.0 != m.at && now - b.1 > 1.5 && b.1 < now * 0.5).map(|b| b.0);
                if best.is_none() && s.tried < SPOTS.len() {
                    let far = |a: (f64, f64), b: (f64, f64)| ((a.0 - b.0) * m.w).hypot((a.1 - b.1) * m.h);
                    s.todo = SPOTS[s.tried].iter().copied().filter(|p| far(*p, m.at) > 74.0 && *p != m.home).collect();
                    s.tried += 1;
                    return self.look(i);
                }
                best
            };
        if std::env::var_os("SUI_DEBUG").is_some() { eprintln!("look {}: here {now:.1} home {home:.1} of {} -> {to:?}", m.name, s.got.len()); }
        m.scan = None;
        if let Some(p) = to {
            let (dx, dy) = (p.0 - m.at.0, p.1 - m.at.1);
            let d = dx.hypot(dy).max(0.01);
            m.at = p; m.look = (dx / d * 4.0, dy / d * 3.0); m.moved = Some(Instant::now());
            m.aim(e, 8.5);
            e.later(m.id, 900, T::Look);
        }
    }

    // Clock, sleep, timers
    fn sleep_timer(&mut self) {
        if let Some(i) = self.idle.take() { i.destroy(); }
        let ms = if self.e.locked { 10_000 } else { (self.e.st["config"]["sleep_after"].as_f64().unwrap_or(40.0) * 1000.0) as u32 };
        self.idle = self.notifier.as_ref().map(|n| n.get_idle_notification(ms, &self.seat, &self.e.g.qh, ()));
        // The old one would have said that somebody is back. The new one only knows about sleep that it announced itself.
        if self.e.asleep { self.wake(true); }
    }
    fn wake(&mut self, up: bool) {
        self.e.asleep = !up;
        // Nobody is there any more: a half-typed password does not stay.
        if !up && self.e.locked { self.close_all(); }
        for i in 0..self.mons.len() {
            let (m, e) = (&mut self.mons[i], &self.e);
            if !m.open { m.aim(e, if up { 16.0 } else { 9.0 }); }
            // The wind goes on for five minutes after the avatar fell asleep, for somebody who only watches.
            if up { m.still = false; e.cancel(m.id, T::Still); } else { e.later(m.id, std::env::var("SUI_BREEZE").ok().and_then(|v| v.parse().ok()).unwrap_or(300_000), T::Still); }
            if up { e.later(m.id, 1500, T::Blink); e.later(m.id, 700, T::Think); e.later(m.id, 3000, T::Watch); } else { for t in [T::Blink, T::Think, T::Watch] { e.cancel(m.id, t); } }
        }
    }
    /// The dot looks at the battery once a minute and when a charger comes or goes, and tells how full it is when it starts to run low.
    fn power(&mut self) {
        let (was, had) = (self.e.low(), self.e.drain());
        if !self.e.load.is_object() { return; }
        self.e.load["battery"] = json!(crate::daemon::battery());
        let now = self.e.low();
        if had != self.e.drain() { for i in 0..self.mons.len() { if self.mons[i].open && self.mons[i].mode == Mode::Fan { self.redo(i) } self.mons[i].dirty = true; } }
        if was == now { return; }
        for m in &mut self.mons {
            if now && !m.open { m.flash = format!("{}%", self.e.load["battery"]["level"]); self.e.later(m.id, 6000, T::Flash); }
            m.aim(&self.e, 14.0);
            m.dirty = true;
        }
    }
    fn minute(&mut self) {
        self.power();
        for i in 0..self.mons.len() {
            let (m, e) = (&mut self.mons[i], &self.e);
            if !m.open && !m.full && !e.asleep && !m.roll && (e.cat() || e.face() == "eyes") { m.look = (0.0, 3.0); e.later(m.id, 700, T::Look); }
            if m.open && matches!(m.mode, Mode::Fan | Mode::Cal) { m.area(e); }
            m.aim(e, 14.0);
            self.calm(i);
        }
    }
    fn fire(&mut self, id: u32, t: T) {
        let Some(i) = self.mon(id) else { return };
        let (m, e) = (&mut self.mons[i], &mut self.e);
        match t {
            T::Blink => { let r = e.rand(); e.later(id, 3200 + (r * 4200.0) as u64, T::Blink); self.blink(i) }
            T::Open => { m.s[B].t = 1.0; m.dirty = true; }
            T::Look => { m.look = (0.0, 0.0); if !m.over { m.wide = 0.0; } m.aim(e, 14.0); self.blink(i) }
            T::Think => self.think(i),
            T::Watch => { e.later(id, 3000, T::Watch); if e.low() { self.power(); } self.think(i) }
            T::Power => self.power(),
            T::Land => if m.roll { m.look_turn(true); m.aim(e, 18.0) },
            T::Unroll => { m.roll = false; m.look = (0.0, 0.0); m.aim(e, 24.0); e.later(id, 700, T::Think); self.blink(i); self.rest(i) }
            T::Sit => if !m.open && !m.peek && !m.roll && m.desk["empty"] == true { (m.perch, m.sit, m.scan) = (true, true, None); m.aim(e, 9.0); },
            T::Bye => if m.open && m.q.is_empty() { self.close(i) },
            T::Flash => if !(m.open && matches!(m.mode, Mode::Vol | Mode::Media | Mode::Unlock)) { m.flash.clear(); m.aim(e, 14.0) },
            // Not while somebody is reading it.
            T::Peek => if m.peek { if m.hover != Hover::None { e.later(id, 1500, T::Peek) } else { self.close(i) } },
            T::Lists => if m.open { self.lists(i) },
            T::Count => self.count(i),
            T::Meters => if m.open { e.load = crate::daemon::system(&mut e.cpu); e.later(id, 2000, T::Meters); if m.mode == Mode::Fan { self.redo(i) } },
            T::Again => m.dirty = true,
            T::Read => m.slide = true,
            T::Mull => if m.open && m.mull == 1 { e.later(id, 1300, T::Mull); m.muse(e); if m.look.0 > 0.0 { m.wag(e); } },
            T::Snore => m.snore(e),
            T::Shut => self.shut(),
            T::Free => self.release(),
            T::Still => m.still = true,
            T::Blow => self.blow(i),
            // The eye has to follow a list that turns, so it is not turned at the full speed of the keyboard.
            T::Repeat => if let Some(k) = self.keys.held { e.later(id, 1000 / self.keys.rate.0.clamp(1, if m.open && m.sub() { 11 } else { 1000 }) as u64, T::Repeat); self.key(k) },
            T::Save => { let _ = std::fs::create_dir_all(state_dir()); let _ = std::fs::write(state_dir().join("dot.json"), self.homes.to_string()); }
        }
    }
    /// Everything due now: timers first, then at most one picture per monitor.
    fn turn(&mut self) -> Option<Duration> {
        loop {
            let now = Instant::now();
            let due = { let mut t = self.e.timers.borrow_mut(); let i = t.iter().position(|x| x.0 <= now); i.map(|i| t.remove(i)) };
            let Some((_, m, t)) = due else { break };
            self.fire(m, t);
        }
        if self.e.icons.borrow_mut().finished() { for m in &mut self.mons { if m.open || m.peek || m.roll { m.dirty = true; } } }
        let mut rest = false;
        for m in &mut self.mons { if (m.dirty || m.slide) && !m.waiting { m.tick(&self.e); rest |= m.open && !m.waiting; } }
        // Pieces may have come to rest under a pointer that did not move.
        if rest && !self.mons.iter().any(|m| m.keyed) { self.hovered(); }
        self.e.timers.borrow().iter().map(|t| t.0).min().map(|t| t.saturating_duration_since(Instant::now()))
    }
    fn wallpaper(&mut self, i: usize) {
        let (m, e) = (&mut self.mons[i], &self.e);
        (m.blew, m.air) = (None, vec![]);
        let want = e.scene() || !e.st["config"]["wallpaper"].as_str().unwrap_or("").is_empty();
        m.wall = want.then(|| Surf::new(&e.g, Id(m.id, Part::Wall, e.serial()), &m.out, None, false));
    }
    /// The picture is cut to size by a helper, so the full-size original never enters our memory.
    fn draw_wallpaper(&mut self, i: usize) {
        let (m, e) = (&mut self.mons[i], &self.e);
        // The scale can arrive before the size does.
        let Some(w) = m.wall.as_mut().filter(|w| w.ready) else { return };
        if e.scene() {
            let (x, y) = (w.w as f64, w.h as f64);
            // They have to be there before the wallpaper is sent, and their size follows from its size.
            m.air = (0..crate::scene::bits(e.face())).filter_map(|n| { let ([_, _, a, b], _) = crate::scene::room(e.face(), n, (m.w, m.h), m.wind)?; Surf::part(&e.g, Id(m.id, Part::Air, e.serial()), w, a, b) }).collect();
            m.blew = None;
            Self::air(m, e);
            let Some(w) = m.wall.as_mut() else { return };
            w.paint(&e.g, m.scale, true, None, |cr| { crate::scene::draw(cr, e.face(), x, y); });
            return self.calm(i);
        }
        let src = e.st["config"]["wallpaper"].as_str().unwrap_or("").replacen('~', &std::env::var("HOME").unwrap_or_default(), if e.st["config"]["wallpaper"].as_str().is_some_and(|s| s.starts_with("~/")) { 1 } else { 0 });
        let size = format!("{}x{}", (w.w as f64 * m.scale).ceil(), (w.h as f64 * m.scale).ceil());
        let stamp = std::fs::metadata(&src).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        // Not the path itself: magick fills in a number for "%d" in a file name.
        let mut name = std::hash::DefaultHasher::new();
        std::hash::Hash::hash(&src, &mut name);
        let f = cache_dir().join(format!("wall-{size}-{stamp}-{:016x}.png", std::hash::Hasher::finish(&name)));
        if !f.exists() {
            let _ = std::fs::create_dir_all(cache_dir());
            let ok = std::process::Command::new("magick").args([&format!("{src}[0]"), "-auto-orient", "-resize", &format!("{size}^"), "-gravity", "center", "-extent", &size, "-depth", "8"]).arg(&f).status().is_ok_and(|s| s.success());
            if !ok { eprintln!("sui: cannot read the wallpaper {src}"); }
        }
        let img = std::fs::File::open(&f).ok().and_then(|mut f| cairo::ImageSurface::create_from_png(&mut f).ok());
        let k = m.scale;
        w.paint(&e.g, k, true, None, |cr| { if let Some(s) = &img { cr.scale(1.0 / k, 1.0 / k); if cr.set_source_surface(s, 0.0, 0.0).is_ok() { let _ = cr.paint(); } } });
    }

    fn message(&mut self, v: Value) {
        if v["event"] == "state" { if let Value::Object(s) = v["state"].clone() { let c = s.get("config").cloned(); self.e.st = s; if let Some(c) = c { self.changed("config", c); } self.e.vol = self.e.st["audio"]["level"].as_i64().unwrap_or(0); self.desktop(); self.first = true; if !self.e.asks().is_empty() { self.signs(); } if !self.e.st["unlock"].is_null() { self.unlock(); } self.lock_says(&Value::Null); } return; }
        if v["event"] == "change" { let k = v["key"].as_str().unwrap_or("").to_string(); return self.changed(&k, v["value"].clone()); }
        if v["event"] == "dot" {
            if self.e.locked || self.mons.is_empty() { return; }
            let open = self.mons.iter().any(|m| m.open);
            if v["do"] == "open" {
                let to = match v["what"].as_str().unwrap_or("") { "wifi" => ":wifi", "bluetooth" => ":bt", "messages" => ":bell", "media" => ":media", "calendar" => ":cal", "clipboard" => ":clips", _ => ":vol" };
                let i = self.mons.iter().position(|m| m.open).unwrap_or(self.focused());
                if self.mons[i].open && self.mons[i].mode == Mode::Unlock { return; }
                if !self.mons[i].open { self.open(i, Mode::Fan) }
                self.act(i, (to.into(), Value::Null), false);
                // The same key again closes it, instead of going back to the main fan.
                if self.mons[i].mode == Mode::Fan { self.close(i) }
                return;
            }
            if open || v["do"] == "close" { self.close_all() } else if v["do"] == "toggle" { let i = self.focused(); self.click(i) }
            return;
        }
        let id = v["id"].as_u64();
        if let Some(c) = self.e.chat.get().filter(|c| Some(c.0) == id) {
            let said = v["event"] == "said";
            return self.heard(c, match v["error"].as_str() { Some(e) => Err(e), None => Ok((if said { &v["text"] } else { &v["ok"] }).as_str().unwrap_or("")) }, !said);
        }
        if v["event"] == "said" { return; }
        if id.is_some() && id == self.e.vol_busy { self.e.vol_busy = None; if let Some((app, n)) = self.e.vol_next.take() { self.e.volume(&app, n) } return; }
        if let Some((_, mon)) = self.e.menu.filter(|m| Some(m.0) == id) {
            self.e.menu = None;
            let (Some(i), item) = (self.mon(mon), self.homes["tray"].clone()) else { return };
            if !self.mons[i].open { return; }
            let title = self.mons[i].prompt.clone();
            let l = v["ok"].as_array().into_iter().flatten().map(|x| (String::new(), format!("{}{}", if x["checked"] == true { "✓ " } else { "" }, x["label"].as_str().unwrap_or("")), ("tray.click".to_string(), json!({ "item": item, "id": x["id"] })))).collect();
            return self.show_list(i, &title, l);
        }
        if id.is_some() && id == self.e.copying { self.e.copying = None; if !self.mons.is_empty() { self.flash(if v["error"].is_null() { "Copied" } else { "Gone" }.into()) } return; }
        if let Some((_, what)) = self.e.asked.filter(|a| Some(a.0) == id) {
            self.e.asked = None;
            if matches!(what, Mode::Clip | Mode::Media) {
                let l = if v["ok"].is_null() { v["error"].clone() } else { v["ok"].clone() };
                if what == Mode::Clip { self.e.clips = l } else { (self.e.tunes, self.e.tuned) = (if l.is_array() { l } else { json!([]) }, Instant::now()) }
                for i in 0..self.mons.len() {
                    let m = &self.mons[i];
                    // Who types before the list is there gets it with the words already in the search.
                    if what == Mode::Clip && self.e.clips.as_array().is_some_and(|l| !l.is_empty()) && m.open && (m.mode == what || m.mode == Mode::List && m.list.is_empty()) { self.clips(i) }
                    else if m.open && m.mode == what { self.redo(i) }
                }
                return;
            }
            let (old, key) = if what == Mode::Net { (&mut self.e.nets, "name") } else { (&mut self.e.blues, "address") };
            // Signal strengths change all the time. Blades must not swap places under the pointer.
            let mut l = v["ok"].as_array().cloned().unwrap_or_default();
            l.sort_by_key(|n| old.as_array().and_then(|o| o.iter().position(|x| x[key] == n[key])).unwrap_or(usize::MAX));
            *old = Value::Array(l);
            for i in 0..self.mons.len() { if self.mons[i].open && self.mons[i].mode == what { self.redo(i) } }
            return;
        }
        if let Some((_, key)) = self.e.busy.take_if(|b| Some(b.0) == id) {
            let i = self.mons.iter().position(|m| m.open && matches!(m.mode, Mode::Net | Mode::Blue));
            if let Some(err) = v["error"].as_str() {
                let again = err.strip_prefix(crate::radio::PASSWORD).map(|r| format!("That password did not work{r}."));
                match (key.strip_prefix("w:"), again, i) { (Some(n), Some(t), Some(i)) if self.mons[i].mode == Mode::Net => { self.password(i, n, &t); return self.mons[i].nope() } _ => self.e.trouble = Some((key, err.into())) }
            }
            if let Some(i) = i { self.e.later(self.mons[i].id, 100, T::Lists); self.redo(i) }
            return;
        }
        // Say so when something the person asked for did not work.
        if let Some(err) = v["error"].as_str() {
            eprintln!("sui: {err}");
            if let Some(i) = self.mons.iter().position(|m| m.open) { self.uid += 1; let m = &mut self.mons[i]; if let Some(t) = m.talk.last_mut() { t.2 = format!("That did not work: {err}."); self.e.later(m.id, 5000, T::Bye); self.redo(i) } }
        }
    }
    fn hovered(&mut self) {
        let Some(Id(id, Part::Fan, _)) = self.ptr.on else { return };
        let Some(i) = self.mon(id) else { return };
        let (m, e) = (&mut self.mons[i], &self.e);
        let (x, y) = (self.ptr.x + m.org.0, self.ptr.y + m.org.1);
        let (h, _) = m.hit(x, y);
        if h == m.hover && !m.keyed { return; }
        m.keyed = false;
        let hand = !matches!(h, Hover::None | Hover::Piece(_, usize::MAX));
        if h != Hover::None && h != Hover::Dot { m.glance(x, y) } else { m.look = (0.0, 0.0) }
        m.hover = h;
        m.aim(e, 18.0);
        if let Some(s) = &self.shape { s.set_shape(self.ptr.serial, if hand { Cursor::Pointer } else { Cursor::Default }); }
    }
}

// ---- Wayland events ----

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Ui {
    fn event(s: &mut Self, r: &wl_registry::WlRegistry, ev: wl_registry::Event, _: &GlobalListContents, _: &Connection, qh: &QueueHandle<Self>) {
        match ev {
            wl_registry::Event::Global { name, interface, version } if interface == "wl_output" => s.plug(r, name, version, qh),
            wl_registry::Event::GlobalRemove { name } => if let Some(i) = s.mon(name) { let was = s.mons[i].open; s.mons.remove(i); s.e.timers.borrow_mut().retain(|t| t.1 != name); if was { s.close_all(); for m in &mut s.mons { m.catch = None; } } s.signs(); },
            _ => {}
        }
    }
}
impl Ui {
    fn plug(&mut self, r: &wl_registry::WlRegistry, name: u32, version: u32, qh: &QueueHandle<Self>) {
        let o = r.bind::<wl_output::WlOutput, _, _>(name, version.min(4), qh, name);
        self.xdg.get_xdg_output(&o, qh, name);
        self.mons.push(Mon::new(name, o));
    }
    /// A monitor is new, or changed its size or scale.
    fn place(&mut self, i: usize) {
        let (m, e) = (&mut self.mons[i], &self.e);
        if m.w < 100.0 || m.h < 100.0 || m.name.is_empty() { return; }
        let h = &self.homes[&m.name];
        if let (Some(x), Some(y)) = (h[0].as_f64(), h[1].as_f64()) { m.home = m.settle((x.clamp(0.0, 1.0), y.clamp(0.0, 1.0))); m.at = m.home; }
        let h = &self.homes[format!("{} wall", m.name)];
        m.seat = h[0].as_f64().zip(h[1].as_f64()).map(|(x, y)| (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)));
        (m.perch, m.sit) = (false, false);
        m.fan = None; m.catch = None; m.waiting = false; m.scan = None; m.open = false; m.peek = false; m.roll = false; m.pieces.clear(); m.desk = Value::Null;
        m.aim(e, 18.0);
        for s in &mut m.s { s.c = s.t; s.v = 0.0; }
        m.s[B].t = 1.0;
        m.dot = Some(Surf::new(&e.g, Id(m.id, Part::Dot, e.serial()), &m.out, Some((m.s[X].c.round() as i32 - BOX / 2, m.s[Y].c.round() as i32 - BOX / 2, BOX, BOX)), false));
        if !e.asleep { e.later(m.id, 2500, T::Blink); e.later(m.id, 1500, T::Think); e.later(m.id, 3000, T::Watch); }
        if self.first { self.desktop(); self.wallpaper(i); }
        if self.e.locked { self.cover(i); self.rest(i); }
    }
}
impl Dispatch<wl_output::WlOutput, u32> for Ui {
    fn event(s: &mut Self, _: &wl_output::WlOutput, ev: wl_output::Event, id: &u32, _: &Connection, _: &QueueHandle<Self>) {
        let Some(i) = s.mon(*id) else { return };
        match ev { wl_output::Event::Name { name } => s.mons[i].name = name, wl_output::Event::Done => if s.mons[i].dot.is_none() { s.place(i) }, _ => {} }
    }
}
impl Dispatch<xo::ZxdgOutputV1, u32> for Ui {
    fn event(s: &mut Self, _: &xo::ZxdgOutputV1, ev: xo::Event, id: &u32, _: &Connection, _: &QueueHandle<Self>) {
        let Some(i) = s.mon(*id) else { return };
        if let xo::Event::LogicalSize { width, height } = ev {
            let m = &mut s.mons[i];
            if (m.w, m.h) != (width as f64, height as f64) { (m.w, m.h) = (width as f64, height as f64); m.dot = None; }
        }
    }
}
impl Dispatch<ls::ZwlrLayerSurfaceV1, Id> for Ui {
    fn event(s: &mut Self, l: &ls::ZwlrLayerSurfaceV1, ev: ls::Event, id: &Id, _: &Connection, _: &QueueHandle<Self>) {
        let Some(i) = s.mon(id.0) else { return };
        let (m, e) = (&mut s.mons[i], &s.e);
        let slot = match id.1 { Part::Dot => &mut m.dot, Part::Fan => &mut m.fan, Part::Catch => &mut m.catch, _ => &mut m.wall };
        let Some(f) = slot.as_mut().filter(|f| f.id == *id) else { return };
        match ev {
            ls::Event::Configure { serial, width, height } => {
                l.ack_configure(serial);
                if width > 0 && height > 0 { (f.w, f.h) = (width as i32, height as i32); }
                let first = !std::mem::replace(&mut f.ready, true);
                match id.1 { Part::Catch => { f.paint(&e.g, 1.0, false, None, |_| {}); } Part::Wall => s.draw_wallpaper(i), _ => { m.dirty = true; if first && id.1 == Part::Fan { m.touch(e); } } }
            }
            // The compositor took it away, for example because the monitor is going.
            ls::Event::Closed => { *slot = None; m.waiting = false; }
            _ => {}
        }
    }
}
impl Dispatch<lock::ExtSessionLockV1, ()> for Ui {
    fn event(s: &mut Self, l: &lock::ExtSessionLockV1, ev: lock::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if s.held.as_ref() != Some(l) { return; }
        match ev {
            lock::Event::Locked => {
                s.shut = true;
                s.tell(json!({ "op": "locked" }));
                if s.e.st["lock"]["phase"] == "off" { s.free(); }
            }
            // Another program has locked the screen, or this lock is no longer wanted.
            lock::Event::Finished => { l.destroy(); s.held = None;
                // Hyprland never made surfaces for a lock that it refused, and closes the connection when they are destroyed.
                for m in &mut s.mons { if let Some(f) = m.lock.take() { std::mem::forget(f); } }
                s.tell(json!({ "op": "lock_over", "failed": true })); }
            _ => {}
        }
    }
}
impl Dispatch<sl::ExtSessionLockSurfaceV1, Id> for Ui {
    fn event(s: &mut Self, l: &sl::ExtSessionLockSurfaceV1, ev: sl::Event, id: &Id, _: &Connection, _: &QueueHandle<Self>) {
        let sl::Event::Configure { serial, width, height } = ev else { return };
        let Some(i) = s.mon(id.0) else { return };
        let Some(f) = s.mons[i].lock.as_mut().filter(|f| f.id == *id) else { return };
        l.ack_configure(serial);
        (f.w, f.h, f.ready) = (width as i32, height as i32, true);
        let c = s.e.theme.solid;
        f.paint(&s.e.g, 1.0, false, None, |cr| { cr.set_source_rgb(c.0, c.1, c.2); let _ = cr.paint(); });
    }
}
impl Dispatch<wl_callback::WlCallback, Id> for Ui {
    fn event(s: &mut Self, _: &wl_callback::WlCallback, _: wl_callback::Event, id: &Id, _: &Connection, _: &QueueHandle<Self>) {
        let Some(i) = s.mon(id.0) else { return };
        let m = &mut s.mons[i];
        if id.1 == Part::Wall { if let Some(w) = &mut m.wall { w.trim() } return; }
        if [&m.dot, &m.fan].iter().any(|f| f.as_ref().is_some_and(|f| f.id == *id)) { m.waiting = false; m.dirty = true; }
    }
}
impl Dispatch<frac::WpFractionalScaleV1, Id> for Ui {
    fn event(s: &mut Self, _: &frac::WpFractionalScaleV1, ev: frac::Event, id: &Id, _: &Connection, _: &QueueHandle<Self>) {
        let frac::Event::PreferredScale { scale } = ev else { return };
        let Some(i) = s.mon(id.0) else { return };
        let k = scale as f64 / 120.0;
        if k == s.mons[i].scale { return; }
        s.mons[i].scale = k;
        for p in &mut s.mons[i].pieces { p.sprite = None; }
        s.e.theme.age += 1;
        let top = s.mons.iter().fold(1.0f64, |a, m| a.max(m.scale));
        s.e.icons.borrow_mut().setup(s.e.st["config"]["icon_theme"].as_str().unwrap_or(""), top);
        s.mons[i].dirty = true;
        s.draw_wallpaper(i);
    }
}
impl Dispatch<wl_buffer::WlBuffer, Arc<AtomicBool>> for Ui {
    fn event(s: &mut Self, _: &wl_buffer::WlBuffer, _: wl_buffer::Event, f: &Arc<AtomicBool>, _: &Connection, _: &QueueHandle<Self>) {
        f.store(true, Ordering::Release);
        // The compositor has its own copy of the wallpaper now, and ours is 8 MB on a normal screen.
        for m in &mut s.mons { if let Some(w) = &mut m.wall { w.trim() } for (n, a) in m.air.iter_mut().enumerate() { if m.blew.is_none() || crate::scene::stiff(n) { a.trim() } } }
    }
}
impl Dispatch<cap::ZwlrScreencopyFrameV1, u32> for Ui {
    fn event(s: &mut Self, f: &cap::ZwlrScreencopyFrameV1, ev: cap::Event, id: &u32, _: &Connection, _: &QueueHandle<Self>) {
        let Some(i) = s.mon(*id) else { return f.destroy() };
        let (m, e) = (&mut s.mons[i], &s.e);
        // The search was given up in the meantime.
        let (at, side, k) = (m.at, m.tail(), m.scale);
        let Some(c) = &mut m.scan else { return f.destroy() };
        match ev {
            cap::Event::Buffer { format: WEnum::Value(px), width, height, stride } => {
                if !c.buf.as_ref().is_some_and(|b| (b.w, b.h, b.stride) == (width as i32, height as i32, stride as i32)) { c.buf = Buf::new(&e.g, width as i32, height as i32, stride as i32, px); }
                match &c.buf { Some(b) => f.copy(&b.b), None => { f.destroy(); m.scan = None; } }
            }
            cap::Event::Ready { .. } => {
                f.destroy();
                // Around the dot itself only the ring counts: the picture shows the dot, not what it covers.
                let (own, cat, on) = (c.now == at, crate::cat::Kind::of(e.face()), e.props());
                let skip = |x: f64, y: f64| own && (x.hypot(y) < 29.0 * k || cat.is_some_and(|c| crate::cat::covers(x / k, y / k, side, c, on)));
                if let Some(b) = &c.buf { if b.stride >= b.w * 4 { let n = busy(b.bytes(), b.w as usize, b.h as usize, b.stride as usize, skip); c.got.push((c.now, n)); } }
                s.look(i);
            }
            cap::Event::Failed => { f.destroy(); m.scan = None; }
            _ => {}
        }
    }
}
impl Dispatch<idle::ExtIdleNotificationV1, ()> for Ui { fn event(s: &mut Self, _: &idle::ExtIdleNotificationV1, ev: idle::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) { match ev { idle::Event::Idled => s.wake(false), idle::Event::Resumed => s.wake(true), _ => {} } } }

impl Dispatch<wl_seat::WlSeat, ()> for Ui {
    fn event(s: &mut Self, seat: &wl_seat::WlSeat, ev: wl_seat::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
        let wl_seat::Event::Capabilities { capabilities: WEnum::Value(c) } = ev else { return };
        if c.contains(wl_seat::Capability::Pointer) && s.shape.is_none() { let p = seat.get_pointer(qh, ()); s.shape = s.shapes.as_ref().map(|m| m.get_pointer(&p, qh, ())); if let Some(r) = &s.rels { r.get_relative_pointer(&p, qh, ()); } }
        if c.contains(wl_seat::Capability::Keyboard) && s.keys.rate.1 == 0 { s.keys.rate = (25, 400); seat.get_keyboard(qh, ()); }
    }
}
impl Dispatch<rel::ZwpRelativePointerV1, ()> for Ui {
    fn event(s: &mut Self, _: &rel::ZwpRelativePointerV1, ev: rel::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        // The dot moves under the pointer while it is dragged, so its own coordinates are no use. Relative motion is.
        let (rel::Event::RelativeMotion { dx, dy, .. }, Some(Id(id, Part::Dot, _)), Some(d)) = (ev, s.ptr.on, s.ptr.down) else { return };
        let Some(i) = s.mon(id) else { return };
        s.ptr.far = (s.ptr.far.0 + dx, s.ptr.far.1 + dy);
        let (m, e) = (&mut s.mons[i], &s.e);
        if e.locked { return; }
        if !m.drag && s.ptr.far.0.hypot(s.ptr.far.1) > 6.0 {
            m.drag = true; m.scan = None; m.roll = false;
            // While the workspace wheel is out it also draws the dot, and the dot itself would stay behind. Fold it at once.
            if m.fan.take().is_some() { m.waiting = false; m.fold(e); }
        }
        if m.drag { m.carry(e, d.0 + s.ptr.far.0, d.1 + s.ptr.far.1); }
    }
}
impl Dispatch<wl_pointer::WlPointer, ()> for Ui {
    fn event(s: &mut Self, _: &wl_pointer::WlPointer, ev: wl_pointer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use wl_pointer::Event::*;
        match ev {
            Enter { serial, surface, surface_x, surface_y } => {
                let id = surface.data::<Id>().copied();
                s.ptr = Pointer { on: id, x: surface_x, y: surface_y, serial, ..Default::default() };
                if let Some(d) = &s.shape { d.set_shape(serial, if id.is_some_and(|i| i.1 == Part::Dot) { Cursor::Pointer } else { Cursor::Default }); }
                if let Some(i) = id.filter(|i| i.1 == Part::Dot).and_then(|i| s.mon(i.0)) { let (m, e) = (&mut s.mons[i], &s.e); m.over = true; if !m.open && !m.roll { m.wide = 2.5; m.wag(e); m.aim(e, 24.0); } }
                s.hovered();
            }
            Leave { surface, .. } => {
                if let Some(i) = surface.data::<Id>().filter(|i| i.1 == Part::Dot).and_then(|i| s.mon(i.0)) { let (m, e) = (&mut s.mons[i], &s.e); m.over = false; if m.wide > 0.0 { m.wide = 0.0; m.aim(e, 24.0); } e.later(m.id, 900, T::Think);
                    if m.drag { s.drop_dot(i) } else { m.reach(e, false) } }
                else if let Some(i) = surface.data::<Id>().and_then(|i| s.mon(i.0)) { let (m, e) = (&mut s.mons[i], &s.e); if m.hover != Hover::None && !m.keyed { m.hover = Hover::None; m.look = (0.0, 0.0); m.aim(e, 18.0); } m.dial = false; }
                s.ptr = Pointer::default();
            }
            Motion { surface_x, surface_y, .. } => {
                // A surface that opened under a resting pointer also sends this. Only real motion takes over from the keyboard.
                if (s.ptr.x, s.ptr.y) == (surface_x, surface_y) { return; }
                (s.ptr.x, s.ptr.y) = (surface_x, surface_y);
                let i = s.ptr.on.and_then(|i| s.mon(i.0));
                if let Some(i) = i.filter(|i| s.mons[*i].dial) { s.turn_dial(i); } else { s.hovered(); }
            }
            Button { button, state, .. } => {
                let (Some(id), down) = (s.ptr.on, state == WEnum::Value(wl_pointer::ButtonState::Pressed)) else { return };
                let Some(i) = s.mon(id.0) else { return };
                                match id.1 {
                    Part::Catch => if down { s.leave() },
                    Part::Dot => if button == 0x110 {
                        if down { let (m, e) = (&mut s.mons[i], &s.e); m.reach(e, true); s.ptr.down = Some((s.mons[i].s[X].c, s.mons[i].s[Y].c)); s.ptr.far = (0.0, 0.0); }
                        else if s.ptr.down.take().is_some() {
                            if s.mons[i].drag { s.drop_dot(i) } else { let (m, e) = (&mut s.mons[i], &s.e); m.reach(e, false); s.click(i) }
                        }
                    },
                    Part::Fan => {
                        let m = &mut s.mons[i];
                        if !down { m.dial = false; if let Some(k) = m.seek.take() { s.seek(i, |_, len| k * len) } return; }
                        let (x, y) = (s.ptr.x + m.org.0, s.ptr.y + m.org.1);
                        match m.hit(x, y) {
                            (Hover::Dial, _) => { m.dial = true; s.turn_dial(i) }
                            // A right click on the bar mutes, like one on the circle.
                            (_, Some((a, _))) if a == ":bar" => if button == 0x111 { let id = m.who.clone(); s.hush(&id) } else { m.dial = true; s.turn_dial(i) },
                            (_, Some(a)) => s.act(i, a, button == 0x111),
                            _ => if m.open { s.leave() },
                        }
                    }
                    Part::Lock => if down && s.mons.iter().any(|m| m.open) { s.leave() },
                    Part::Wall | Part::Air => {}
                }
            }
            Axis { axis: WEnum::Value(wl_pointer::Axis::VerticalScroll), value, .. } => {
                let Some(Id(id, part, _)) = s.ptr.on else { return };
                let Some(i) = s.mon(id).filter(|_| matches!(part, Part::Dot | Part::Fan)) else { return };
                s.ptr.wheel += value;
                if s.mons[i].open && s.mons[i].sub() {
                    // The wheel turns the fan: one notch, one blade.
                    let n = (s.ptr.wheel / 15.0).trunc();
                    s.ptr.wheel -= n * 15.0;
                    if n != 0.0 { let m = &mut s.mons[i]; m.step_by = if m.upward() { -n } else { n } as i64; m.lit = true; s.redo(i); }
                    return;
                }
                if s.mons[i].open && s.mons[i].mode == Mode::Cal {
                    let n = (s.ptr.wheel / 15.0).trunc();
                    s.ptr.wheel -= n * 15.0;
                    if n != 0.0 { let m = &mut s.mons[i]; m.pick(m.day + n as i64); s.redo(i); }
                    return;
                }
                let n = (s.ptr.wheel / 7.5).trunc();
                if n == 0.0 { return; }
                s.ptr.wheel -= n * 7.5;
                let by = -n.clamp(-3.0, 3.0) as i64 * 2;
                let v = (s.e.vol + by).clamp(0, 100);
                if s.mons[i].open { match s.mons[i].mode { Mode::Fan => { s.mode(i, Mode::Vol); s.dial(i, v) } Mode::Vol => { let v = s.e.level(&s.mons[i].who) + by; s.dial(i, v) } Mode::Media => s.e.volume("", v), _ => {} } }
                else { s.e.volume("", v); let (m, e) = (&mut s.mons[i], &s.e); m.flash = format!("{v}%"); m.aim(e, 20.0); e.later(m.id, 1300, T::Flash); }
            }
            _ => {}
        }
    }
}
impl Dispatch<wl_keyboard::WlKeyboard, ()> for Ui {
    fn event(s: &mut Self, _: &wl_keyboard::WlKeyboard, ev: wl_keyboard::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use wl_keyboard::Event::*;
        match ev {
            Keymap { format: WEnum::Value(wl_keyboard::KeymapFormat::XkbV1), fd, size } => if let Ok(Some(k)) = unsafe { xkb::Keymap::new_from_fd(&s.keys.ctx, fd, size as usize, xkb::KEYMAP_FORMAT_TEXT_V1, xkb::KEYMAP_COMPILE_NO_FLAGS) } { s.keys.state = Some(xkb::State::new(&k)); },
            Enter { .. } => s.keys.focus = true,
            Leave { .. } => { s.keys.focus = false; s.keys.held = None; for m in &mut s.mons { if m.hint.take().is_some() { m.dirty = true; } } }
            Modifiers { mods_depressed, mods_latched, mods_locked, group, .. } => if let Some(k) = &mut s.keys.state { k.update_mask(mods_depressed, mods_latched, mods_locked, 0, 0, group);
                let has = |n: &str| k.mod_name_is_active(n, xkb::STATE_MODS_EFFECTIVE);
                let hint = (has(xkb::MOD_NAME_ALT) && !has(xkb::MOD_NAME_CTRL) && !has(xkb::MOD_NAME_LOGO)).then(|| has(xkb::MOD_NAME_SHIFT));
                for m in s.mons.iter_mut().filter(|m| m.open) { if m.hint != hint { m.hint = hint; m.dirty = true; } }
            },
            RepeatInfo { rate, delay } => s.keys.rate = (rate, delay.max(1)),
            Key { key, state, .. } => {
                if state == WEnum::Value(wl_keyboard::KeyState::Pressed) {
                    s.keys.held = None;
                    if let Some(m) = s.mons.iter().find(|m| m.open).filter(|_| s.keys.rate.0 > 0 && s.keys.state.as_ref().is_some_and(|k| k.get_keymap().key_repeats(xkb::Keycode::new(key + 8)))) { s.keys.held = Some(key); s.e.later(m.id, s.keys.rate.1 as u64, T::Repeat); }
                    s.key(key);
                } else if s.keys.held == Some(key) { s.keys.held = None; }
            }
            _ => {}
        }
    }
}
/// Input methods, for example fcitx for Chinese. Text arrives in pieces that take effect together.
impl Dispatch<ime::ZwpTextInputV3, ()> for Ui {
    fn event(s: &mut Self, t: &ime::ZwpTextInputV3, ev: ime::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match ev {
            ime::Event::Enter { .. } => { s.typing_by(s.mons.iter().find(|m| m.open).map_or(Mode::Fan, |m| m.mode)); if let Some(m) = s.mons.iter().find(|m| m.open) { t.set_cursor_rectangle((m.s[X].c - m.org.0) as i32 - 40, (m.s[Y].c - m.org.1) as i32 + 10, 2, 20); } t.commit(); }
            ime::Event::Leave { .. } => { t.disable(); t.commit(); if let Some(i) = s.mons.iter().position(|m| m.open) { s.mons[i].pre.clear(); } }
            ime::Event::PreeditString { text, .. } => s.ime_next.0 = text,
            ime::Event::CommitString { text } => s.ime_next.1 = text,
            ime::Event::DeleteSurroundingText { before_length, .. } => s.ime_next.2 = before_length,
            ime::Event::Done { .. } => {
                let (pre, add, del) = std::mem::take(&mut s.ime_next);
                let Some(i) = s.mons.iter().position(|m| m.open) else { return };
                let m = &mut s.mons[i];
                let from = m.cur.saturating_sub(del as usize);
                if del > 0 && m.q.is_char_boundary(from) { m.q.replace_range(from..m.cur, ""); m.cur = from; }
                let pre = pre.unwrap_or_default();
                let changed = pre != m.pre;
                m.pre = pre;
                if let Some(a) = add { s.insert(i, &a) } else if changed { s.typed(i) }
            }
            _ => {}
        }
    }
}
impl Dispatch<wl_surface::WlSurface, Id> for Ui { fn event(_: &mut Self, _: &wl_surface::WlSurface, _: wl_surface::Event, _: &Id, _: &Connection, _: &QueueHandle<Self>) {} }
delegate_noop!(Ui: ignore wl_shm::WlShm);
delegate_noop!(Ui: wl_compositor::WlCompositor);
delegate_noop!(Ui: wl_region::WlRegion);
delegate_noop!(Ui: wl_subcompositor::WlSubcompositor);
delegate_noop!(Ui: wl_subsurface::WlSubsurface);
delegate_noop!(Ui: wl_shm_pool::WlShmPool);
delegate_noop!(Ui: ZwlrLayerShellV1);
delegate_noop!(Ui: WpViewporter);
delegate_noop!(Ui: WpViewport);
delegate_noop!(Ui: WpFractionalScaleManagerV1);
delegate_noop!(Ui: ZxdgOutputManagerV1);
delegate_noop!(Ui: ZwlrScreencopyManagerV1);
delegate_noop!(Ui: WpCursorShapeManagerV1);
delegate_noop!(Ui: WpCursorShapeDeviceV1);
delegate_noop!(Ui: ZwpRelativePointerManagerV1);
delegate_noop!(Ui: ZwpTextInputManagerV3);
delegate_noop!(Ui: ExtIdleNotifierV1);
delegate_noop!(Ui: ExtSessionLockManagerV1);

/// Fires at each full minute, and also when the clock is changed or the computer wakes up.
fn minute_timer() -> Option<OwnedFd> { unsafe { let fd = libc::timerfd_create(libc::CLOCK_REALTIME, libc::TFD_NONBLOCK | libc::TFD_CLOEXEC); (fd >= 0).then(|| OwnedFd::from_raw_fd(fd)) } }
fn next_minute(fd: &OwnedFd) {
    unsafe {
        let mut b = [0u8; 8];
        libc::read(fd.as_raw_fd(), b.as_mut_ptr().cast(), 8);
        let t = libc::itimerspec { it_interval: std::mem::zeroed(), it_value: libc::timespec { tv_sec: libc::time(std::ptr::null_mut()) / 60 * 60 + 60, tv_nsec: 2_000_000 } };
        libc::timerfd_settime(fd.as_raw_fd(), libc::TFD_TIMER_ABSTIME | libc::TFD_TIMER_CANCEL_ON_SET, &t, std::ptr::null_mut());
    }
}

/// Has something to read when a charger or a battery changes. Without it, the next full minute still finds out.
fn power_events() -> Option<OwnedFd> {
    unsafe {
        // The kernel says nothing about a pretend battery. A test writes a file with this name instead.
        if let Some(d) = std::env::var_os("SUI_POWER") {
            let (fd, d) = (libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC), std::ffi::CString::new(std::os::unix::ffi::OsStrExt::as_bytes(&*d)).ok()?);
            return (libc::inotify_add_watch(fd, d.as_ptr(), libc::IN_CLOSE_WRITE) >= 0).then(|| OwnedFd::from_raw_fd(fd));
        }
        let fd = libc::socket(libc::AF_NETLINK, libc::SOCK_RAW | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC, libc::NETLINK_KOBJECT_UEVENT);
        if fd < 0 { return None; }
        let fd = OwnedFd::from_raw_fd(fd);
        let mut a: libc::sockaddr_nl = std::mem::zeroed();
        (a.nl_family, a.nl_groups) = (libc::AF_NETLINK as u16, 1);
        (libc::bind(fd.as_raw_fd(), (&raw const a).cast(), std::mem::size_of_val(&a) as u32) == 0).then_some(fd)
    }
}
/// Reads everything there, and tells whether any of it is about power.
fn about_power(fd: &OwnedFd) -> bool {
    let (mut b, mut hit) = ([0u8; 8192], false);
    loop {
        let n = unsafe { libc::read(fd.as_raw_fd(), b.as_mut_ptr().cast(), b.len()) };
        if n <= 0 { return hit; }
        hit |= b[..n as usize].windows(12).any(|w| w == b"power_supply");
    }
}

pub fn run() -> Res<()> {
    let mut sock = UnixStream::connect(socket_path()).map_err(|_| "sui is not running. Start it with: sui daemon")?;
    sock.write_all(b"{\"op\":\"subscribe\"}\n")?;
    let conn = Connection::connect_to_env()?;
    let (globals, mut queue) = registry_queue_init::<Ui>(&conn)?;
    let qh = queue.handle();
    macro_rules! bind { ($v:expr) => { globals.bind(&qh, 1..=$v, ()) } }
    let wake = Wake::new()?;
    let g = Tools { qh: qh.clone(), comp: globals.bind(&qh, 4..=6, ())?, shm: bind!(1)?, shell: bind!(4)?, view: bind!(1)?, sub: bind!(1).ok(), frac: bind!(1).ok() };
    let seat: wl_seat::WlSeat = globals.bind(&qh, 4..=7, ())?;
    let ime = bind!(1).ok().map(|m: ZwpTextInputManagerV3| m.get_text_input(&seat, &qh, ()));
    let config = crate::config::defaults();
    let old = Instant::now() - Duration::from_secs(1);
    let e = Env { g, theme: Theme::read(&config, 1), icons: RefCell::new(Icons::new(wake.clone())), labels: Default::default(), st: Map::from_iter(["asks", "tray", "audio", "media", "network", "bluetooth", "notifications", "theme", "desktop", "unlock", "lock", "microphone", "camera"].map(|k| (k.to_string(), Value::Null)).into_iter().chain([("config".to_string(), config)])),
        apps: vec![], apps_at: None, asleep: false, locked: false, vol: 0, load: Value::Null, cpu: (0, 0), unread: HashSet::new(), timers: RefCell::new(vec![]), n: Cell::new(0), sock: sock.try_clone()?, calls: Cell::new(0), chat: Cell::new(None), menu: None, nets: Value::Null, blues: Value::Null, clips: Value::Null, tunes: Value::Null, tuned: old, copying: None, asked: None, looks: 0, busy: None, trouble: None, vol_busy: None, vol_next: None, vol_app: (String::new(), 0), vol_mine: old };
    let homes = std::fs::read_to_string(state_dir().join("dot.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).filter(Value::is_object).unwrap_or(json!({}));
    let mut ui = Ui { e, mons: vec![], xdg: bind!(3)?, capture: bind!(3).ok(), ptr: Pointer::default(), keys: Keys { ctx: xkb::Context::new(xkb::CONTEXT_NO_FLAGS), state: None, rate: (0, 0), held: None, focus: false }, shape: None, shapes: bind!(1).ok(), rels: bind!(1).ok(),
        _ime: ime, ime_next: (None, None, 0), notifier: bind!(1).ok(), idle: None, seat, uid: 0, homes, first: false, locker: bind!(1).ok(), held: None, shut: false, conn: conn.clone() };
    ui.e.read_apps();
    ui.e.load = crate::daemon::system(&mut ui.e.cpu);
    for o in globals.contents().clone_list().into_iter().filter(|g| g.interface == "wl_output") { ui.plug(globals.registry(), o.name, o.version, &qh); }
    sock.set_nonblocking(true)?;
    let tick = minute_timer().ok_or("no timer")?;
    next_minute(&tick);
    let plug = power_events();
    let (mut buf, mut stats) = (Vec::new(), Instant::now());
    let debug = std::env::var_os("SUI_DEBUG").is_some();
    loop {
        queue.dispatch_pending(&mut ui)?;
        let wait = ui.turn();
        queue.flush()?;
        let Some(guard) = queue.prepare_read() else { continue };
        let r = poll(&[guard.connection_fd().as_raw_fd(), sock.as_raw_fd(), wake.fd(), tick.as_raw_fd(), plug.as_ref().map_or(-1, |p| p.as_raw_fd())], wait);
        if r[0] { if let Err(wayland_client::backend::WaylandError::Io(e)) = guard.read() { if e.kind() != std::io::ErrorKind::WouldBlock { return Err(e.into()); } } } else { drop(guard); }
        if r[1] {
            let mut b = [0u8; 8192];
            // The daemon starts a fresh one of us, so stopping is the right answer when it goes away.
            loop { match sock.read(&mut b) { Ok(0) => return Ok(()), Ok(n) => buf.extend_from_slice(&b[..n]), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break, Err(e) => return Err(e.into()) } }
            while let Some(i) = buf.iter().position(|c| *c == b'\n') { let l: Vec<u8> = buf.drain(..=i).collect(); if let Ok(v) = serde_json::from_slice(&l) { ui.message(v); } }
        }
        if r[2] { wake.drain(); }
        if r[3] { next_minute(&tick); ui.minute(); }
        // The battery notices a moment after the charger does, so it is read twice.
        if r[4] && plug.as_ref().is_some_and(about_power) { ui.power(); if let Some(m) = ui.mons.first() { ui.e.later(m.id, 2000, T::Power); } }
        if debug && stats.elapsed() > Duration::from_secs(1) { stats = Instant::now(); for m in &mut ui.mons { if m.frames > 0 { eprintln!("draw {}: {} frames, {:.2} ms each", m.name, m.frames, m.cost / m.frames as f64); } (m.frames, m.cost) = (0, 0.0); } }
    }
}
