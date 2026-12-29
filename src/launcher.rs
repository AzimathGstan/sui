//! What typing at the dot finds: programs, a few commands, sums, and a web search as the last resort.
use crate::apps::App;
use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct Hit { pub icon: String, pub ask: String, pub done: String, pub act: String, pub args: Value, pub closes: bool }

/// Lower is better. Every typed word has to match somewhere.
fn score(name: &str, words: &str, typed: &[&str]) -> Option<usize> {
    let n = name.to_lowercase();
    let mut s = 0;
    for t in typed {
        s += if n.starts_with(t) { 0 } else if n.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(t)) { 1 } else if words.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(t)) { 2 } else if n.contains(t) { 3 } else if words.contains(t) { 4 } else { return None };
    }
    Some(s * 1000 + n.chars().count())
}

/// A sum with the usual order of operations. `None` if it is not one.
pub fn sum(q: &str) -> Option<String> {
    if q.len() > 100 || !q.chars().any(|c| "+-*/".contains(c)) || !q.chars().all(|c| "0123456789.+-*/() ".contains(c)) { return None; }
    struct P<'a>(&'a [u8], usize);
    impl P<'_> {
        fn peek(&self) -> u8 { *self.0.get(self.1).unwrap_or(&0) }
        fn atom(&mut self) -> Option<f64> {
            match self.peek() {
                b'(' => { self.1 += 1; let v = self.add()?; if self.peek() != b')' { return None; } self.1 += 1; Some(v) }
                b'-' => { self.1 += 1; Some(-self.atom()?) }
                _ => { let s = self.1; while matches!(self.peek(), b'0'..=b'9' | b'.') { self.1 += 1; } std::str::from_utf8(&self.0[s..self.1]).ok()?.parse().ok() }
            }
        }
        fn mul(&mut self) -> Option<f64> { let mut v = self.atom()?; loop { match self.peek() { b'*' => { self.1 += 1; v *= self.atom()? } b'/' => { self.1 += 1; v /= self.atom()? } _ => return Some(v) } } }
        fn add(&mut self) -> Option<f64> { let mut v = self.mul()?; loop { match self.peek() { b'+' => { self.1 += 1; v += self.mul()? } b'-' => { self.1 += 1; v -= self.mul()? } _ => return Some(v) } } }
    }
    let t: Vec<u8> = q.bytes().filter(|b| *b != b' ').collect();
    // A lone number, or a negative one, is not a question.
    if t[1..].iter().all(|b| !b"+-*/".contains(b)) { return None; }
    let mut p = P(&t, 0);
    let v = p.add()?;
    (p.1 == t.len() && v.is_finite()).then(|| { let s = format!("{v:.6}"); let s = s.trim_end_matches('0').trim_end_matches('.'); if s == "-0" { "0".into() } else { s.into() } })
}

