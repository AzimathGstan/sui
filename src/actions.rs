//! Every action sui can do, defined once. The dot, the command line and agents all read this list.
use serde_json::{json, Map, Value};

#[derive(Clone, Copy, PartialEq)]
pub enum Risk { Read, Change, Destructive }
use Risk::*;
#[derive(Clone, Copy)]
pub enum Kind { Num(f64, f64), Bool, Text, List }
use Kind::*;
pub struct Arg(pub &'static str, pub Kind, pub bool, pub &'static str);
pub struct Action { pub id: &'static str, pub title: &'static str, pub about: &'static str, pub args: &'static [Arg], pub risk: Risk }

const fn a(id: &'static str, title: &'static str, about: &'static str, args: &'static [Arg], risk: Risk) -> Action { Action { id, title, about, args, risk } }

pub const ACTIONS: &[Action] = &[
    a("audio.set_volume", "Set volume", "Set the volume of the current sound output, or of one program.", &[Arg("level", Num(0., 100.), true, "Percent"), Arg("app", Text, false, "From audio.apps in the state. Without it, everything")], Change),
    a("audio.change_volume", "Change volume", "Make it louder or quieter by some percent.", &[Arg("by", Num(-100., 100.), true, "Percent, negative for quieter"), Arg("app", Text, false, "From audio.apps in the state. Without it, everything")], Change),
    a("audio.set_mute", "Mute", "Mute or unmute. Without \"on\" it switches.", &[Arg("on", Bool, false, "true to mute"), Arg("app", Text, false, "From audio.apps in the state. Without it, everything")], Change),
    a("workspace.go", "Go to workspace", "Show a workspace. When each monitor has its own ten, 1 to 10 moves all monitors together.", &[Arg("number", Num(1., 100.), true, "Workspace number")], Change),
    a("window.focus", "Focus window", "Bring a window to the front.", &[Arg("address", Text, true, "From the windows state")], Change),
    a("window.close", "Close window", "Ask a window to close. Unsaved work may be lost.", &[Arg("address", Text, true, "From the windows state")], Destructive),
    a("app.list", "List programs", "Installed programs with their ids.", &[], Read),
    a("app.launch", "Open program", "Start an installed program.", &[Arg("id", Text, true, "From app.list")], Change),
    a("web.search", "Search the web", "Open a web search in the browser.", &[Arg("query", Text, true, "What to look for")], Change),
    a("media.toggle", "Play or pause", "Play or pause a player.", &[Arg("player", Text, false, "From media.list. Without it, the current one")], Change),
    a("media.next", "Next track", "Skip to the next track.", &[Arg("player", Text, false, "From media.list. Without it, the current one")], Change),
    a("media.previous", "Previous track", "Go back one track.", &[Arg("player", Text, false, "From media.list. Without it, the current one")], Change),
    a("media.seek", "Jump in track", "Move to a time in the current track.", &[Arg("position", Num(0., 1e6), true, "Seconds from the start"), Arg("player", Text, false, "From media.list. Without it, the current one")], Change),
    a("media.list", "List players", "Every media player with its track, position and length in seconds.", &[], Read),
    // What was copied may be a password, so an agent has to ask for it.
    a("clipboard.list", "Read clipboard history", "What was copied before, newest first.", &[], Destructive),
    a("clipboard.copy", "Copy again", "Put an entry of the history on the clipboard.", &[Arg("id", Num(0., 1e15), true, "From clipboard.list")], Change),
    a("clipboard.delete", "Forget copied entry", "Delete one entry of the history.", &[Arg("id", Num(0., 1e15), true, "From clipboard.list")], Destructive),
    a("network.set_wifi", "Switch Wi-Fi", "Turn Wi-Fi on or off.", &[Arg("on", Bool, true, "")], Destructive),
    a("network.list", "List Wi-Fi networks", "Wi-Fi networks in range. \"needs\" says what joining takes: nothing, a password, or a setup sui cannot do.", &[Arg("find", Bool, false, "true to scan again")], Read),
    a("network.connect", "Join Wi-Fi", "Join a Wi-Fi network and wait until it works.", &[Arg("name", Text, true, "From network.list"), Arg("password", Text, false, "Only for a network that is not saved")], Destructive),
    a("network.disconnect", "Leave Wi-Fi", "Disconnect from the Wi-Fi network.", &[], Destructive),
    a("bluetooth.list", "List Bluetooth devices", "Paired devices and new ones close by.", &[Arg("find", Bool, false, "true to look for new ones for a few seconds")], Read),
    a("bluetooth.connect", "Connect Bluetooth device", "Connect a device, and pair it first if it is new.", &[Arg("address", Text, true, "From bluetooth.list")], Destructive),
    a("bluetooth.disconnect", "Disconnect Bluetooth device", "Disconnect a device. It stays paired.", &[Arg("address", Text, true, "From bluetooth.list")], Destructive),
    a("bluetooth.set_power", "Switch Bluetooth", "Turn Bluetooth on or off.", &[Arg("on", Bool, true, "")], Destructive),
    a("notification.close", "Dismiss message", "Dismiss one message.", &[Arg("id", Num(1., 4294967295.), true, "")], Change),
    a("notification.clear", "Dismiss all messages", "Dismiss every message.", &[], Change),
    a("notification.act", "Answer message", "Press a button on a message.", &[Arg("id", Num(1., 4294967295.), true, ""), Arg("key", Text, true, "Button key")], Destructive),
    a("tray.activate", "Open tray program", "Click a tray icon.", &[Arg("item", Text, true, "From the tray state")], Change),
    a("tray.menu", "Read tray menu", "The menu of a tray icon.", &[Arg("item", Text, true, "From the tray state")], Read),
    a("tray.click", "Use tray menu", "Choose an entry in a tray menu.", &[Arg("item", Text, true, "From the tray state"), Arg("id", Num(0., 2147483647.), true, "Entry id")], Destructive),
    a("screen.capture", "Screenshot", "Choose an area and copy a picture of it.", &[], Change),
    a("theme.set_dark", "Dark mode", "Ask programs to use dark or light colours.", &[Arg("on", Bool, true, "")], Change),
    a("system.lock", "Lock", "Lock the screen, and wait until it is locked. Nothing but the password opens it again.", &[Arg("now", Bool, false, "Without sliding the windows away first")], Change),
    a("system.sleep", "Sleep", "Suspend the computer.", &[], Destructive),
    a("system.log_out", "Log out", "End the session. Unsaved work may be lost.", &[], Destructive),
    a("system.restart", "Restart", "Restart the computer. Unsaved work may be lost.", &[], Destructive),
    a("system.shut_down", "Shut down", "Turn the computer off. Unsaved work may be lost.", &[], Destructive),
    a("dot.toggle", "Open the dot", "Open or close the dot on the monitor in use.", &[], Change),
    a("dot.open", "Show at the dot", "Open one fan at the dot, or close it if it is open: wifi, bluetooth, messages, media, calendar, clipboard or volume.", &[Arg("what", Text, true, "Which fan")], Change),
    a("theme.set_avatar", "Theme of the avatar", "Let the avatar bring its own wallpaper, colours and window edges, if it has them. Only soft_cat has them so far. Kept in the config file.", &[Arg("on", Bool, true, "")], Change),
    a("dot.set_face", "Change the avatar", "Change how the dot looks: eyes, cat, black_cat, curled_cat, soft_cat, colon (a big clock) or hands (clock hands). Kept in the config file.", &[Arg("name", Text, true, "Which avatar")], Change),
    a("dot.close", "Close the dot", "Fold the dot away.", &[], Change),
    a("dot.pick", "Ask to choose", "Show a list at the dot and return what the person chose.", &[Arg("options", List, true, "Lines to choose from"), Arg("prompt", Text, false, "Question to show"), Arg("icons", List, false, "A program or icon for each line"), Arg("tick", Text, false, "A last line to tick or not; the answer has it as \"tick\""), Arg("firm", Bool, false, "true to take leaving the list as a no")], Change),
    a("dot.answer", "Answer the dot", "Answer an open question. Only for the person at the screen.", &[Arg("id", Num(1., 1e15), true, ""), Arg("choice", Num(-1., 1e6), true, "-1 to refuse"), Arg("tick", Bool, false, "Whether the last line is ticked")], Change),
];

