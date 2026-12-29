//! The one config file: `~/.config/sui/config.json`. It is checked in full before any of it is used.
use crate::util::config_dir;
use serde_json::{json, Map, Value};

pub fn path() -> std::path::PathBuf { config_dir().join("config.json") }

/// The avatars of the dot, with the names people see.
pub const FACES: [(&str, &str); 7] = [("eyes", "Eyes"), ("cat", "Cat"), ("black_cat", "Black cat"), ("curled_cat", "Curled-up cat"), ("soft_cat", "Soft cat"), ("colon", "Big clock"), ("hands", "Clock hands")];

pub fn defaults() -> Value {
    json!({
        "face": "eyes",
        "font": "Google Sans Flex, Figtree, Noto Sans, Noto Sans CJK TC, Noto Sans TC, Microsoft JhengHei UI",
        "icon_theme": "",
        "dodge": true,
        "sleep_after": 40,
        "popups": true,
        "wallpaper": "",
        // The avatar brings its own wallpaper, colours and window edges, when it has them.
        "avatar_theme": false,
        // The tests keep the dot small, because their screens are empty.
        "wall_clock": std::env::var_os("SUI_SMALL").is_none(),
        "terminal": "kitty",
        "search": "https://duckduckgo.com/?q=",
        // Which Claude answers at the dot, through the Claude Code of the person. Empty switches that off.
        "chat": "claude-haiku-5-5",
        "colors": { "solid": "#1b1b1b", "raised": "#2c2926", "hover": "#45403b", "line": "#5c554d", "ink": "#f3e3cf",
                    "mute": "#b5a797", "accent": "#fac446", "on_accent": "#1b1b1b", "alert": "#ff8f70", "good": "#7fcf6b", "mine": "#5a3a2e" }
    })
}

pub fn color(s: &str) -> Option<(f64, f64, f64)> {
    let h = s.strip_prefix('#').filter(|h| h.len() == 6 && h.is_ascii())?;
    let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok().map(|v| v as f64 / 255.0);
    Some((c(0)?, c(2)?, c(4)?))
}

fn merge(base: &mut Map<String, Value>, user: &Map<String, Value>, at: &str) -> Result<(), String> {
    for (k, v) in user {
        let name = format!("{at}{k}");
        match base.get_mut(k) {
            None => return Err(format!("unknown setting \"{name}\"")),
            Some(Value::Object(b)) => merge(b, v.as_object().ok_or(format!("\"{name}\" must be a group of settings"))?, &format!("{name}."))?,
            Some(b) if std::mem::discriminant(b) == std::mem::discriminant(v) => *b = v.clone(),
            Some(b) => return Err(format!("\"{name}\" must look like {b}")),
        }
    }
    Ok(())
}

pub fn check(text: &str) -> Result<Value, String> {
    let user: Value = serde_json::from_str(text).map_err(|e| format!("not valid JSON: {e}"))?;
    let mut c = defaults();
    // The colours of the avatar replace ours. The person's own ones still win.
    if user["avatar_theme"] == true { for (k, v) in user["face"].as_str().and_then(crate::scene::colors).into_iter().flatten() { c["colors"][k] = json!(v); } }
    merge(c.as_object_mut().unwrap(), user.as_object().ok_or("must be a JSON object")?, "")?;
    if !FACES.iter().any(|f| c["face"] == f.0) { return Err(format!("\"face\" must be one of: {}", FACES.map(|f| f.0).join(", "))); }
    if !c["chat"].as_str().is_some_and(|m| !m.starts_with('-') && m.chars().all(|x| x.is_ascii_alphanumeric() || "-._[]:/@".contains(x))) { return Err("\"chat\" must be the name of a Claude model, or empty".into()); }
    if !c["sleep_after"].as_f64().is_some_and(|n| (5.0..=86400.0).contains(&n)) { return Err("\"sleep_after\" must be 5 to 86400 seconds".into()); }
    for (k, v) in c["colors"].as_object().unwrap() {
        if color(v.as_str().unwrap_or("")).is_none() { return Err(format!("\"colors.{k}\" must look like \"#fac446\"")); }
    }
    Ok(c)
}

/// A missing file means the defaults. A broken one is an error, and the caller keeps what it had.
pub fn load() -> Result<Value, String> {
    match std::fs::read_to_string(path()) {
        Ok(t) => check(&t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(defaults()),
        Err(e) => Err(e.to_string()),
    }
}

/// The text of the file with one setting changed. The person's other settings stay, and a broken file is left alone.
fn with(old: &str, key: &str, v: Value) -> Result<String, String> {
    let mut c: Value = serde_json::from_str(old).map_err(|e| format!("the config file is not valid JSON: {e}"))?;
    c.as_object_mut().ok_or("the config file must be a JSON object")?.insert(key.into(), v);
    let t = format!("{c:#}\n");
    check(&t).map(|_| t)
}
/// Changes one setting in the file. It is replaced in one step, so nobody ever reads half of it.
pub fn change(key: &str, v: Value) -> Result<(), String> {
    // A link, for example into a folder of dotfiles, stays a link.
    let p = std::fs::canonicalize(path()).unwrap_or_else(|_| path());
    let old = match std::fs::read_to_string(&p) { Ok(t) => t, Err(e) if e.kind() == std::io::ErrorKind::NotFound => "{}".into(), Err(e) => return Err(e.to_string()) };
    let (t, tmp) = (with(&old, key, v)?, p.with_extension("json.new"));
    if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    std::fs::write(&tmp, t).and_then(|_| std::fs::rename(&tmp, &p)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_before_use() {
        assert_eq!(check("{}").unwrap(), defaults());
        let c = check(r##"{"face":"soft_cat","avatar_theme":true,"colors":{"ink":"#ffffff"}}"##).unwrap();
        assert_eq!((&c["colors"]["accent"], &c["colors"]["ink"]), (&json!("#f6b1c3"), &json!("#ffffff")));
        assert_eq!(check(r#"{"face":"eyes","avatar_theme":true}"#).unwrap()["colors"], defaults()["colors"]);
        assert_eq!(check(r##"{"face":"colon","colors":{"accent":"#ff0000"}}"##).unwrap()["colors"]["accent"], "#ff0000");
        for bad in ["{", "[]", r#"{"fcae":"eyes"}"#, r#"{"face":"nose"}"#, r#"{"dodge":1}"#, r#"{"colors":{"ink":"red"}}"#, r#"{"colors":{"ink":"é1b1b"}}"#, r#"{"sleep_after":0}"#] {
            assert!(check(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn changes_only_one_setting() {
        let t = with(r#"{"dodge":false,"face":"eyes"}"#, "face", json!("cat")).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&t).unwrap(), json!({ "dodge": false, "face": "cat" }));
        assert!(with("{}", "face", json!("dog")).is_err() && with("{ oops", "face", json!("cat")).is_err());
    }
}
