//! Holds the state, runs actions, answers the socket, and keeps the drawing side alive.
use crate::{actions::{self, Risk}, apps, audio, bus, clip, config, hypr::Hypr, lock, polkit::{self, Gate}, util::*};
use serde_json::{json, Map, Value};
use std::{collections::{HashMap, VecDeque}, io::{Read, Write}, os::{fd::AsRawFd, unix::{fs::PermissionsExt, net::{UnixListener, UnixStream}, process::CommandExt}},
    process::{Child, Command, Stdio}, sync::mpsc::{channel, Receiver, Sender}, time::{Duration, Instant, SystemTime}};

pub enum Msg { Set(&'static str, Value), Done(u64, Result<Value, String>), Named(u64, Result<String, String>), Said(u64, String), Gate(Gate), GateGone(String), Tried(u64, Result<(), String>), Opened(Result<(), String>) }
#[derive(Clone)]
pub struct Link(Sender<Msg>, Wake);
impl Link { pub fn send(&self, m: Msg) { let _ = self.0.send(m); self.1.wake(); } }

/// What agents do not get to read: password prompts, and the questions to the person, which can show a piece of the clipboard.
const PRIVATE: &[&str] = &["unlock", "asks"];
fn ask(wish: &str) -> String { format!("An agent wants to: {wish}. Is that OK?") }
/// A name from a program, short and in quotes. It cannot end the quote itself, start a line or turn the text around.
fn quoted(s: &str, most: usize, none: &str) -> String {
    let s: String = s.chars().filter(|c| c.is_whitespace() || !c.is_control() && !matches!(c, '\u{ad}' | '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')).map(|c| if matches!(c, '“' | '”' | '„' | '"') { '\'' } else { c }).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.is_empty() { none.into() } else if s.chars().count() > most { format!("“{}…”", s.chars().take(most).collect::<String>().trim_end()) } else { format!("“{s}”") }
}

struct Client { s: UnixStream, buf: Vec<u8>, out: Vec<u8>, sub: bool, dead: bool }
/// A question on screen. `run` is the action that starts if the answer is yes; without it the answer itself is the result.
struct Ask { id: u64, token: u64, text: String, options: Vec<String>, icons: Value, tick: Value, firm: bool, run: Option<(String, Value)>, until: Instant }
/// A program that waits for a password. The first in line is on screen, and its minute only starts then.
struct Lock { id: u64, gate: Gate, note: String, busy: bool, tries: u32, until: Option<(Instant, u64)> }
/// A screenshot is on the clipboard at once. The message about it has the picture and waits a while for more, then the file is gone.
const SHOT: &str = r#"pidof slurp >/dev/null && exit; a=$(slurp) || exit; f=$(mktemp --suffix=.png -p "${XDG_RUNTIME_DIR:-/tmp}" sui-shot-XXXXXX) || exit; trap 'rm -f "$f"' EXIT
grim -g "$a" "$f" && wl-copy -t image/png <"$f" || exit
case $(notify-send -a Screenshot -t 12000 -h "string:image-path:$f" -A edit=Edit -A save=Save "Screenshot copied" "$(echo "${a#* }" | sed 's/x/ × /')") in
edit) if command -v swappy >/dev/null; then swappy -f "$f"; else satty -f "$f"; fi;;
save) d=$(xdg-user-dir PICTURES 2>/dev/null || echo "$HOME/Pictures")/Screenshots; n=Screenshot_$(date +%Y-%m-%d_%H.%M.%S).png
if mkdir -p "$d" && cp "$f" "$d/$n"; then notify-send -a Screenshot -t 5000 "Screenshot saved" "Screenshots/$n"; else notify-send -a Screenshot "The screenshot could not be saved" "$d"; fi;;
esac"#;
/// The screen is locked. `back` is where the windows are, `calls` wait until it is really locked, and `due` is when the dot has to have answered.
/// The guard is a small shell that starts sui again if it dies now, because only a running sui can open this lock.
/// `heir` is the setting of the person that is changed for this time, see `Hypr::heir`.
struct Held { heir: bool, back: Value, calls: Vec<u64>, due: Option<Instant>, guard: Option<Child> }
/// The usual lock program, for when the dot cannot do it.
const OTHER_LOCK: &str = "pidof hyprlock || exec hyprlock";
const MINUTE: Duration = Duration::from_secs(60);
/// Hyprland itself may take five seconds to say that the screen is locked.
const ANSWER: Duration = Duration::from_secs(7);
struct Daemon {
    state: Map<String, Value>, hypr: Option<Hypr>, clients: HashMap<u64, Client>, waiting: HashMap<u64, (u64, Value)>, next: u64, asks: Vec<Ask>,
    audio: (Sender<audio::Cmd>, Wake), bus: (Sender<(u64, bus::Cmd)>, Wake), log: Option<std::fs::File>, cpu: (u64, u64), locks: VecDeque<Lock>, chat: Option<crate::chat::Chat>, link: Link,
    /// The person's own window edges, while the avatar has replaced them.
    edges: Option<[String; 2]>, held: Option<Held>,
}
const LIMIT: usize = 1 << 20;

/// The battery of the computer itself, not of a mouse or headphones. `None` without one.
pub fn battery() -> Option<Value> {
    let dir = std::env::var_os("SUI_POWER").unwrap_or("/sys/class/power_supply".into());
    let (mut full, mut states) = (vec![], vec![]);
    for d in std::fs::read_dir(dir).ok()?.flatten() {
        let get = |k: &str| std::fs::read_to_string(d.path().join(k)).unwrap_or_default().trim().to_string();
        if get("type") != "Battery" || get("scope") == "Device" { continue }
        if let Ok(n) = get("capacity").parse::<i64>() { full.push(n.clamp(0, 100)); states.push(get("status")); }
    }
    let level = full.iter().sum::<i64>() / (full.len() as i64).max(1);
    let is = |s: &str| states.iter().any(|x| x == s);
    let plugged = !is("Discharging") || is("Charging");
    (!full.is_empty()).then(|| json!({ "level": level, "charging": is("Charging"), "plugged": plugged, "low": level <= 15 && !plugged }))
}
/// Memory, swap, processor use and the battery. Only read when somebody asks.
pub fn system(prev: &mut (u64, u64)) -> Value {
    let m = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let g = |k: &str| m.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(':')?.split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(0.0);
    let used = |total: f64, free: f64| if total > 0.0 { ((total - free) / total * 100.0).round() as i64 } else { 0 };
    let s = std::fs::read_to_string("/proc/stat").unwrap_or_default();
    let v: Vec<u64> = s.lines().next().unwrap_or("").split_whitespace().skip(1).take(8).filter_map(|x| x.parse().ok()).collect();
    let (all, idle) = (v.iter().sum::<u64>(), v.get(3).unwrap_or(&0) + v.get(4).unwrap_or(&0));
    let (da, di) = (all.saturating_sub(prev.0), idle.saturating_sub(prev.1));
    *prev = (all, idle);
    json!({ "memory": used(g("MemTotal"), g("MemAvailable")), "swap": used(g("SwapTotal"), g("SwapFree")), "cpu": if da > 0 { (100.0 * (da - di.min(da)) as f64 / da as f64).round() as i64 } else { 0 }, "battery": battery() })
}

/// Starts a helper that must not become a zombie or hold our descriptors.
fn spawn(cmd: &str, args: &[&str]) -> Result<Value, String> {
    let mut c = Command::new(cmd).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| format!("{cmd}: {e}"))?;
    std::thread::spawn(move || c.wait());
    Ok(json!(true))
}

impl Daemon {
    fn set(&mut self, key: &str, v: Value) {
        if self.state.get(key) == Some(&v) { return; }
        self.cast(&json!({ "event": "change", "key": key, "value": v }));
        self.state.insert(key.into(), v);
    }
    fn cast(&mut self, v: &Value) { let l = format!("{v}\n"); for c in self.clients.values_mut().filter(|c| c.sub) { c.put(&l); } }
    fn refresh(&mut self) { if let Some((d, w)) = self.hypr.as_ref().map(Hypr::read) { self.set("desktop", d); self.set("windows", w); } }
    fn show_asks(&mut self) { let v = json!(self.asks.iter().filter(|a| !a.text.is_empty() || a.run.is_none()).map(|a| json!({ "id": a.id, "text": a.text, "options": a.options, "icons": a.icons, "tick": a.tick, "firm": a.firm, "approval": a.run.is_some() })).collect::<Vec<_>>()); self.set("asks", v); }
    fn show_lock(&mut self) {
        let v = self.locks.front_mut().map_or(Value::Null, |l| {
            // The clock time is for the countdown at the dot.
            let end = l.until.get_or_insert_with(|| (Instant::now() + MINUTE, SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_secs() + MINUTE.as_secs())).1;
            json!({ "id": l.id, "text": l.gate.text, "user": l.gate.user, "other": l.gate.other, "program": l.gate.program, "note": l.note, "busy": l.busy, "until": end,
                "extra": l.gate.extra.as_ref().map(|x| json!({ "title": x.title, "choice": x.choice.as_ref().map(|c| json!({ "text": c.0, "on": c.1 })), "fresh": x.fresh, "confirm": x.confirm, "yes": x.yes, "no": x.no })) })
        });
        self.set("unlock", v);
    }
    /// The question is over: answered, refused, out of time, or no longer wanted.
    fn end_lock(&mut self, i: usize, r: Result<(), &str>) {
        let Some(l) = self.locks.remove(i) else { return };
        self.write_log("person", "password", &json!({ "for": l.gate.text }), &r.map(|_| Value::Null).map_err(String::from));
        let _ = self.bus.0.send((0, bus::Cmd::Gate(l.gate.cookie, r.is_ok())));
        self.bus.1.wake();
        self.show_lock();
    }
    /// Passwords come in here and nowhere else. This is not an action, so agents never see it and nothing writes it down.
    fn unlock(&mut self, id: &Value, password: Option<&str>, tick: Option<bool>) -> Result<Value, String> {
        let l = self.locks.front_mut().filter(|l| *id == l.id).ok_or("that question is gone")?;
        let Some(p) = password.map(String::from) else { self.end_lock(0, Err("the person said no")); return Ok(json!(true)) };
        if l.busy { return Err("still checking the last one".into()); }
        if let Some(x) = &l.gate.extra {
            // The keyring judges it, and asks again or says that it is done.
            if p.is_empty() != x.confirm { return Err("that is no answer".into()); }
            (l.busy, l.until) = (true, None);
            let _ = self.bus.0.send((0, bus::Cmd::Key(l.gate.cookie.clone(), p, tick)));
            self.bus.1.wake();
            self.show_lock();
            return Ok(json!(true));
        }
        (l.busy, l.until, l.tries) = (true, None, l.tries + 1);
        let (g, id, link) = (l.gate.clone(), l.id, self.link.clone());
        std::thread::Builder::new().stack_size(256 * 1024).spawn(move || link.send(Msg::Tried(id, polkit::check(&g, &p)))).map_err(|e| e.to_string())?;
        self.show_lock();
        Ok(json!(true))
    }
    /// Where it is written that the screen is locked, for a sui that starts after a crash. It goes with the session.
    fn mark() -> std::path::PathBuf { socket_path().with_extension("lock") }
    /// Slides the windows away and lets the dot lock the screen. The answer comes when it is locked.
    fn lock(&mut self, token: u64, now: bool) -> Option<Result<Value, String>> {
        if let Some(h) = &mut self.held {
            if h.due.is_none() { return Some(Ok(json!(true))); }
            if self.state["lock"]["phase"] == "off" { return Some(Err("it is just being unlocked".into())); }
            h.calls.push(token);
            return None;
        }
        if !self.clients.values().any(|c| c.sub) || self.hypr.is_none() { return Some(spawn("sh", &["-c", OTHER_LOCK])); }
        if Command::new("pidof").arg("hyprlock").stdout(Stdio::null()).status().is_ok_and(|s| s.success()) { return Some(Ok(json!(true))); }
        // Nobody can answer these now.
        while !self.locks.is_empty() { self.end_lock(0, Err("the screen was locked")); }
        for a in std::mem::take(&mut self.asks) { self.settle(a, -1, false); }
        self.show_asks();
        let t = crate::ui::clock();
        self.hold(json!({ "since": format!("{:02}:{:02}", t.tm_hour, t.tm_min), "back": Value::Null, "heir": self.hypr.as_ref().unwrap().has_heir() }), now);
        if !now {
            let back = self.hypr.as_ref().unwrap().aside(&self.state["desktop"]);
            let _ = std::fs::write(Self::mark(), json!({ "since": self.state["lock"]["since"], "back": back, "heir": self.held.as_ref().unwrap().heir }).to_string());
            self.held.as_mut().unwrap().back = back;
        }
        self.held.as_mut().unwrap().calls.push(token);
        None
    }
    fn hold(&mut self, m: Value, quick: bool) {
        let _ = std::fs::write(Self::mark(), m.to_string());
        if let Some(h) = &self.hypr { h.heir(true); h.above_lock(true); }
        let guard = exe().ok().and_then(|e| Command::new("sh").args(["-c", "read -r _ || { sleep 1; exec \"$0\" daemon; }"]).arg(e).stdin(Stdio::piped()).process_group(0).spawn().map_err(|e| eprintln!("sui: the guard of the lock: {e}")).ok());
        self.held = Some(Held { heir: m["heir"] != false, back: m["back"].clone(), calls: vec![], due: Some(Instant::now() + ANSWER), guard });
        self.set("lock", json!({ "phase": "on", "quick": quick, "since": m["since"], "busy": false, "note": "" }));
    }
    fn say_lock(&mut self, phase: &str, busy: bool, note: &str) { let mut l = self.state["lock"].clone(); (l["phase"], l["busy"], l["note"]) = (json!(phase), json!(busy), json!(note)); self.set("lock", l); }
    /// The password of the person, typed at the lock. Like the others it is never written down.
    fn try_lock(&mut self, p: &str) -> Result<Value, String> {
        let l = &self.state["lock"];
        if l["phase"] != "on" || p.is_empty() { return Err("there is nothing to unlock".into()); }
        if l["busy"] == true { return Err("still checking the last one".into()); }
        let (p, link) = (p.to_string(), self.link.clone());
        std::thread::Builder::new().stack_size(256 * 1024).spawn(move || link.send(Msg::Opened(lock::check(&p)))).map_err(|e| e.to_string())?;
        self.say_lock("on", true, "");
        Ok(json!(true))
    }
    /// The screen is open again: the windows come back.
    fn end_held(&mut self) {
        let Some(mut h) = self.held.take() else { return };
        let _ = std::fs::remove_file(Self::mark());
        if let Some(mut g) = h.guard.take() { if let Some(mut i) = g.stdin.take() { let _ = i.write_all(b"\n"); } std::thread::spawn(move || g.wait()); }
        if let Some(y) = &self.hypr { y.above_lock(false); y.heir(h.heir); y.back(&h.back, &self.state["desktop"]); }
        for t in h.calls { self.finish(t, Err("the screen was not locked".into())); }
        self.refresh();
        self.set("lock", Value::Null);
    }
    /// The dot cannot lock, or another program already has.
    fn other_lock(&mut self) {
        let calls = self.held.as_mut().map(|h| std::mem::take(&mut h.calls)).unwrap_or_default();
        eprintln!("sui: the dot could not lock the screen, trying hyprlock");
        self.end_held();
        let r = spawn("sh", &["-c", OTHER_LOCK]);
        for t in calls { self.finish(t, r.clone()); }
    }
    /// Gives the windows the edges of the avatar, or their own ones back. Nothing is written to Hyprland's files.
    fn dress(&mut self) {
        let Some(h) = &self.hypr else { return };
        let r = match (crate::scene::edges(&self.state["config"]), &self.edges) {
            (Some(new), old) => { if old.is_none() { self.edges = h.edges(); } h.set_edges(&new.map(String::from)) }
            (None, Some(own)) => { let r = h.set_edges(own); self.edges = None; r }
            _ => return,
        };
        if let Err(e) = r { eprintln!("sui: window edges: {e}"); }
    }
    fn reload(&mut self) {
        match config::load() {
            Ok(c) => { self.set("chat", json!(c["chat"] != "" && crate::chat::find().is_some())); self.set("config", c); self.set("config_error", Value::Null); self.dress(); }
            Err(e) => { eprintln!("sui: {}: {e}. Keeping the last good settings.", config::path().display()); self.set("config_error", json!(e)); if !self.state.contains_key("config") { self.set("config", config::defaults()); } }
        }
    }
    /// Nobody waits for the answer any more.
    fn hush(&mut self) { if let Some(c) = self.chat.take() { self.waiting.remove(&c.1); } }
    fn write_log(&mut self, who: &str, action: &str, args: &Value, r: &Result<Value, String>) {
        let t = unsafe { let mut tm = std::mem::zeroed(); libc::localtime_r(&libc::time(std::ptr::null_mut()), &mut tm); tm };
        let line = format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}  {who:<7} {action} {}  {}\n", t.tm_year + 1900, t.tm_mon + 1, t.tm_mday, t.tm_hour, t.tm_min, t.tm_sec, actions::shown(args), match r { Ok(_) => "ok".into(), Err(e) => format!("failed: {e}") });
        let p = state_dir().join("actions.log");
        // One old file is kept, so the log can never fill the disk.
        if self.log.as_ref().is_some_and(|f| f.metadata().is_ok_and(|m| m.len() > LIMIT as u64)) { let _ = std::fs::rename(&p, state_dir().join("actions.old.log")); self.log = None; }
        if self.log.is_none() { let _ = std::fs::create_dir_all(state_dir()); self.log = std::fs::OpenOptions::new().create(true).append(true).open(&p).ok(); }
        if let Some(f) = &mut self.log { let _ = f.write_all(line.as_bytes()); }
    }
    fn answer(&mut self, client: u64, id: &Value, r: Result<Value, String>) {
        let v = match r { Ok(v) => json!({ "id": id, "ok": v }), Err(e) => json!({ "id": id, "error": e }) };
        if let Some(c) = self.clients.get_mut(&client) { c.put(&format!("{v}\n")); }
    }
    fn finish(&mut self, token: u64, r: Result<Value, String>) { if let Some((c, id)) = self.waiting.remove(&token) { self.answer(c, &id, r); } }

