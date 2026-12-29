//! Everything that comes over D-Bus: messages, media, tray, network and Bluetooth. One thread, woken by signals.
use crate::{daemon::{Link, Msg}, polkit, radio, util::{poll, runtime_dir, Wake}};
use dbus::{arg::{prop_cast, PropMap, RefArg, Variant}, blocking::{stdintf::org_freedesktop_dbus::{ObjectManager, Properties, RequestNameReply}, Connection},
    channel::{BusType, Channel, MatchingReceiver}, message::{MatchRule, MessageType}, Message};
use dbus_crossroads::{Context, Crossroads};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::{mpsc::Receiver, Arc, Mutex}, time::{Duration, Instant}};

pub enum Cmd { Media(&'static str, Option<String>), Players, Seek(f64, Option<String>), Gate(String, bool), Key(String, String, Option<bool>), Wifi(bool), Bluetooth(bool), Close(u32), Clear, Act(u32, String), Tray(String), Menu(String), Click(String, i32),
    Networks(bool), Join(String, Option<String>), Leave, Devices(bool), Pair(String, bool) }

const NOTES: &str = "org.freedesktop.Notifications";
const WATCHER: &str = "org.kde.StatusNotifierWatcher";
const ITEM: &str = "org.kde.StatusNotifierItem";
const MENU: &str = "com.canonical.dbusmenu";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
pub const NM: &str = "org.freedesktop.NetworkManager";
pub const WAIT: Duration = Duration::from_millis(900);

/// `far` marks a message that belongs to another program's list. We only heard it being sent.
struct Note { id: u32, app: String, icon: String, title: String, body: String, actions: Vec<(String, String)>, urgency: u8, expires: Option<Instant>, picture: bool, far: bool }
#[derive(Default)]
struct Shared { notes: Vec<Note>, last: u32, mine: bool, items: Vec<String>, watching: bool, dirty: Vec<(&'static str, Instant)>, out: Vec<Message>, search: Option<Instant>, calls: Vec<Message>, keys: Vec<Message>, left: Vec<String>, alone: bool }
type State = Arc<Mutex<Shared>>;

impl Shared {
    /// Remembers that something needs reading again. Many signals in a row lead to one read.
    fn mark(&mut self, what: &'static str, ms: u64) { if !self.dirty.iter().any(|d| d.0 == what) { self.dirty.push((what, Instant::now() + Duration::from_millis(ms))) } }
    fn close(&mut self, id: u32, reason: u32) -> bool {
        let n = self.notes.len();
        let far = self.notes.iter().any(|x| x.id == id && x.far);
        self.notes.retain(|x| x.id != id);
        if n == self.notes.len() { return false; }
        self.out.push(if far { Message::call_with_args(NOTES, "/org/freedesktop/Notifications", NOTES, "CloseNotification", (id,)) } else { signal("/org/freedesktop/Notifications", NOTES, "NotificationClosed").append2(id, reason) });
        self.mark("notes", 0);
        true
    }
    fn add(&mut self, n: Note) {
        match self.notes.iter_mut().find(|x| x.id == n.id) { Some(x) => *x = n, None => self.notes.push(n) }
        if self.notes.len() > 50 { if self.notes[0].far { self.notes.remove(0); } else { let first = self.notes[0].id; self.close(first, 4); } }
        self.mark("notes", 0);
    }
}
type Sent = (String, u32, String, String, String, Vec<String>, PropMap, i32);
fn note(id: u32, (app, _, icon, title, body, actions, hints, ms): Sent) -> Note {
    let n = |k: &str| hints.get(k).and_then(|v| v.0.as_i64());
    let s = |k: &str| prop_cast::<String>(&hints, k).cloned().unwrap_or_default();
    let ms = if ms > 0 { Some(ms as u64) } else if n("transient").unwrap_or(0) != 0 { Some(8000) } else { None };
    let picture = icon.is_empty() && s("desktop-entry").is_empty() && s("image-path").trim_start_matches("file://").starts_with('/');
    let icon = [icon, s("desktop-entry"), s("image-path")].into_iter().find(|i| !i.is_empty()).unwrap_or_default();
    Note { id, app: app.chars().take(60).collect(), icon: icon.trim_start_matches("file://").chars().take(400).collect(), title: plain(&title), body: plain(&body), urgency: n("urgency").unwrap_or(1).clamp(0, 2) as u8,
        expires: ms.map(|m| Instant::now() + Duration::from_millis(m)), actions: actions.chunks_exact(2).take(6).map(|c| (c[0].clone(), c[1].clone())).collect(), picture, far: false }
}

/// While another program shows the messages, this hears them being sent, so the dot can show them as well.
struct Ear { c: Channel, owner: String, sent: Vec<(u32, String, Note)> }
impl Ear {
    fn new(owner: String) -> Option<Self> {
        let mut c = Channel::get_private(BusType::Session).ok()?;
        c.set_watch_enabled(true);
        let l = vec![format!("type='method_call',interface='{NOTES}',member='Notify'"), format!("type='signal',interface='{NOTES}',member='NotificationClosed'"), format!("type='method_return',sender='{owner}'")];
        c.send_with_reply_and_block(Message::call_with_args("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus.Monitoring", "BecomeMonitor", (l, 0u32)), WAIT).ok()?;
        Some(Ear { c, owner, sent: vec![] })
    }
    /// The number of a message is only known from the answer to it.
    fn hear(&mut self, st: &State) {
        while let Ok(Some(m)) = self.c.blocking_pop_message(Duration::ZERO) {
            let mut s = st.lock().unwrap();
            match m.msg_type() {
                MessageType::MethodCall => if let (Some(id), Some(from), Ok(v)) = (m.get_serial(), m.sender(), m.read_all::<Sent>()) {
                    if self.sent.len() > 20 { self.sent.remove(0); }
                    let short = v.6.get("transient").and_then(|v| v.0.as_i64()).unwrap_or(0) != 0;
                    let mut n = note(0, v);
                    // The other program decides when it is over, and its buttons only work there.
                    (n.far, n.actions) = (true, vec![]);
                    if !short { n.expires = None; }
                    self.sent.push((id, from.to_string(), n));
                },
                MessageType::MethodReturn => if let Some(i) = self.sent.iter().position(|x| Some(x.0) == m.get_reply_serial() && m.destination().is_some_and(|d| *d == *x.1)) {
                    let mut n = self.sent.remove(i).2;
                    if let (Ok(id), false) = (m.read1::<u32>(), s.mine) { n.id = id; s.add(n); }
                },
                // Reason 1 is only its popup running out of time.
                MessageType::Signal => if let Ok((id, why)) = m.read2::<u32, u32>() { if why != 1 && !s.mine { let n = s.notes.len(); s.notes.retain(|x| x.id != id); if n != s.notes.len() { s.mark("notes", 0); } } },
                _ => {}
            }
        }
    }
}
/// Starts or stops listening when the messages change hands.
fn follow(c: &Connection, st: &State, ear: &mut Option<Ear>) {
    let owner = if st.lock().unwrap().mine { String::new() } else { c.with_proxy("org.freedesktop.DBus", "/", WAIT).method_call("org.freedesktop.DBus", "GetNameOwner", (NOTES,)).map(|r: (String,)| r.0).unwrap_or_default() };
    if ear.as_ref().map_or("", |e| &e.owner) == owner { return; }
    st.lock().unwrap().notes.retain(|n| !n.far);
    *ear = if owner.is_empty() { None } else { Ear::new(owner) };
    st.lock().unwrap().mark("notes", 0);
}
fn signal(p: &str, i: &str, n: &str) -> Message { Message::signal(&p.into(), &i.into(), &n.into()) }
/// We do not claim to support markup, but many programs send simple tags anyway.
fn plain(s: &str) -> String {
    let (mut out, mut rest) = (String::new(), s);
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        let t = rest[i + 1..].trim_start_matches('/');
        let tag = ["b>", "i>", "u>", "a ", "a>", "img ", "br"].iter().any(|k| t.starts_with(k));
        match rest[i..].find('>') { Some(j) if tag => rest = &rest[i + j + 1..], _ => { out.push('<'); rest = &rest[i + 1..] } }
    }
    out.push_str(rest);
    for (a, b) in [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#39;", "'"), ("&amp;", "&")] { out = out.replace(a, b); }
    out.trim().chars().take(600).collect()
}

fn serve(c: &Connection, st: &State) {
    let mut cr = Crossroads::new();
    let notes = cr.register(NOTES, |b| {
        b.signal::<(u32, u32), _>("NotificationClosed", ("id", "reason"));
        b.signal::<(u32, String), _>("ActionInvoked", ("id", "action_key"));
        b.method("GetCapabilities", (), ("capabilities",), |_, _: &mut State, ()| Ok((vec!["body", "actions", "persistence"].into_iter().map(String::from).collect::<Vec<_>>(),)));
        b.method("GetServerInformation", (), ("name", "vendor", "version", "spec_version"), |_, _: &mut State, ()| Ok(("sui".to_string(), "sui".to_string(), env!("CARGO_PKG_VERSION").to_string(), "1.2".to_string())));
        b.method("CloseNotification", ("id",), (), |_, s: &mut State, (id,): (u32,)| { s.lock().unwrap().close(id, 3); Ok(()) });
        b.method("Notify", ("app_name", "replaces_id", "app_icon", "summary", "body", "actions", "hints", "expire_timeout"), ("id",),
            |_, s: &mut State, v: Sent| {
                let mut s = s.lock().unwrap();
                let id = if v.1 != 0 && s.notes.iter().any(|n| n.id == v.1) { v.1 } else { s.last = s.last.wrapping_add(1).max(1); s.last };
                s.add(note(id, v));
                Ok((id,))
            });
    });
    let watch = cr.register(WATCHER, |b| {
        b.signal::<(String,), _>("StatusNotifierItemRegistered", ("service",));
        b.signal::<(String,), _>("StatusNotifierItemUnregistered", ("service",));
        b.signal::<(), _>("StatusNotifierHostRegistered", ());
        b.property("RegisteredStatusNotifierItems").get(|_, s: &mut State| Ok(s.lock().unwrap().items.clone()));
        b.property("IsStatusNotifierHostRegistered").get(|_, _| Ok(true));
        b.property("ProtocolVersion").get(|_, _| Ok(0i32));
        b.method("RegisterStatusNotifierHost", ("service",), (), |_, _, (_,): (String,)| Ok(()));
        b.method("RegisterStatusNotifierItem", ("service",), (), |ctx: &mut Context, s: &mut State, (name,): (String,)| {
            let from = ctx.message().sender().map(|s| s.to_string()).unwrap_or_default();
            // Some programs send their object path, others their bus name.
            let item = if name.starts_with('/') { format!("{from}{name}") } else { format!("{}/StatusNotifierItem", if name.is_empty() { &from } else { &name }) };
            let mut s = s.lock().unwrap();
            if !s.items.contains(&item) { s.items.push(item.clone()); s.out.push(signal("/StatusNotifierWatcher", WATCHER, "StatusNotifierItemRegistered").append1(item)); }
            s.mark("tray", 100);
            Ok(())
        });
    });
    cr.insert("/org/freedesktop/Notifications", &[notes], st.clone());
    cr.insert("/StatusNotifierWatcher", &[watch], st.clone());
    c.start_receive(MatchRule::new_method_call(), Box::new(move |m, c| { let _ = cr.handle_message(m, c); true }));
    // Wait in line for both names. Whoever holds them now keeps them until it quits.
    if let Ok(RequestNameReply::PrimaryOwner) = c.request_name(NOTES, false, false, false) { st.lock().unwrap().mine = true; }
    if let Ok(RequestNameReply::PrimaryOwner) = c.request_name(WATCHER, false, false, false) { st.lock().unwrap().watching = true; }
}

fn listen(c: &Connection, st: &State) {
    let on = |rule: MatchRule<'static>, what: &'static str, ms: u64| { let s = st.clone(); let _ = c.add_match(rule, move |_: (), _, _| { s.lock().unwrap().mark(what, ms); true }); };
    let props = |path: &str| { let mut r = MatchRule::new_signal("org.freedesktop.DBus.Properties", "PropertiesChanged"); r.path = Some(path.to_string().into()); r };
    on(props("/org/mpris/MediaPlayer2"), "media", 120);
    for n in ["StatusNotifierItemRegistered", "StatusNotifierItemUnregistered"] { on(MatchRule::new_signal(WATCHER, n), "tray", 150); }
    for n in ["NewIcon", "NewTitle", "NewStatus"] { on(MatchRule::new_signal(ITEM, n), "tray", 500); }
    let (s, me) = (st.clone(), c.unique_name().to_string());
    let _ = c.add_match(MatchRule::new_signal("org.freedesktop.DBus", "NameOwnerChanged"), move |(name, _old, new): (String, String, String), _, _| {
        let mut s = s.lock().unwrap();
        if name.starts_with("org.mpris.MediaPlayer2.") { s.mark("media", 120); }
        if name == NOTES { s.mine = new == me; s.mark("owner", 0); }
        if new.is_empty() && name.starts_with(':') { s.left.push(name.clone()); }
        if name == crate::keyring::NAME && new.is_empty() { s.mark("keys", 0); }
        if name == WATCHER { s.watching = new == me; s.mark("tray", 300); }
        if new.is_empty() && s.items.iter().any(|i| i.split('/').next() == Some(&name)) {
            let gone: Vec<String> = s.items.iter().filter(|i| i.split('/').next() == Some(&name)).cloned().collect();
            s.items.retain(|i| !gone.contains(i));
            for g in gone { s.out.push(signal("/StatusNotifierWatcher", WATCHER, "StatusNotifierItemUnregistered").append1(g)); }
            s.mark("tray", 100);
        }
        true
    });
}
fn listen_system(c: &Connection, st: &State) {
    let on = |sender: &str, path: Option<&str>, iface: &str, name: &str, what: &'static str, ms: u64| {
        let mut r = MatchRule::new();
        r.msg_type = Some(MessageType::Signal);
        r.sender = Some(sender.to_string().into());
        r.path = path.map(|p| p.to_string().into());
        r.interface = Some(iface.to_string().into());
        r.member = Some(name.to_string().into());
        let s = st.clone();
        let _ = c.add_match(r, move |_: (), _, _| { s.lock().unwrap().mark(what, ms); true });
    };
    on(NM, Some("/org/freedesktop/NetworkManager"), "org.freedesktop.DBus.Properties", "PropertiesChanged", "net", 200);
    on(NM, None, "org.freedesktop.NetworkManager.Device", "StateChanged", "net", 200);
    on("org.bluez", None, "org.freedesktop.DBus.Properties", "PropertiesChanged", "bt", 300);
    // Password prompts belong to one program at a time. When any program leaves the bus, it may have been that one.
    let s = st.clone();
    let _ = c.add_match(MatchRule::new_signal("org.freedesktop.DBus", "NameOwnerChanged"), move |(name, _old, new): (String, String, String), _, _| {
        let mut s = s.lock().unwrap();
        if name == polkit::NAME { s.mark("polkit", 0); } else if s.alone && new.is_empty() && name.starts_with(':') { s.mark("agent", 300); }
        true
    });
    let s = st.clone();
    c.start_receive(MatchRule::new_method_call(), Box::new(move |m, _| { s.lock().unwrap().calls.push(m); true }));
    for n in ["InterfacesAdded", "InterfacesRemoved"] { on("org.bluez", None, "org.freedesktop.DBus.ObjectManager", n, "bt", 300); }
}

fn player(c: &Connection, which: Option<String>) -> Option<(String, bool)> {
    if let Some(w) = which { return Some((format!("org.mpris.MediaPlayer2.{w}"), true)); }
    let (names,): (Vec<String>,) = c.with_proxy("org.freedesktop.DBus", "/", WAIT).method_call("org.freedesktop.DBus", "ListNames", ()).ok()?;
    let mut best: Option<(String, bool)> = None;
    for n in names.into_iter().filter(|n| n.starts_with("org.mpris.MediaPlayer2.") && !n.ends_with(".playerctld")) {
        let s: String = c.with_proxy(&n[..], "/org/mpris/MediaPlayer2", WAIT).get(PLAYER, "PlaybackStatus").unwrap_or_default();
        if s == "Playing" { return Some((n, true)); }
        if s == "Paused" && best.is_none() { best = Some((n, false)); }
    }
    best
}
/// Everything about every player, read only when somebody asks. The one that plays comes first.
fn players(c: &Connection) -> Value {
    let (names,): (Vec<String>,) = c.with_proxy("org.freedesktop.DBus", "/", WAIT).method_call("org.freedesktop.DBus", "ListNames", ()).unwrap_or_default();
    let mut l: Vec<Value> = names.iter().filter(|n| n.starts_with("org.mpris.MediaPlayer2.") && !n.ends_with(".playerctld")).filter_map(|n| {
        let p = c.with_proxy(&n[..], "/org/mpris/MediaPlayer2", WAIT);
        let state: String = p.get(PLAYER, "PlaybackStatus").ok()?;
        if state == "Stopped" { return None; }
        let m: PropMap = p.get(PLAYER, "Metadata").unwrap_or_default();
        let s = |k: &str| prop_cast::<String>(&m, k).cloned().unwrap_or_default();
        let root = |k: &str| p.get::<String>("org.mpris.MediaPlayer2", k).unwrap_or_default();
        let length = m.get("mpris:length").and_then(|v| v.0.as_i64().or(v.0.as_u64().map(|u| u as i64))).unwrap_or(0).max(0) as f64 / 1e6;
        Some(json!({ "player": &n[23..], "name": root("Identity"), "icon": root("DesktopEntry"), "title": s("xesam:title"), "artist": prop_cast::<Vec<String>>(&m, "xesam:artist").map(|v| v.join(", ")).unwrap_or_default(),
            "art": s("mpris:artUrl").strip_prefix("file://").map(unquote), "playing": state == "Playing", "position": p.get::<i64>(PLAYER, "Position").unwrap_or(0).max(0) as f64 / 1e6, "length": length, "can_seek": p.get::<bool>(PLAYER, "CanSeek").unwrap_or(false) }))
    }).collect();
    l.sort_by_key(|p| p["playing"] != true);
    json!(l)
}
fn unquote(s: &str) -> String {
    let (b, mut o, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() { match b.get(i + 1..i + 3).filter(|_| b[i] == b'%').and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()) { Some(c) => { o.push(c); i += 3 } None => { o.push(b[i]); i += 1 } } }
    String::from_utf8_lossy(&o).into_owned()
}
fn media(c: &Connection) -> Value {
    let Some((n, playing)) = player(c, None) else { return Value::Null };
    let m: PropMap = c.with_proxy(&n[..], "/org/mpris/MediaPlayer2", WAIT).get(PLAYER, "Metadata").unwrap_or_default();
    let title = prop_cast::<String>(&m, "xesam:title").cloned().unwrap_or_default();
    let artist = prop_cast::<Vec<String>>(&m, "xesam:artist").map(|v| v.join(", ")).unwrap_or_default();
    json!({ "title": title, "artist": artist, "playing": playing, "player": n.trim_start_matches("org.mpris.MediaPlayer2.") })
}
fn network(c: &Connection) -> Value {
    let p = c.with_proxy(NM, "/org/freedesktop/NetworkManager", WAIT);
    let Ok(wifi) = p.get::<bool>(NM, "WirelessEnabled") else { return Value::Null };
    let kind: String = p.get(NM, "PrimaryConnectionType").unwrap_or_default();
    let name: String = p.get::<dbus::Path>(NM, "PrimaryConnection").ok().filter(|p| p.len() > 1)
        .and_then(|a| c.with_proxy(NM, a, WAIT).get("org.freedesktop.NetworkManager.Connection.Active", "Id").ok()).unwrap_or_default();
    // The name of the Wi-Fi network, which may not be the main connection when a cable is plugged in too.
    let ssid = p.get::<Vec<dbus::Path>>(NM, "ActiveConnections").unwrap_or_default().into_iter().find_map(|a| {
        let m: PropMap = c.with_proxy(NM, a, WAIT).get_all("org.freedesktop.NetworkManager.Connection.Active").ok()?;
        (prop_cast::<String>(&m, "Type")? == "802-11-wireless" && prop_cast::<u32>(&m, "State") == Some(&2)).then(|| prop_cast::<String>(&m, "Id").cloned())?
    });
    json!({ "wifi": wifi, "wired": kind.contains("ethernet"), "connected": !name.is_empty(), "name": name, "wifi_name": ssid })
}
pub type Objects = HashMap<dbus::Path<'static>, HashMap<String, PropMap>>;
fn bluetooth(c: &Connection) -> (Value, Vec<String>) {
    let Ok(o): Result<Objects, _> = c.with_proxy("org.bluez", "/", WAIT).get_managed_objects() else { return (Value::Null, vec![]) };
    let radios: Vec<(String, bool)> = o.iter().filter_map(|(p, i)| Some((p.to_string(), *prop_cast::<bool>(i.get("org.bluez.Adapter1")?, "Powered")?))).collect();
    if radios.is_empty() { return (Value::Null, vec![]); }
    let devices: Vec<String> = o.values().filter_map(|i| i.get("org.bluez.Device1")).filter(|d| prop_cast::<bool>(d, "Connected") == Some(&true)).filter_map(|d| prop_cast::<String>(d, "Alias").cloned()).collect();
    (json!({ "on": radios.iter().any(|r| r.1), "devices": devices }), radios.into_iter().map(|r| r.0).collect())
}

fn split(item: &str) -> (String, String) { match item.find('/') { Some(i) => (item[..i].into(), item[i..].into()), None => (item.into(), "/StatusNotifierItem".into()) } }
/// A picture sent over the bus goes to a file, so the drawing side can treat it like any other icon.
fn save_picture(mut l: Vec<(i32, i32, Vec<u8>)>) -> Option<String> {
    l.retain(|(w, h, d)| *w > 0 && *h > 0 && *w <= 256 && *h <= 256 && d.len() == (*w * *h * 4) as usize);
    l.sort_by_key(|(w, ..)| (*w < 32, (*w - 32).abs()));
    let (w, h, d) = l.into_iter().next()?;
    let hash = d.iter().fold(0xcbf29ce484222325u64, |a, b| (a ^ *b as u64).wrapping_mul(0x100000001b3));
    let dir = runtime_dir().join("sui-tray");
    let f = dir.join(format!("{hash:016x}.argb"));
    if !f.exists() {
        let mut o = Vec::with_capacity(8 + d.len());
        o.extend((w as u32).to_le_bytes());
        o.extend((h as u32).to_le_bytes());
        o.extend(d);
        std::fs::create_dir_all(&dir).ok()?;
        std::fs::write(&f, o).ok()?;
    }
    Some(f.to_string_lossy().into_owned())
}
fn tray(c: &Connection, st: &State) -> Value {
    let (mine, own) = { let s = st.lock().unwrap(); (s.watching, s.items.clone()) };
    let items = if mine { own } else {
        let p = c.with_proxy(WATCHER, "/StatusNotifierWatcher", WAIT);
        let _: Result<(), _> = p.method_call(WATCHER, "RegisterStatusNotifierHost", (c.unique_name().to_string(),));
        p.get(WATCHER, "RegisteredStatusNotifierItems").unwrap_or_default()
    };
    json!(items.iter().filter_map(|i| {
        let (n, path) = split(i);
        let p = c.with_proxy(n, path, WAIT);
        let m: PropMap = p.get_all(ITEM).ok()?;
        let s = |k: &str| prop_cast::<String>(&m, k).cloned().unwrap_or_default();
        if s("Status") == "Passive" { return None; }
        let (mut icon, dir) = (s("IconName"), s("IconThemePath"));
        if icon.is_empty() { icon = p.get(ITEM, "IconPixmap").ok().and_then(save_picture).unwrap_or_default(); }
        else if !dir.is_empty() { for e in ["png", "svg"] { let f = format!("{dir}/{icon}.{e}"); if std::path::Path::new(&f).exists() { icon = f; break } } }
        let title = [s("Title"), s("Id")].into_iter().find(|t| !t.is_empty()).unwrap_or_default();
        Some(json!({ "item": i, "title": title, "icon": icon, "has_menu": m.contains_key("Menu"), "menu_only": prop_cast::<bool>(&m, "ItemIsMenu") == Some(&true) }))
    }).collect::<Vec<_>>())
}
type Node = (i32, PropMap, Vec<Variant<Box<dyn RefArg>>>);
type Tree = (i32, PropMap, Vec<Variant<Node>>);
fn menu(c: &Connection, item: &str) -> Result<Value, String> {
    let (n, path) = split(item);
    let m: dbus::Path = c.with_proxy(&n[..], path, WAIT).get(ITEM, "Menu").map_err(|_| "this program has no menu")?;
    let p = c.with_proxy(&n[..], m, WAIT);
    let _: Result<(bool,), _> = p.method_call(MENU, "AboutToShow", (0i32,));
    let level = |id: i32| -> Result<Vec<Variant<Node>>, String> { let (_, t): (u32, Tree) = p.method_call(MENU, "GetLayout", (id, 1i32, Vec::<String>::new())).map_err(|e| e.to_string())?; Ok(t.2) };
    let mut out = vec![];
    let mut add = |v: Vec<Variant<Node>>, before: &str| -> Vec<(i32, String)> {
        let mut deeper = vec![];
        for Variant((id, p, _)) in v {
            let label = format!("{before}{}", prop_cast::<String>(&p, "label").cloned().unwrap_or_default().replace('_', ""));
            let off = prop_cast::<bool>(&p, "visible") == Some(&false) || prop_cast::<bool>(&p, "enabled") == Some(&false) || prop_cast::<String>(&p, "type").is_some_and(|t| t == "separator");
            if off || label == before { continue }
            if prop_cast::<String>(&p, "children-display").is_some_and(|t| t == "submenu") { deeper.push((id, format!("{label}: "))); continue }
            out.push(json!({ "id": id, "label": label, "checked": prop_cast::<i32>(&p, "toggle-state") == Some(&1) }));
        }
        deeper
    };
    for (id, name) in add(level(0)?, "") { add(level(id)?, &name); }
    Ok(json!(out))
}

/// Work that may take long answers later, from a thread of its own.
pub fn slow(link: &Link, t: u64, f: impl FnOnce() -> Result<Value, String> + Send + 'static) { apart(link, move || Msg::Done(t, f()), Msg::Done(t, Err("too busy".into()))) }
pub fn apart(link: &Link, f: impl FnOnce() -> Msg + Send + 'static, busy: Msg) {
    let l = link.clone();
    if std::thread::Builder::new().stack_size(256 * 1024).spawn(move || l.send(f())).is_err() { link.send(busy); }
}
fn label(c: &Connection, item: &str, id: i32) -> Result<String, String> { menu(c, item)?.as_array().and_then(|l| l.iter().find(|x| x["id"] == id)).and_then(|x| x["label"].as_str()).map(String::from).ok_or("that menu has no such entry".into()) }
/// What an entry in a tray menu is called.
pub fn entry(item: &str, id: i32) -> Result<String, String> { label(&connect(BusType::Session).ok_or("no session bus")?, item, id) }
/// Uses the entry, if it still is what the person agreed to.
pub fn choose(item: &str, id: i32, same: impl Fn(&str) -> bool) -> Result<Value, String> {
    let c = connect(BusType::Session).ok_or("no session bus")?;
    if same(&label(&c, item, id)?) { click(&c, item, id) } else { Err("the menu changed meanwhile".into()) }
}
fn click(c: &Connection, item: &str, id: i32) -> Result<Value, String> {
    let (n, p) = split(item);
    let m: dbus::Path = c.with_proxy(&n[..], p, WAIT).get(ITEM, "Menu").map_err(|_| "this program has no menu")?;
    c.with_proxy(&n[..], m, WAIT).method_call::<(), _, _, _>(MENU, "Event", (id, "clicked", Variant(0i32), 0u32)).map_err(|e| e.message().unwrap_or("it did not answer").to_string())?;
    Ok(json!(true))
}
fn command(c: &Connection, sys: Option<&Connection>, st: &State, cmd: Cmd) -> Result<Value, String> {
    let e = |e: dbus::Error| e.message().unwrap_or("it did not answer").to_string();
    match cmd {
        Cmd::Players => return Ok(players(c)),
        Cmd::Seek(to, w) => {
            let (n, _) = player(c, w).ok_or("nothing is playing")?;
            let p = c.with_proxy(n, "/org/mpris/MediaPlayer2", WAIT);
            let now: i64 = p.get(PLAYER, "Position").map_err(e)?;
            p.method_call::<(), _, _, _>(PLAYER, "Seek", ((to * 1e6) as i64 - now,)).map_err(e)?;
        }
        Cmd::Gate(..) | Cmd::Key(..) => {}
        Cmd::Media(m, w) => { let (n, _) = player(c, w).ok_or("nothing is playing")?; c.with_proxy(n, "/org/mpris/MediaPlayer2", WAIT).method_call::<(), _, _, _>(PLAYER, m, ()).map_err(e)?; }
        Cmd::Wifi(on) => { sys.ok_or("no system bus")?.with_proxy(NM, "/org/freedesktop/NetworkManager", WAIT).set(NM, "WirelessEnabled", on).map_err(e)?; }
        Cmd::Bluetooth(on) => {
            let sys = sys.ok_or("no system bus")?;
            let radios = bluetooth(sys).1;
            if radios.is_empty() { return Err("no Bluetooth here".into()); }
            for r in radios { sys.with_proxy("org.bluez", r, WAIT).set("org.bluez.Adapter1", "Powered", on).map_err(e)?; }
        }
        Cmd::Networks(find) => return radio::networks(sys.ok_or("no system bus")?, find),
        Cmd::Leave => return radio::leave(sys.ok_or("no system bus")?),
        Cmd::Devices(find) => {
            let sys = sys.ok_or("no system bus")?;
            // Each request keeps the search going a little longer. When they stop coming, it ends by itself.
            if find && st.lock().unwrap().search.replace(Instant::now() + Duration::from_secs(8)).is_none() { radio::search(sys, true); }
            return radio::devices(sys);
        }
        Cmd::Join(..) | Cmd::Pair(..) => {}
        Cmd::Close(id) => { if !st.lock().unwrap().close(id, 2) { return Err("that message is gone".into()); } }
        Cmd::Clear => { let mut s = st.lock().unwrap(); let ids: Vec<u32> = s.notes.iter().map(|n| n.id).collect(); for i in ids { s.close(i, 2); } }
        Cmd::Act(id, key) => {
            let mut s = st.lock().unwrap();
            if !s.notes.iter().any(|n| n.id == id && n.actions.iter().any(|a| a.0 == key)) { return Err("that message has no such button".into()); }
            s.out.push(signal("/org/freedesktop/Notifications", NOTES, "ActionInvoked").append2(id, key));
            s.close(id, 2);
        }
        Cmd::Tray(i) => { let (n, p) = split(&i); c.with_proxy(n, p, WAIT).method_call::<(), _, _, _>(ITEM, "Activate", (0i32, 0i32)).map_err(e)?; }
        Cmd::Menu(i) => return menu(c, &i),
        Cmd::Click(i, id) => return click(c, &i, id),
    }
    Ok(json!(true))
}

/// The descriptor is only available if watching is switched on before the connection is built.
pub fn connect(b: BusType) -> Option<Connection> { let mut c = Channel::get_private(b).ok()?; c.set_watch_enabled(true); Some(c.into()) }

pub fn run(link: Link, cmds: Receiver<(u64, Cmd)>, wake: Wake, ui: bool) {
    let st: State = Default::default();
    let Some(c) = connect(BusType::Session) else {
        eprintln!("sui: no session bus, so no messages, media or tray");
        while let Ok((t, _)) = cmds.recv() { link.send(Msg::Done(t, Err("no session bus".into()))); }
        return;
    };
    let sys = connect(BusType::System);
    listen(&c, &st);
    // Before the others, which would answer that they do not know it.
    if ui {
        let (mut r, s) = (MatchRule::new(), st.clone());
        (r.msg_type, r.path) = (Some(MessageType::MethodCall), Some(crate::keyring::PATH.into()));
        c.start_receive(r, Box::new(move |m, _| { s.lock().unwrap().keys.push(m); true }));
    }
    serve(&c, &st);
    if let Some(s) = &sys { listen_system(s, &st); }
    for w in ["owner", "media", "tray", "net", "bt"] { st.lock().unwrap().mark(w, 0); }
    let fds = [wake.fd(), c.channel().watch().fd, sys.as_ref().map_or(-1, |s| s.channel().watch().fd)];
    let (mut ear, mut agent, mut keys) = (None, polkit::Agent::default(), crate::keyring::Keys::default());
    // Without a dot nobody could type the password.
    if ui { let mut s = st.lock().unwrap(); s.mark("agent", 0); s.mark("keys", 0); }
    loop {
        let now = Instant::now();
        let due: Vec<&str> = { let mut s = st.lock().unwrap(); let d = s.dirty.iter().filter(|d| d.1 <= now).map(|d| d.0).collect(); s.dirty.retain(|d| d.1 > now); d };
        for w in due {
            if w == "keys" { if ui { keys.register(&c); } continue }
            if w == "owner" { follow(&c, &st, &mut ear); }
            if w == "polkit" || w == "agent" {
                if w == "polkit" { agent.lost(&link); }
                if let Some(s) = sys.as_ref().filter(|_| ui && !agent.on) { agent.register(s); }
                st.lock().unwrap().alone = ui && !agent.on;
                continue
            }
            let v = match w {
                "notes" | "owner" => { let s = st.lock().unwrap(); json!({ "mine": s.mine, "mirror": ear.is_some(), "list": s.notes.iter().map(|n| json!({ "id": n.id, "app": n.app, "icon": n.icon, "picture": n.picture, "mirror": n.far, "title": n.title, "body": n.body, "urgency": n.urgency,
                    "actions": n.actions.iter().map(|a| json!({ "key": a.0, "label": a.1 })).collect::<Vec<_>>() })).collect::<Vec<_>>() }) }
                "media" => media(&c),
                "tray" => tray(&c, &st),
                "net" => sys.as_ref().map_or(Value::Null, network),
                _ => sys.as_ref().map_or(Value::Null, |s| bluetooth(s).0),
            };
            link.send(Msg::Set(match w { "notes" | "owner" => "notifications", "net" => "network", "bt" => "bluetooth", w => w }, v));
        }
        while let Ok((t, cmd)) = cmds.try_recv() {
            match cmd {
                Cmd::Join(n, p) => slow(&link, t, move || radio::join(&n, p)),
                Cmd::Key(k, p, tick) => keys.answer(&c, &k, Some(&p), tick),
                Cmd::Gate(k, ok) if k.starts_with("keyring ") => if !ok { keys.answer(&c, &k, None, None) },
                Cmd::Gate(k, ok) => if let Some(s) = &sys { agent.done(s, &k, ok) },
                Cmd::Pair(a, on) => slow(&link, t, move || radio::pair(&a, on)),
                cmd => link.send(Msg::Done(t, command(&c, sys.as_ref(), &st, cmd))),
            }
        }
        if let Some(e) = &mut ear { e.hear(&st); }
        let (l, gone) = { let mut s = st.lock().unwrap(); (std::mem::take(&mut s.keys), std::mem::take(&mut s.left)) };
        for m in l { keys.call(&c, m, &link); }
        for n in gone { keys.left(&n, &link); }
        if let Some(s) = &sys { let l = std::mem::take(&mut st.lock().unwrap().calls); for m in l { agent.call(s, m, &link); } s.channel().flush(); }
        if st.lock().unwrap().search.is_some_and(|t| t <= Instant::now()) { st.lock().unwrap().search = None; if let Some(s) = &sys { radio::search(s, false); } }
        let out: Vec<Message> = std::mem::take(&mut st.lock().unwrap().out);
        for m in out { let _ = c.channel().send(m); }
        c.channel().flush();
        // Messages may already be queued inside the library, where poll cannot see them.
        let more = c.process(Duration::ZERO).unwrap_or(false) | sys.as_ref().is_some_and(|s| s.process(Duration::ZERO).unwrap_or(false));
        if more { continue }
        let next = {
            let mut s = st.lock().unwrap();
            let now = Instant::now();
            let old: Vec<u32> = s.notes.iter().filter(|n| n.expires.is_some_and(|e| e <= now)).map(|n| n.id).collect();
            for id in old { s.close(id, 1); }
            if !s.out.is_empty() || !s.calls.is_empty() || !s.keys.is_empty() || !s.left.is_empty() { Some(Duration::ZERO) }
            else { s.notes.iter().filter_map(|n| n.expires).chain(s.search).chain(s.dirty.iter().map(|d| d.1)).min().map(|t| t.saturating_duration_since(Instant::now())) }
        };
        let all = [fds[0], fds[1], fds[2], ear.as_ref().map_or(-1, |e| e.c.watch().fd)];
        if poll(&all, next)[0] { wake.drain(); }
        if !c.channel().is_connected() { return; }
        if ear.as_ref().is_some_and(|e| !e.c.is_connected()) { ear = None; }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn plain_text() {
        assert_eq!(super::plain("<b>Hi</b> a < b &amp;lt; <a href=\"x\">y</a>"), "Hi a < b &lt; y");
        assert_eq!(super::unquote("/tmp/a%20b%E9%9F%B3%2"), "/tmp/a b音%2");
        assert_eq!(super::split(":1.2/org/x"), (":1.2".into(), "/org/x".into()));
    }
}
