//! The only file that knows about Hyprland.
use crate::util::runtime_dir;
use serde_json::{json, Value};
use std::{io::{Read, Write}, os::unix::net::UnixStream, path::PathBuf, time::Duration};

pub struct Hypr { dir: PathBuf }
/// Workspaces nobody uses, one per monitor, for the time the screen is locked.
const ASIDE: i64 = 9001;

/// A Lua string literal that is safe for any content.
fn lua(s: &str) -> String {
    let mut o = String::from("\"");
    for b in s.bytes() {
        match b { b'"' | b'\\' => { o.push('\\'); o.push(b as char) } 0x20..=0x7e => o.push(b as char), _ => o.push_str(&format!("\\{b:03}")) }
    }
    o + "\""
}
/// Hyprland answers "77cac5c7 0deg", with the opacity first, or several colours before the angle.
fn edge(s: &str) -> Option<String> {
    let (c, angle): (Vec<&str>, Vec<&str>) = s.split_whitespace().partition(|w| !w.ends_with("deg"));
    let c: Vec<String> = c.iter().map(|c| u32::from_str_radix(c, 16).ok().map(|v| format!("rgba({:06x}{:02x})", v & 0xff_ffff, v >> 24))).collect::<Option<_>>()?;
    match c.len() { 0 => None, 1 => Some(c[0].clone()), _ => Some(format!("{{ colors = {{ {} }}, angle = {} }}", c.iter().map(|c| lua(c)).collect::<Vec<_>>().join(", "), angle.first()?.trim_end_matches("deg").parse::<i32>().ok()?)) }
}
fn address(a: &str) -> Result<String, String> {
    let h = a.strip_prefix("0x").unwrap_or(a);
    if h.is_empty() || !h.chars().all(|c| c.is_ascii_hexdigit()) { return Err("that is not a window address".into()); }
    Ok(format!("\"address:0x{h}\""))
}

impl Hypr {
    pub fn new() -> Option<Self> {
        let dir = runtime_dir().join("hypr").join(std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?);
        dir.join(".socket.sock").exists().then_some(Hypr { dir })
    }
    pub fn events(&self) -> Option<UnixStream> {
        let s = UnixStream::connect(self.dir.join(".socket2.sock")).ok()?;
        s.set_nonblocking(true).ok()?;
        Some(s)
    }
    fn ask(&self, cmd: &str) -> std::io::Result<String> {
        let mut s = UnixStream::connect(self.dir.join(".socket.sock"))?;
        s.set_read_timeout(Some(Duration::from_millis(800)))?;
        s.set_write_timeout(Some(Duration::from_millis(800)))?;
        s.write_all(cmd.as_bytes())?;
        let mut out = Vec::new();
        s.read_to_end(&mut out)?;
        Ok(String::from_utf8_lossy(&out).into_owned())
    }
    fn json(&self, what: &str) -> Value { self.ask(&format!("j/{what}")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null) }
    fn eval(&self, code: &str) -> Result<Value, String> {
        let r = self.ask(&format!("eval {code}")).map_err(|e| format!("Hyprland did not answer: {e}"))?;
        if r.trim() == "ok" { Ok(json!(true)) } else { Err(r.trim().to_string()) }
    }