    /// What an agent wants, in words a person can judge. An error if there is no such thing, and `None` if `look_up` has to find the name first.
    fn wish(&self, a: &actions::Action, args: &Value) -> Option<Result<String, String>> {
        let find = |l: &Value, k: &str| l.as_array().and_then(|l| l.iter().find(|x| x[k] == args[k] || x[k].is_number() && x[k].as_f64() == args[k].as_f64()).cloned());
        let (s, turn) = (|v: &Value| v.as_str().unwrap_or("").to_string(), if args["on"] == true { "on" } else { "off" });
        Some(Ok(match a.id {
            "bluetooth.connect" | "bluetooth.disconnect" | "clipboard.delete" | "tray.click" => return None,
            "window.close" => match find(&self.state["windows"], "address") { Some(w) => format!("close window {}", quoted(&s(&w["title"]), 60, "without a title")), None => return Some(Err("there is no such window".into())) },
            "notification.act" => {
                let Some(m) = find(&self.state["notifications"]["list"], "id") else { return Some(Err("that message is gone".into())) };
                let Some(b) = find(&m["actions"], "key") else { return Some(Err("that message has no such button".into())) };
                format!("press {} on the message {} from {}", quoted(&s(&b["label"]), 30, "a button without a name"), quoted(&s(&m["title"]), 40, "without a title"), quoted(&s(&m["app"]), 24, "an unknown program"))
            }
            "network.set_wifi" => format!("turn Wi-Fi {turn}"),
            "bluetooth.set_power" => format!("turn Bluetooth {turn}"),
            "network.connect" => format!("join the Wi-Fi {}", quoted(&s(&args["name"]), 40, "without a name")),
            _ => {
                let more = actions::shown(args).as_object().filter(|m| !m.is_empty()).map(|m| m.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(", "));
                a.title.to_lowercase() + &more.map_or(String::new(), |m| format!(" ({})", m.chars().take(90).collect::<String>()))
            }
        }))
    }
    /// The names that sui does not have at hand. A program may take its time to answer, so this has a thread of its own.
    fn look_up(&self, token: u64, id: &str, args: &Value) {
        let (id, args) = (id.to_string(), args.clone());
        let title = self.state["tray"].as_array().and_then(|l| l.iter().find(|x| x["item"] == args["item"])).map(|x| x["title"].as_str().unwrap_or("").to_string());
        bus::apart(&self.link, move || Msg::Named(token, match &*id {
            "clipboard.delete" => clip::list().and_then(|l| match l.as_array().unwrap().iter().find(|x| x["id"].as_f64() == args["id"].as_f64()) {
                Some(x) if x["picture"] == true => Ok(format!("forget a copied picture ({})", x["text"].as_str().unwrap_or(""))),
                Some(x) => Ok(format!("forget the copied text {}", quoted(x["text"].as_str().unwrap_or(""), 40, "without letters"))),
                None => Err("that entry is gone".into()),
            }),
            "tray.click" => title.ok_or("that program is gone".to_string()).and_then(|t| Ok(format!("choose {} in the menu of {}", quoted(&bus::entry(args["item"].as_str().unwrap_or(""), args["id"].as_f64().unwrap_or(0.) as i32)?, 40, "an entry without a name"), quoted(&t, 30, "a program without a name")))),
            _ => crate::radio::device(args["address"].as_str().unwrap_or("")).map(|d| {
                let n = quoted(d["name"].as_str().unwrap_or(""), 40, "a device without a name");
                if id == "bluetooth.disconnect" { format!("disconnect {n} from Bluetooth") } else if d["paired"] == true { format!("connect {n} over Bluetooth") } else { format!("pair with a new Bluetooth device, {n}") }
            }),
        }), Msg::Named(token, Err("too busy".into())));
    }
    fn named(&mut self, token: u64, r: Result<String, String>) {
        let Some(i) = self.asks.iter().position(|a| a.token == token) else { return };
        match r {
            Ok(w) => { let a = &mut self.asks[i]; (a.text, a.until) = (ask(&w), Instant::now() + Duration::from_secs(60)); self.show_asks(); }
            Err(e) => { self.asks.remove(i); self.finish(token, Err(e)); }
        }
    }
    /// `None` means the answer comes later.
    fn call(&mut self, token: u64, id: &str, args: &Value, who: &str) -> Option<Result<Value, String>> {
        let Some(a) = actions::find(id) else { return Some(Err(format!("no action called \"{id}\""))) };
        if let Err(e) = a.check(args) { return Some(Err(e)); }
        if who == "agent" && id == "dot.answer" { return Some(Err("only the person at the screen can answer".into())); }
        if self.held.is_some() && (who == "agent" && a.risk == Risk::Destructive || id == "dot.pick") { return Some(Err("the screen is locked, so nobody can answer".into())); }
        if who == "agent" && a.risk == Risk::Destructive {
            if self.asks.len() >= 3 { return Some(Err("too many open questions".into())); }
            if !self.clients.values().any(|c| c.sub) { return Some(Err("nobody can approve this, because the dot is not running".into())); }
            // Without a name nobody could judge the question, so it is not shown before there is one.
            let text = match self.wish(a, args) { Some(Ok(w)) => ask(&w), Some(Err(e)) => return Some(Err(e)), None => { self.look_up(token, id, args); String::new() } };
            self.asks.push(Ask { id: token, token, text, options: vec![], icons: Value::Null, tick: Value::Null, firm: false, run: Some((id.into(), args.clone())), until: Instant::now() + Duration::from_secs(60) });
            self.show_asks();
            return None;
        }
        let r = self.act(token, id, args);
        if a.risk != Risk::Read && !id.starts_with("dot.") { self.write_log(who, id, args, r.as_ref().unwrap_or(&Ok(Value::Null))); }
        r
    }
    fn act(&mut self, token: u64, id: &str, args: &Value) -> Option<Result<Value, String>> {
        let (n, t, on) = (|k: &str| args[k].as_f64().unwrap_or(0.0), |k: &str| args[k].as_str().unwrap_or("").to_string(), args["on"].as_bool());
        let audio = |c| { let _ = self.audio.0.send(c); self.audio.1.wake(); None };
        let bus = |c| { let _ = self.bus.0.send((token, c)); self.bus.1.wake(); None };
        let (who, app) = (args["player"].as_str().map(String::from), args["app"].as_str().map(String::from));
        use bus::Cmd::*;
        match id {
            "audio.set_volume" => return audio(audio::Cmd { token, app, what: audio::What::Set(n("level").round()) }),
            "audio.change_volume" => return audio(audio::Cmd { token, app, what: audio::What::Change(n("by").round()) }),
            "audio.set_mute" => return audio(audio::Cmd { token, app, what: audio::What::Mute(on) }),
            "media.toggle" => return bus(Media("PlayPause", who)),
            "media.next" => return bus(Media("Next", who)),
            "media.previous" => return bus(Media("Previous", who)),
            "media.seek" => return bus(Seek(n("position"), who)),
            "media.list" => return bus(Players),
            "clipboard.list" => { bus::slow(&self.link, token, clip::list); return None; }
            "clipboard.copy" => { let i = n("id") as u64; bus::slow(&self.link, token, move || clip::copy(i)); return None; }
            "clipboard.delete" => { let i = n("id") as u64; bus::slow(&self.link, token, move || clip::delete(i)); return None; }
            "network.set_wifi" => return bus(Wifi(on == Some(true))),
            "bluetooth.set_power" => return bus(Bluetooth(on == Some(true))),
            "network.list" => return bus(Networks(args["find"] == true)),
            "network.connect" => return bus(Join(t("name"), args["password"].as_str().map(String::from))),
            "network.disconnect" => return bus(Leave),
            "bluetooth.list" => return bus(Devices(args["find"] == true)),
            "bluetooth.connect" => return bus(Pair(t("address"), true)),
            "bluetooth.disconnect" => return bus(Pair(t("address"), false)),
            "notification.close" => return bus(Close(n("id") as u32)),
            "notification.clear" => return bus(Clear),
            "notification.act" => return bus(Act(n("id") as u32, t("key"))),
            "tray.activate" => return bus(Tray(t("item"))),
            "tray.menu" => return bus(Menu(t("item"))),
            "tray.click" => return bus(Click(t("item"), n("id") as i32)),
            "dot.pick" => {
                if !self.clients.values().any(|c| c.sub) { return Some(Err("the dot is not running".into())); }
                let l = args["options"].as_array().unwrap().iter().take(1000).map(|v| v.as_str().unwrap_or("").to_string()).collect();
                self.asks.push(Ask { id: token, token, text: t("prompt"), options: l, icons: args["icons"].clone(), tick: args["tick"].clone(), firm: args["firm"] == true, run: None, until: Instant::now() + Duration::from_secs(300) });
                self.show_asks();
                return None;
            }
            "dot.answer" => {
                let Some(i) = self.asks.iter().position(|a| a.id as f64 == n("id") && (a.run.is_none() || !a.text.is_empty())) else { return Some(Err("that question is gone".into())) };
                let (a, choice) = (self.asks.remove(i), n("choice"));
                self.show_asks();
                self.settle(a, choice as i64, args["tick"] == true);
                return Some(Ok(json!(true)));
            }
            "theme.set_dark" => {
                let r = spawn("gsettings", &["set", "org.gnome.desktop.interface", "color-scheme", if on == Some(true) { "prefer-dark" } else { "prefer-light" }]);
                if r.is_ok() { self.set("theme", json!({ "dark": on })); }
                return Some(r);
            }
            "dot.open" => {
                let what = t("what");
                if !["wifi", "bluetooth", "messages", "media", "calendar", "clipboard", "volume"].contains(&&*what) { return Some(Err(format!("there is no fan called \"{what}\""))); }
                self.cast(&json!({ "event": "dot", "do": "open", "what": what }));
                return Some(Ok(json!(true)));
            }
            "system.lock" => return self.lock(token, args["now"] == true),
            "theme.set_avatar" => { let r = config::change("avatar_theme", args["on"].clone()); if r.is_ok() { self.reload(); } return Some(r.map(|_| json!(true))); }
            "dot.set_face" => { let r = config::change("face", json!(t("name"))); if r.is_ok() { self.reload(); } return Some(r.map(|_| json!(true))); }
            "dot.toggle" | "dot.close" => { self.cast(&json!({ "event": "dot", "do": &id[4..] })); return Some(Ok(json!(true))); }
            _ => {}
        }
        let desk = || self.hypr.as_ref().ok_or("Hyprland is not running".to_string());
        let conf = |k: &str| self.state["config"][k].as_str().unwrap_or("").to_string();
        Some((|| match id {
            "workspace.go" => desk()?.go(n("number") as i64, &self.state["desktop"]),
            "window.focus" => desk()?.focus(&t("address")),
            "window.close" => desk()?.close(&t("address")),
            "app.list" => Ok(json!(apps::list().iter().map(|a| json!({ "id": a.id, "name": a.name })).collect::<Vec<_>>())),
            "app.launch" => desk()?.exec(&apps::launch_command(&t("id"), &conf("terminal"))?),
            "web.search" => {
                let q: String = t("query").bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
                spawn("xdg-open", &[&format!("{}{q}", conf("search"))])
            }
            "screen.capture" => spawn("sh", &["-c", SHOT]),
            "system.sleep" => spawn("systemctl", &["suspend"]),
            "system.log_out" => desk()?.exit(),
            "system.restart" => spawn("systemctl", &["reboot"]),
            "system.shut_down" => spawn("systemctl", &["poweroff"]),
            _ => Err("not built yet".into()),
        })())
    }
    fn settle(&mut self, a: Ask, choice: i64, tick: bool) {
        let r = match a.run {
            None => match a.options.get(choice as usize) { Some(o) if choice >= 0 => Ok(if a.tick.is_null() { json!({ "index": choice, "choice": o }) } else { json!({ "index": choice, "choice": o, "tick": tick }) }), _ => Err("nothing was chosen".into()) },
            Some((id, args)) if choice == 1 => {
                // Ids can come to mean something else while the question is open. The yes was only for what the question said.
                let r = match &*id {
                    "notification.act" if actions::find(&id).and_then(|x| self.wish(x, &args)).is_none_or(|w| w.map_or(true, |w| ask(&w) != a.text)) => Some(Err("the message changed meanwhile".into())),
                    "tray.click" => { let (i, n, was) = (args["item"].as_str().unwrap_or("").to_string(), args["id"].as_f64().unwrap_or(0.) as i32, a.text.clone()); bus::slow(&self.link, a.token, move || bus::choose(&i, n, |l| was.contains(&format!("choose {} in the menu", quoted(l, 40, "an entry without a name"))))); None }
                    _ => self.act(a.token, &id, &args),
                };
                self.write_log("agent", &id, &args, r.as_ref().unwrap_or(&Ok(Value::Null))); match r { Some(r) => r, None => return } }
            Some((id, args)) => { let r = Err("the person said no".to_string()); self.write_log("agent", &id, &args, &r); r }
        };
        self.finish(a.token, r);
    }
    fn get(&mut self, path: &str, agent: bool) -> Result<Value, String> {
        let first = path.split('.').next().unwrap_or("");
        if agent && PRIVATE.contains(&first) { return Err(format!("agents cannot see \"{first}\"")); }
        if first == "system" || first.is_empty() { let v = system(&mut self.cpu); self.state.insert("system".into(), v); }
        if path.is_empty() { return Ok(self.state.iter().filter(|x| !agent || !PRIVATE.contains(&&**x.0)).map(|x| (x.0.clone(), x.1.clone())).collect::<Map<_, _>>().into()); }
        let mut v = self.state.get(first).ok_or(format!("no state called \"{first}\""))?;
        for p in path.split('.').skip(1) { v = p.parse::<usize>().ok().and_then(|i| v.get(i)).or_else(|| v.get(p)).ok_or(format!("nothing at \"{path}\""))?; }
        Ok(v.clone())
    }
    fn line(&mut self, client: u64, l: &[u8]) {
        let v: Value = match serde_json::from_slice(l) { Ok(v) => v, Err(e) => return self.answer(client, &Value::Null, Err(format!("not valid JSON: {e}"))) };
        let r = match v["op"].as_str().unwrap_or("") {
            "list" => Ok(json!(actions::ACTIONS.iter().map(|a| a.describe()).collect::<Vec<_>>())),
            "get" => self.get(v["path"].as_str().unwrap_or(""), v["from"] == "agent"),
            "subscribe" => {
                self.answer(client, &v["id"], Ok(json!(true)));
                let s = json!({ "event": "state", "state": self.state });
                if let Some(c) = self.clients.get_mut(&client) { c.sub = true; c.put(&format!("{s}\n")); }
                return;
            }
            "call" => {
                self.next += 1;
                let t = self.next;
                self.waiting.insert(t, (client, v["id"].clone()));
                let who = v["from"].as_str().filter(|w| ["person", "agent"].contains(w)).unwrap_or("script").to_string();
                if let Some(r) = self.call(t, v["action"].as_str().unwrap_or(""), &v["args"], &who) { self.finish(t, r); }
                return;
            }
            // A question for Claude. Only one at a time: a new one ends the one before, and so does closing the dot.
            "chat" => {
                self.hush();
                self.next += 1;
                let (t, c) = (self.next, &self.state["config"]);
                match if self.held.is_some() { Err("the screen is locked".into()) } else if self.state["chat"] != true { Err("nobody is there to answer".into()) } else { crate::chat::start(&self.link, t, c["chat"].as_str().unwrap_or(""), c["face"].as_str().unwrap_or(""), v["text"].as_str().unwrap_or(""), &v["past"]) } {
                    Ok(c) => { self.waiting.insert(t, (client, v["id"].clone())); self.chat = Some(c); return; }
                    Err(e) => Err(e),
                }
            }
            "hush" => { self.hush(); return; }
            "unlock" => self.unlock(&v["lock"], v["password"].as_str(), v["tick"].as_bool()),
            // These three come from the dot. None of them opens the lock without the password.
            "open_lock" => self.try_lock(v["password"].as_str().unwrap_or("")),
            "locked" => { if let Some(h) = &mut self.held { if self.state["lock"]["phase"] == "on" { h.due = None; } if let Some(y) = &self.hypr { y.heir(false); } for t in std::mem::take(&mut h.calls) { self.finish(t, Ok(json!(true))); } } Ok(json!(true)) }
            "lock_over" => match v["failed"] == true { true => { self.other_lock(); Ok(json!(true)) } false if self.state["lock"]["phase"] == "off" => { self.end_held(); Ok(json!(true)) } _ => Err("the password comes first".into()) },
            o => Err(format!("unknown operation \"{o}\", use list, get, call or subscribe")),
        };
        self.answer(client, &v["id"], r);
    }
}