/// `talking` means that the last thing said was to the cat, so the next one may be too.
pub fn hits(q: &str, apps: &[App], st: &serde_json::Map<String, Value>, talking: bool) -> Vec<Hit> {
    let low = q.trim().to_lowercase();
    let typed: Vec<&str> = low.split_whitespace().collect();
    if typed.is_empty() { return vec![]; }
    // "Set the volume to 30" and "open firefox" mean the same as without the small words. As they stand they are tried first.
    if ["open", "launch", "start", "run", "show", "set"].contains(&typed[0]) {
        let short: Vec<&str> = typed[1..].iter().copied().filter(|t| !["the", "my", "me", "to", "at", "please", "for"].contains(t)).collect();
        let found = |l: &[Hit]| l.iter().any(|h| !["web.search", ":ask"].contains(&&*h.act));
        if !short.is_empty() && short.len() < 4 && !short.contains(&typed[0]) && !found(&find(q, apps, st, talking)) { let l = find(&short.join(" "), apps, st, talking); if found(&l) { return l; } }
    }
    find(q, apps, st, talking)
}
fn find(q: &str, apps: &[App], st: &serde_json::Map<String, Value>, talking: bool) -> Vec<Hit> {
    let low = q.trim().to_lowercase();
    let typed: Vec<&str> = low.split_whitespace().collect();
    let num = low.split(|c: char| !c.is_ascii_digit()).find_map(|d| d.parse::<i64>().ok());
    let bare: Vec<&str> = typed.iter().map(|t| t.trim_matches(|c: char| c.is_ascii_digit() || c == '%')).filter(|t| !t.is_empty()).collect();
    let mut all: Vec<(usize, Hit)> = apps.iter().filter_map(|a| Some((score(&a.name, &a.words, &typed)?, Hit { icon: a.icon.clone(), ask: format!("Open {}?", a.name), done: "Opening it.".into(), act: "app.launch".into(), args: json!({ "id": a.id }), closes: true }))).collect();
    let mut add = |name: &str, words: &str, icon: &str, ask: String, done: &str, act: &str, args: Value, closes: bool| {
        if bare.is_empty() { return; }
        // Commands win over programs with an equally good name.
        if let Some(s) = score(name, words, &bare) { all.push((s.saturating_sub(12), Hit { icon: format!("@{icon}"), ask, done: done.into(), act: act.into(), args, closes })); }
    };
    let on = |a: &str, b: &str| st.get(a).and_then(|v| v[b].as_bool()).unwrap_or(false);
    match num { Some(n) => { let n = n.min(100); add("Volume", "sound audio level", "sound", format!("Set the volume to {n}?"), &format!("Done, volume is {n}."), "audio.set_volume", json!({ "level": n }), false) }
        None => add("Volume", "sound audio level", "sound", "Show the volume dial?".into(), "", ":vol", Value::Null, false) }
    let m = on("audio", "muted");
    add("Mute", "volume sound audio silence unmute", "mute", if m { "Turn the sound back on?" } else { "Mute the sound?" }.into(), if m { "Sound is back." } else { "Muted." }, "audio.set_mute", json!({ "on": !m }), false);
    if let Some(n) = num.filter(|n| (1..=100).contains(n)) { add("Workspace", "go switch desktop", "app", format!("Go to workspace {n}?"), "Going there.", "workspace.go", json!({ "number": n }), true); }
    if on("network", "wifi") { add("Wi-Fi networks", "wifi internet connect", "wifi", "Show Wi-Fi networks?".into(), "", ":wifi", Value::Null, false); }
    if on("bluetooth", "on") { add("Bluetooth devices", "headphones connect pair", "bt", "Show Bluetooth devices?".into(), "", ":bt", Value::Null, false); }
    add("Calendar", "date month week today", "cal", "Show the calendar?".into(), "", ":cal", Value::Null, false);
    if st.get("config").and_then(|c| crate::scene::colors(c["face"].as_str()?)).is_some() { let on = on("config", "avatar_theme"); add("Theme of the avatar", "theme avatar wallpaper colours colors scene", "cat", if on { "Take off the avatar's theme?" } else { "Put on the avatar's theme?" }.into(), "Done.", "theme.set_avatar", json!({ "on": !on }), false); }
    add("Avatar", "face cat look character dot eyes clock", "cat", "Change the avatar?".into(), "", ":face", Value::Null, false);
    add("Clipboard", "copied history paste", "clip", "Show what was copied?".into(), "", ":clips", Value::Null, false);
    if st.get("media").is_some_and(|v| !v.is_null()) { add("Media player", "music song seek", "play", "Show the player?".into(), "", ":media", Value::Null, false); }
    add("Messages", "notifications", "bell", "Show your messages?".into(), "", ":bell", Value::Null, false);
    if st.get("network").is_some_and(|v| !v.is_null()) { let w = on("network", "wifi"); add("Wi-Fi", "wifi network internet", "wifi", format!("Turn Wi-Fi {}?", if w { "off" } else { "on" }), if w { "Wi-Fi is off." } else { "Wi-Fi is on." }, "network.set_wifi", json!({ "on": !w }), false); }
    if st.get("bluetooth").is_some_and(|v| !v.is_null()) { let b = on("bluetooth", "on"); add("Bluetooth", "headphones", "bt", format!("Turn Bluetooth {}?", if b { "off" } else { "on" }), if b { "Bluetooth is off." } else { "Bluetooth is on." }, "bluetooth.set_power", json!({ "on": !b }), false); }
    if st.get("media").is_some_and(|v| !v.is_null()) {
        let p = on("media", "playing");
        add(if p { "Pause" } else { "Play" }, "music media song", if p { "pause" } else { "play" }, if p { "Pause the music?" } else { "Play the music?" }.into(), "Done.", "media.toggle", json!({}), false);
        add("Next track", "music media song skip", "next", "Skip to the next track?".into(), "Done.", "media.next", json!({}), false);
    }
    add("Screenshot", "capture picture snip", "snip", "Take a screenshot?".into(), "Choose an area.", "screen.capture", json!({}), true);
    let d = on("theme", "dark");
    add(if d { "Light mode" } else { "Dark mode" }, "theme colours colors", "moon", format!("Switch to {} mode?", if d { "light" } else { "dark" }), "Done.", "theme.set_dark", json!({ "on": !d }), false);
    add("Lock", "screen password", "lock", "Lock the screen?".into(), "Locking.", "system.lock", json!({}), true);
    add("Sleep", "suspend", "moon", "Put the computer to sleep?".into(), "Good night.", "system.sleep", json!({}), true);
    add("Log out", "exit quit session", "power", "Log out? Unsaved work will be lost.".into(), "Bye.", "system.log_out", json!({}), true);
    add("Restart", "reboot", "power", "Restart? Unsaved work will be lost.".into(), "Restarting.", "system.restart", json!({}), true);
    add("Shut down", "power off", "power", "Shut down? Unsaved work will be lost.".into(), "Bye.", "system.shut_down", json!({}), true);
    all.sort_by_key(|h| h.0);
    let mut out: Vec<Hit> = all.into_iter().map(|h| h.1).take(3).collect();
    if out.is_empty() { out.push(Hit { icon: "@search".into(), ask: format!("Search the web for “{}”?", q.trim()), done: "Looking it up.".into(), act: "web.search".into(), args: json!({ "query": q.trim() }), closes: true }); }
    if st.get("chat") == Some(&Value::Bool(true)) {
        let cat = st.get("config").and_then(|c| crate::cat::Kind::of(c["face"].as_str()?)).is_some();
        let ask = Hit { icon: if cat { "@cat" } else { "@app" }.into(), ask: if cat { "Ask the cat (Claude)?" } else { "Ask Claude?" }.into(), done: String::new(), act: ":ask".into(), args: Value::Null, closes: false };
        // What matches nothing is for the cat, and so is a question. Otherwise it is only offered.
        if out[0].act == "web.search" || q.trim_end().ends_with(['?', '？']) { out.insert(0, ask) } else if typed.len() > 1 || talking { out.push(ask) }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sums() {
        for (q, a) in [("12*8", "96"), ("2+3*4", "14"), ("(2+3)*4", "20"), ("1/3", "0.333333"), ("0.1+0.2", "0.3"), ("-2-3", "-5"), ("5--2", "7")] { assert_eq!(sum(q).as_deref(), Some(a), "{q}"); }
        for q in ["5", "-5", "1/0", "2+", "a+1", "(1+2", "1..2+3", "+", ")-(", "", "2(3)+1"] { assert_eq!(sum(q), None, "{q}"); }
    }
    #[test]
    fn finds_things() {
        let app = |n: &str, w: &str| App { id: n.to_lowercase(), name: n.into(), words: w.into(), ..Default::default() };
        let (apps, st) = (vec![app("Firefox", "web browser"), app("Files", "folder"), app("Volume Control", "")], Default::default());
        assert_eq!(hits("fire", &apps, &st, false)[0].args["id"], "firefox");
        assert_eq!(hits("browser", &apps, &st, false)[0].args["id"], "firefox");
        let more = vec![app("Shutter", ""), app("kitty", "terminal emulator")];
        assert_eq!(hits("ter", &more, &st, false)[0].args["id"], "kitty");
        assert_eq!(hits("volume 65", &apps, &st, false)[0].args["level"], 65);
        assert_eq!(hits("set the volume to 30", &apps, &st, false)[0].args["level"], 30);
        assert_eq!(hits("open firefox for me", &apps, &st, false)[0].args["id"], "firefox");
        assert_eq!((hits("set theory", &apps, &st, false)[0].act.as_str(), hits("open", &apps, &st, false).len()), ("web.search", 1));
        assert_eq!(hits("vol", &apps, &st, false)[0].act, ":vol");
        assert_eq!(hits("workspace 3", &apps, &st, false)[0].args["number"], 3);
        assert_eq!(hits("zzz é", &apps, &st, false)[0].act, "web.search");
        let st = serde_json::json!({ "chat": true, "config": { "face": "cat" } }).as_object().unwrap().clone();
        let acts = |q: &str, t: bool| hits(q, &apps, &st, t).iter().map(|h| h.act.clone()).collect::<Vec<_>>();
        assert_eq!(acts("why do cats purr", false), [":ask", "web.search"]);
        assert_eq!((acts("firefox", false).as_slice(), acts("firefox?", false)[0].as_str(), acts("firefox", true).last().unwrap().as_str()), (["app.launch".to_string()].as_slice(), ":ask", ":ask"));
        assert!(hits("  ", &apps, &st, false).is_empty());
    }
}