    /// Monitors, each with its ten workspaces and the window in front, plus a plain list of windows.
    pub fn read(&self) -> (Value, Value) {
        let (mons, spaces, clients) = (self.json("monitors"), self.json("workspaces"), self.json("clients"));
        let none = vec![];
        let (mons, spaces, clients) = (mons.as_array().unwrap_or(&none), spaces.as_array().unwrap_or(&none), clients.as_array().unwrap_or(&none));
        let recent = |id: i64| clients.iter().filter(|c| c["workspace"]["id"] == id && c["mapped"] != false).min_by_key(|c| c["focusHistoryID"].as_i64().unwrap_or(i64::MAX));
        let monitors: Vec<Value> = mons.iter().map(|m| {
            let active = m["activeWorkspace"]["id"].as_i64().unwrap_or(1);
            let base = if active > 0 { (active - 1) / 10 * 10 } else { 0 };
            let list: Vec<Value> = (base + 1..=base + 10).map(|id| json!({ "id": id, "app": recent(id).map(|c| c["class"].clone()) })).collect();
            let full = spaces.iter().any(|s| s["id"] == active && s["hasfullscreen"] == true) && recent(active).is_some_and(|c| c["fullscreen"].as_i64().unwrap_or(0) >= 2);
            // Nothing to see but the wallpaper: no window here, none that is pinned to every workspace, and no scratchpad on top.
            let empty = recent(active).is_none() && m["specialWorkspace"]["id"].as_i64().unwrap_or(0) == 0 && !clients.iter().any(|c| c["pinned"] == true && c["monitor"] == m["id"]);
            json!({ "name": m["name"], "at": [m["x"], m["y"]], "focused": m["focused"], "active": active, "full": full, "empty": empty, "list": list,
                    "window": recent(active).map(|c| json!({ "title": c["title"], "app": c["class"], "address": c["address"] })) })
        }).collect();
        let windows: Vec<Value> = clients.iter().map(|c| json!({ "address": c["address"], "title": c["title"], "app": c["class"], "workspace": c["workspace"]["id"] })).collect();
        (json!({ "monitors": monitors }), json!(windows))
    }