impl Client {
    fn put(&mut self, s: &str) { self.out.extend_from_slice(s.as_bytes()); self.flush(); }
    fn flush(&mut self) {
        while !self.out.is_empty() {
            match self.s.write(&self.out) {
                Ok(0) => { self.dead = true; return }
                Ok(n) => { self.out.drain(..n); }
                // A reader that stopped reading is dropped instead of filling our memory.
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => { self.dead |= self.out.len() > 4 * LIMIT; return }
                Err(_) => { self.dead = true; return }
            }
        }
    }
    fn read(&mut self) -> Vec<Vec<u8>> {
        let mut b = [0u8; 4096];
        loop {
            match self.s.read(&mut b) {
                Ok(0) => { self.dead = true; break }
                Ok(n) => { self.buf.extend_from_slice(&b[..n]); if self.buf.len() > LIMIT { self.dead = true; break } }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => { self.dead = true; break }
            }
        }
        let mut lines = vec![];
        while let Some(i) = self.buf.iter().position(|c| *c == b'\n') { lines.push(self.buf.drain(..=i).collect()); }
        lines
    }
}

fn start_ui() -> Option<Child> {
    let mut c = Command::new(exe().ok()?);
    c.arg("ui").stdin(Stdio::null());
    unsafe { c.pre_exec(|| { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM); Ok(()) }); }
    c.spawn().map_err(|e| eprintln!("sui: cannot start the dot: {e}")).ok()
}
/// Watches the folder rather than the file, because editors replace files when they save.
fn watch_config() -> Option<i32> {
    use std::os::unix::ffi::OsStrExt;
    std::fs::create_dir_all(config_dir()).ok()?;
    let p = std::ffi::CString::new(config_dir().as_os_str().as_bytes()).ok()?;
    unsafe { let fd = libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC); (fd >= 0 && libc::inotify_add_watch(fd, p.as_ptr(), libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO | libc::IN_DELETE) >= 0).then_some(fd) }
}