/// Arguments as they may be shown or written down: without passwords.
pub fn shown(args: &Value) -> Value { let mut a = args.clone(); if let Some(p) = a.get_mut("password") { *p = json!("(hidden)"); } a }
pub fn find(id: &str) -> Option<&'static Action> { ACTIONS.iter().find(|a| a.id == id) }

impl Action {
    pub fn schema(&self) -> Value {
        let mut p = Map::new();
        for Arg(n, k, _, d) in self.args {
            let mut s = match k { Num(a, b) => json!({ "type": "number", "minimum": a, "maximum": b }), Bool => json!({ "type": "boolean" }), Text => json!({ "type": "string" }), List => json!({ "type": "array", "items": { "type": "string" } }) };
            if !d.is_empty() { s["description"] = json!(d); }
            p.insert(n.to_string(), s);
        }
        json!({ "type": "object", "properties": p, "required": self.args.iter().filter(|a| a.2).map(|a| a.0).collect::<Vec<_>>(), "additionalProperties": false })
    }
    pub fn describe(&self) -> Value {
        json!({ "id": self.id, "title": self.title, "description": self.about, "arguments": self.schema(), "read_only": self.risk == Read, "destructive": self.risk == Destructive })
    }
    pub fn check(&self, args: &Value) -> Result<(), String> {
        let empty = Map::new();
        let m = match args { Value::Null => &empty, Value::Object(m) => m, _ => return Err("arguments must be an object".into()) };
        for k in m.keys() { if !self.args.iter().any(|a| a.0 == k) { return Err(format!("{} has no argument \"{k}\"", self.id)); } }
        for Arg(n, k, need, _) in self.args {
            let Some(v) = m.get(*n) else { if *need { return Err(format!("{} needs \"{n}\"", self.id)) } else { continue } };
            match k {
                Num(a, b) if !v.as_f64().is_some_and(|x| x >= *a && x <= *b) => return Err(format!("\"{n}\" must be a number from {a} to {b}")),
                Bool if !v.is_boolean() => return Err(format!("\"{n}\" must be true or false")),
                Text if !v.is_string() => return Err(format!("\"{n}\" must be text")),
                List if !v.as_array().is_some_and(|l| !l.is_empty() && l.iter().all(Value::is_string)) => return Err(format!("\"{n}\" must be a list of text")),
                _ => {}
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arguments() {
        let v = find("audio.set_volume").unwrap();
        assert!(v.check(&json!({ "level": 40 })).is_ok());
        for bad in [json!({}), json!({ "level": 101 }), json!({ "level": "40" }), json!({ "level": 1, "x": 2 }), json!([1])] { assert!(v.check(&bad).is_err(), "{bad}"); }
        assert!(find("dot.toggle").unwrap().check(&Value::Null).is_ok());
        assert!(find("dot.pick").unwrap().check(&json!({ "options": [] })).is_err());
        assert_eq!(shown(&json!({ "name": "x", "password": "secret" })), json!({ "name": "x", "password": "(hidden)" }));
        let mut ids: Vec<_> = ACTIONS.iter().map(|a| a.id).collect(); ids.sort(); ids.dedup(); assert_eq!(ids.len(), ACTIONS.len());
    }
}
