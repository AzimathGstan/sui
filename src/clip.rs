//! Clipboard history. `cliphist` keeps it, this only reads it and puts things back.
use serde_json::{json, Value};
use std::{io::Write, process::{Command, Stdio}};

fn entry(l: &str) -> Option<Value> {
    let (id, t) = l.split_once('\t')?;
    let id: u64 = id.parse().ok()?;
    // Pictures look like "[[ binary data 43 KiB png 239x474 ]]".
    let pic = t.strip_prefix("[[ binary data ").and_then(|t| t.strip_suffix(" ]]")).map(|t| t.split(' ').collect::<Vec<_>>()).filter(|w| w.len() == 4);
    Some(match pic { Some(w) => json!({ "id": id, "picture": true, "text": w[3].replace('x', " × "), "kind": w[2].to_uppercase(), "size": format!("{} {}", w[0], w[1]) }), None => json!({ "id": id, "picture": false, "text": t.trim() }) })
}
pub fn list() -> Result<Value, String> {
    let o = Command::new("cliphist").arg("list").stderr(Stdio::null()).output().map_err(|e| format!("cliphist: {e}"))?;
    Ok(json!(String::from_utf8_lossy(&o.stdout).lines().filter_map(entry).collect::<Vec<_>>()))
}
/// Goes through a file, so that a large picture never enters our memory, and an entry that is gone does not empty the clipboard.
pub fn copy(id: u64) -> Result<Value, String> {
    let sh = r#"f=$(mktemp -p "$XDG_RUNTIME_DIR") || exit 1; cliphist decode "$1" >"$f" && [ -s "$f" ] && wl-copy <"$f"; r=$?; rm -f "$f"; exit $r"#;
    let ok = Command::new("sh").args(["-c", sh, "sh", &id.to_string()]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    if ok { Ok(json!(true)) } else { Err("that entry is gone".into()) }
}
pub fn delete(id: u64) -> Result<Value, String> {
    let mut c = Command::new("cliphist").arg("delete").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| format!("cliphist: {e}"))?;
    if let Some(mut i) = c.stdin.take() { let _ = writeln!(i, "{id}\t"); }
    if c.wait().is_ok_and(|s| s.success()) { Ok(json!(true)) } else { Err("it could not be deleted".into()) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn entries() {
        let e = |l| super::entry(l).unwrap();
        assert_eq!(e("12\thello\tthere ")["text"], "hello\tthere");
        let p = e("7\t[[ binary data 43 KiB png 239x474 ]]");
        assert_eq!((&p["picture"], p["text"].as_str(), p["size"].as_str()), (&true.into(), Some("239 × 474"), Some("43 KiB")));
        assert_eq!(e("8\t[[ binary data ]]")["picture"], false);
        assert!(super::entry("no tab").is_none() && super::entry("x\ty").is_none());
    }
}