pub fn run(ui: bool) -> Res<()> {
    let path = socket_path();
    if UnixStream::connect(&path).is_ok() { return Err(format!("already running at {}", path.display()).into()); }
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path)?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    listener.set_nonblocking(true)?;

    let wake = Wake::new()?;
    let (tx, rx): (_, Receiver<Msg>) = channel();
    let link = Link(tx, wake.clone());
    let (atx, arx) = channel();
    let (btx, brx) = channel();
    let (aw, bw) = (Wake::new()?, Wake::new()?);
    let small = || std::thread::Builder::new().stack_size(256 * 1024);
    { let (l, w) = (link.clone(), aw.clone()); small().name("audio".into()).spawn(move || audio::run(l, arx, w))?; }
    { let (l, w) = (link.clone(), bw.clone()); small().name("bus".into()).spawn(move || bus::run(l, brx, w, ui))?; }
    { let l = link.clone(); small().name("camera".into()).spawn(move || crate::camera::run(l))?; }

    let mut d = Daemon { state: Map::new(), hypr: Hypr::new(), clients: HashMap::new(), waiting: HashMap::new(), next: 0, asks: vec![], audio: (atx, aw), bus: (btx, bw), log: None, cpu: (0, 0), locks: VecDeque::new(), chat: None, link, edges: None, held: None };
    d.reload();
    for k in ["audio", "media", "network", "bluetooth", "unlock", "lock"] { d.set(k, Value::Null); }
    for k in ["asks", "tray", "windows", "microphone", "camera"] { d.set(k, json!([])); }
    d.set("desktop", json!({ "monitors": [] }));
    d.set("notifications", json!({ "mine": false, "list": [] }));
    let dark = Command::new("gsettings").args(["get", "org.gnome.desktop.interface", "color-scheme"]).stderr(Stdio::null()).output().is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("dark"));
    d.set("theme", json!({ "dark": dark }));
    if d.hypr.is_none() { eprintln!("sui: Hyprland was not found, so workspaces and windows are missing"); }
    if let Some(h) = &d.hypr { h.rules(); }
    d.refresh();
    let mut events = d.hypr.as_ref().and_then(Hypr::events);
    let (mut evbuf, inotify) = (Vec::new(), watch_config());
    // The session ended while the screen was locked. There is nothing left to guard.
    if d.hypr.is_none() && std::fs::remove_file(Daemon::mark()).is_ok() { let _ = std::fs::remove_file(&path); return Ok(()); }
    // It stopped while the screen was locked. The lock is still there, and only a sui that takes it over can open it.
    if let Some(m) = std::fs::read_to_string(Daemon::mark()).ok().filter(|_| ui && d.hypr.is_some()) { d.hold(serde_json::from_str(&m).unwrap_or(Value::Null), true); }
    let mut child = if ui { start_ui() } else { None };
    let (mut started, mut restart, mut title_due): (Instant, Option<Instant>, Option<Instant>) = (Instant::now(), None, None);
    let mut quick = 0u32;
    // The drawing side is watched through its socket, but a crash before it connects only shows here.
    unsafe { let f: extern "C" fn(i32) = on_child; libc::signal(libc::SIGCHLD, f as libc::sighandler_t); }
    CHILD_WAKE.set(wake.clone()).ok();

    loop {
        let ids: Vec<u64> = d.clients.keys().copied().collect();
        let mut fds = vec![wake.fd(), listener.as_raw_fd(), events.as_ref().map_or(-1, |e| e.as_raw_fd()), inotify.unwrap_or(-1)];
        fds.extend(ids.iter().map(|i| d.clients[i].s.as_raw_fd()));
        let stuck = d.clients.values().any(|c| !c.out.is_empty()).then(|| Instant::now() + Duration::from_millis(50));
        let next = [restart, title_due, stuck, d.asks.iter().map(|a| a.until).min(), d.locks.front().and_then(|l| l.until).map(|u| u.0), d.held.as_ref().and_then(|h| h.due)].into_iter().flatten().min().map(|t| t.saturating_duration_since(Instant::now()));
        let ready = poll(&fds, next);
        if ready[0] { wake.drain(); }
        while let Ok(m) = rx.try_recv() { match m {
            Msg::Set(k, v) => d.set(k, v),
            Msg::Done(t, r) => { if d.chat.as_ref().is_some_and(|c| c.1 == t) { d.chat = None; } d.finish(t, r) }
            Msg::Named(t, r) => d.named(t, r),
            Msg::Said(t, s) => if let Some((c, id)) = d.waiting.get(&t) { let l = format!("{}\n", json!({ "event": "said", "id": id, "text": s })); if let Some(c) = d.clients.get_mut(c) { c.put(&l); } },
            Msg::Gate(gate) => {
                let note = gate.extra.as_ref().map(|x| x.note.clone()).unwrap_or_default();
                match d.locks.iter_mut().find(|l| l.gate.cookie == gate.cookie) {
                    Some(l) => (l.gate, l.note, l.busy, l.until) = (gate, note, false, None),
                    None => { d.next += 1; d.locks.push_back(Lock { id: d.next, gate, note, busy: false, tries: 0, until: None }) }
                }
                d.show_lock();
                if d.held.is_some() { d.end_lock(d.locks.len() - 1, Err("the screen is locked")); }
            }
            Msg::Opened(r) => {
                d.write_log("person", "unlock", &json!({}), &r.clone().map(|_| Value::Null));
                match r { Ok(()) => { if let Some(h) = &mut d.held { h.due = Some(Instant::now() + ANSWER); } d.say_lock("off", false, "") } Err(e) => d.say_lock("on", false, &e) }
            }
            Msg::GateGone(k) => if let Some(i) = d.locks.iter().position(|l| l.gate.cookie == k) { let r = if d.locks[i].busy && d.locks[i].gate.extra.is_some() { Ok(()) } else { Err("the program gave up") }; d.end_lock(i, r) },
            Msg::Tried(id, r) => if let Some(i) = d.locks.iter().position(|l| l.id == id) { match r {
                Ok(()) => d.end_lock(i, Ok(())),
                Err(_) if d.locks[i].tries >= 3 => d.end_lock(i, Err("three wrong passwords")),
                Err(e) => { let l = &mut d.locks[i]; (l.busy, l.note, l.until) = (false, e, None); d.show_lock(); }
            } },
        } }
        if ready[1] { while let Ok((s, _)) = listener.accept() { if s.set_nonblocking(true).is_ok() { d.next += 1; d.clients.insert(d.next, Client { s, buf: vec![], out: vec![], sub: false, dead: false }); } } }
        if ready[2] {
            let mut b = [0u8; 4096];
            let gone = loop { match events.as_mut().unwrap().read(&mut b) { Ok(0) => break true, Ok(n) => evbuf.extend_from_slice(&b[..n]), Err(e) => break e.kind() != std::io::ErrorKind::WouldBlock } };
            let end = evbuf.iter().rposition(|c| *c == b'\n').map_or(0, |i| i + 1);
            let text = String::from_utf8_lossy(&evbuf[..end]).into_owned();
            evbuf.drain(..end);
            let names: Vec<&str> = text.lines().filter_map(|l| l.split(">>").next()).collect();
            if names.contains(&"configreloaded") { if let Some(h) = &d.hypr { h.rules(); if let Some(l) = &d.held { h.above_lock(true); h.heir(l.due.is_some()); } } d.edges = None; d.dress(); }
            const NOW: &[&str] = &["workspacev2", "focusedmonv2", "openwindow", "closewindow", "movewindowv2", "fullscreen", "activewindowv2", "monitoraddedv2", "monitorremovedv2", "moveworkspacev2", "destroyworkspacev2", "activespecialv2", "pin"];
            if names.iter().any(|n| NOW.contains(n)) { title_due = None; d.refresh(); }
            // Some programs change their title many times a second.
            else if names.contains(&"windowtitlev2") { title_due.get_or_insert(Instant::now() + Duration::from_secs(1)); }
            // The compositor is gone, and the desktop with it.
            if gone { d.hypr = None; d.end_held(); let _ = std::fs::remove_file(&path); return Ok(()); }
        }
        if ready[3] { let mut b = [0u8; 4096]; while unsafe { libc::read(inotify.unwrap(), b.as_mut_ptr().cast(), 4096) } > 0 {} d.reload(); }
        for (i, id) in ids.iter().enumerate() {
            let lines = if ready[4 + i] { d.clients.get_mut(id).unwrap().read() } else { vec![] };
            for l in lines { d.line(*id, &l); }
        }
        for c in d.clients.values_mut() { c.flush(); }
        let dead: Vec<u64> = d.clients.iter().filter(|c| c.1.dead).map(|c| *c.0).collect();
        for id in dead {
            d.clients.remove(&id);
            // Questions from someone who left are no longer worth asking.
            let gone: Vec<u64> = d.waiting.iter().filter(|w| w.1 .0 == id).map(|w| *w.0).collect();
            for t in &gone { d.waiting.remove(t); }
            if d.chat.as_ref().is_some_and(|c| gone.contains(&c.1)) { d.chat = None; }
            let n = d.asks.len();
            d.asks.retain(|a| !gone.contains(&a.token));
            if n != d.asks.len() { d.show_asks(); }
        }
        let now = Instant::now();
        while let Some(i) = d.asks.iter().position(|a| a.until <= now) { let a = d.asks.remove(i); d.show_asks(); d.settle(a, -1, false); }
        if d.locks.front().is_some_and(|l| l.until.is_some_and(|u| u.0 <= now)) { d.end_lock(0, Err("nobody answered in time")); }
        // The dot does not answer. A fresh one takes the lock over.
        if let Some(h) = d.held.as_mut().filter(|h| h.due.is_some_and(|t| t <= now)) { h.due = Some(now + ANSWER); if let Some(c) = &mut child { let _ = c.kill(); } }
        if title_due.is_some_and(|t| t <= now) { title_due = None; d.refresh(); }
        if child.as_mut().is_some_and(|c| !matches!(c.try_wait(), Ok(None))) {
            child = None;
            quick = if started.elapsed() < Duration::from_secs(5) { quick + 1 } else { 0 };
            eprintln!("sui: the dot stopped, starting it again");
            if d.held.is_some() { if quick >= 4 { d.other_lock(); } else { d.held.as_mut().unwrap().due = Some(now + ANSWER); if let Some(h) = &d.hypr { h.heir(true); } } }
            restart = Some(now + Duration::from_millis(200u64 << quick.min(8)));
        }
        if restart.is_some_and(|t| t <= now) { restart = None; started = now; child = start_ui(); }
    }
}
static CHILD_WAKE: std::sync::OnceLock<Wake> = std::sync::OnceLock::new();
extern "C" fn on_child(_: i32) { if let Some(w) = CHILD_WAKE.get() { w.wake(); } }

#[cfg(test)]
mod tests {
    use super::quoted;
    #[test]
    fn names_stay_inside_their_quotes() {
        assert_eq!(quoted("a” from “b\"\n c", 40, ""), "“a' from 'b' c”");
        assert_eq!(quoted("\u{202e}abc\u{200b}", 40, ""), "“abc”");
        assert_eq!((quoted(" \u{200b}\n", 9, "none").as_str(), quoted("long name", 5, "").as_str()), ("none", "“long…”"));
    }
}