    /// Goes to a workspace. When each monitor has its own set of ten (1-10, 11-20), a number from 1 to 10 moves them all together.
    pub fn go(&self, n: i64, desktop: &Value) -> Result<Value, String> {
        let none = vec![];
        let mons = desktop["monitors"].as_array().unwrap_or(&none);
        let set = |m: &Value| (m["active"].as_i64().unwrap_or(1) - 1).max(0) / 10;
        let mut sets: Vec<i64> = mons.iter().map(set).collect();
        sets.sort();
        sets.dedup();
        let mut code = String::new();
        if n <= 10 && mons.len() > 1 && sets.len() == mons.len() {
            let mut order: Vec<&Value> = mons.iter().collect();
            order.sort_by_key(|m| m["focused"] == true);
            for m in order {
                let id = set(m) * 10 + n;
                code += &format!("hl.dispatch(hl.dsp.focus({{ monitor = {} }})) hl.dispatch(hl.dsp.focus({{ workspace = {id} }})) ", lua(m["name"].as_str().unwrap_or("")));
            }
        } else { code = format!("hl.dispatch(hl.dsp.focus({{ workspace = {n} }}))"); }
        self.eval(&code)
    }
    pub fn focus(&self, a: &str) -> Result<Value, String> { self.eval(&format!("hl.dispatch(hl.dsp.focus({{ window = {} }}))", address(a)?)) }
    pub fn close(&self, a: &str) -> Result<Value, String> { self.eval(&format!("hl.dispatch(hl.dsp.window.close({{ window = {} }}))", address(a)?)) }
    /// Programs are started by the compositor, so they outlive sui.
    pub fn exec(&self, cmd: &str) -> Result<Value, String> { self.eval(&format!("hl.dispatch(hl.dsp.exec_cmd({}))", lua(cmd))) }
    /// The colours of the window edges, for the one in front and for the others, ready for `set_edges`.
    pub fn edges(&self) -> Option<[String; 2]> {
        let get = |k: &str| edge(self.json(&format!("getoption general:col.{k}_border"))["gradient"].as_str()?);
        Some([get("active")?, get("inactive")?])
    }
    pub fn set_edges(&self, c: &[String; 2]) -> Result<Value, String> {
        let f = |s: &String| if s.starts_with('{') { s.clone() } else { lua(s) };
        self.eval(&format!("hl.config({{ general = {{ col = {{ active_border = {}, inactive_border = {} }} }} }})", f(&c[0]), f(&c[1])))
    }
    /// Slides every monitor that shows something to an empty workspace, and tells which ones to go back to.
    pub fn aside(&self, desktop: &Value) -> Value {
        let mut l: Vec<&Value> = desktop["monitors"].as_array().into_iter().flatten().collect();
        l.sort_by_key(|m| m["focused"] == true);
        let (mut code, mut back) = (String::new(), vec![]);
        for (i, m) in l.iter().enumerate() {
            let (name, id) = (lua(m["name"].as_str().unwrap_or("")), m["active"].as_i64().unwrap_or(0));
            if m["empty"] != true && id > 0 { code += &format!("hl.dispatch(hl.dsp.focus({{ monitor = {name} }})) hl.dispatch(hl.dsp.focus({{ workspace = {} }})) ", ASIDE + i as i64); back.push(json!([m["name"], id])); }
            else if m["focused"] == true && !back.is_empty() { code += &format!("hl.dispatch(hl.dsp.focus({{ monitor = {name} }}))"); }
        }
        if !back.is_empty() { if let Err(e) = self.eval(&code) { eprintln!("sui: sliding the windows away: {e}"); } }
        json!({ "spaces": back, "focus": l.last().filter(|m| m["focused"] == true).map(|m| &m["name"]) })
    }
    /// The way back. A monitor that was unplugged in the meantime is left out.
    pub fn back(&self, to: &Value, desktop: &Value) {
        let here = |n: &Value| desktop["monitors"].as_array().into_iter().flatten().any(|m| m["name"] == *n);
        let name = |n: &Value| lua(n.as_str().unwrap_or(""));
        let mut code: String = to["spaces"].as_array().into_iter().flatten().filter(|s| here(&s[0])).map(|s| format!("hl.dispatch(hl.dsp.focus({{ monitor = {} }})) hl.dispatch(hl.dsp.focus({{ workspace = {} }})) ", name(&s[0]), s[1].as_i64().unwrap_or(1))).collect();
        if code.is_empty() { return; }
        if here(&to["focus"]) { code += &format!("hl.dispatch(hl.dsp.focus({{ monitor = {} }}))", name(&to["focus"])); }
        if let Err(e) = self.eval(&code) { eprintln!("sui: going back to the windows: {e}"); }
    }
    /// Whether a new lock program may take over from one that is there. sui needs it after a crash of its own, and at no other time: `hypridle`
    /// starts `hyprlock` after a while, and that would push a healthy lock aside. Nothing is written to Hyprland's files.
    pub fn heir(&self, on: bool) { if let Err(e) = self.eval(&format!("hl.config({{ misc = {{ allow_session_lock_restore = {on} }} }})")) { eprintln!("sui: lock setting: {e}"); } }
    pub fn has_heir(&self) -> bool { let v = self.json("getoption misc:allow_session_lock_restore"); v["bool"] == true || v["int"].as_i64().unwrap_or(0) != 0 }
    /// The dot is drawn and clicked above the lock, and the wallpaper is drawn there, but only while the lock is ours. Above another lock program it would be a hole.
    pub fn above_lock(&self, on: bool) {
        let rule = |name: &str, what: &str, n: i32| format!("hl.layer_rule({{ name = \"{name}\", match = {{ namespace = \"{what}\" }}, above_lock = {} }}) ", if on { n } else { 0 });
        if let Err(e) = self.eval(&(rule("sui-lock", "sui-(dot|fan)", 2) + &rule("sui-lock-wallpaper", "sui-wallpaper", 1))) { eprintln!("sui: lock rule: {e}"); }
    }
    pub fn exit(&self) -> Result<Value, String> { self.eval("hl.dispatch(hl.dsp.exit())") }
    /// sui animates itself, so its layers must not fade in as well. This lasts until Hyprland reloads and touches no file.
    /// The whole name has to match. Without this rule the desktop's own pop animation shows a second, shifted dot whenever a fan opens or closes.
    pub fn rules(&self) { if let Err(e) = self.eval("hl.layer_rule({ match = { namespace = \"sui-.*\" }, no_anim = true })") { eprintln!("sui: layer rule: {e}"); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_edges() {
        assert_eq!(super::edge("77cac5c7 0deg").unwrap(), "rgba(cac5c777)");
        assert_eq!(super::edge("ff112233 80445566 45deg").unwrap(), "{ colors = { \"rgba(112233ff)\", \"rgba(44556680)\" }, angle = 45 }");
        assert!(super::edge("").is_none() && super::edge("oops 0deg").is_none());
    }
    #[test]
    fn quoting() {
        assert_eq!(lua("a\"b\\c\n"), "\"a\\\"b\\\\c\\010\"");
        assert!(address("0x56ab").is_ok() && address("0x1\" })) os.exit()").is_err() && address("").is_err());
    }
}
