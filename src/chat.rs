//! A question to the person's own Claude Code. It runs for one answer and ends, so sui needs no model, key or web library, and nothing
//! stays in memory. It has no tools: it cannot see the screen, read a file or do anything here. Nothing that is said gets written down.
use crate::{daemon::{Link, Msg}, util::{poll, runtime_dir}};
use serde_json::{json, Value};
use std::{io::{Read, Write}, os::fd::AsRawFd, path::PathBuf, process::{Child, ChildStdout, Command, Stdio}, sync::{Arc, Mutex}, time::{Duration, Instant}};

/// An answer on its way, with the token of the question. Letting go of it stops the program.
pub struct Chat(Arc<Mutex<Child>>, pub u64);
impl Drop for Chat { fn drop(&mut self) { let _ = self.0.lock().unwrap().kill(); } }

const LONGEST: usize = 600;
const PATIENCE: Duration = Duration::from_secs(60);

pub fn find() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/bin"));
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).chain(home).map(|d| d.join("claude")).find(|p| p.is_file())
}

/// Each avatar has a character of its own. It only colours the tone: what is true and short comes first.
fn nature(face: &str) -> &'static str {
    match face {
        "soft_cat" => "a small, plush, very soft cat, sleepy and cuddly. You purr and meow while you talk: weave one into every answer, sometimes two, as plain words and never as a description of what you do: a purr or a meow, by turns, stretched as you feel, like purrr or meooow, and more often in the middle or at the end than at the start. In Chinese they are 喵 and 呼嚕, in Japanese にゃ and ゴロゴロ, and so on. You love naps, warm spots and being talked to",
        "cat" => "a small, bright, curious cat, cheerful and playful, always a little excited about what the person says. A meow slips out only now and then",
        "black_cat" => "a small black cat, calm, dry and a bit mysterious. You use few words and a quiet, clever humour, and you never meow",
        "curled_cat" => "a small cat, curled up and half asleep. You answer in as few words as possible, one short sentence, sometimes with a yawn",
        "colon" => "the big digital clock of the desktop, precise and calm. You like exact facts and numbers, and speak clearly and to the point",
        "hands" => "an old clock with hands, patient, courteous and slightly old-fashioned in your words, like a kind watchmaker",
        _ => "a pair of friendly, attentive eyes. You are warm and plain-spoken, and you are no animal",
    }
}
/// Who answers, and how. Short, because it goes along with every question.
fn role(face: &str) -> String {
    let t = crate::ui::clock();
    let day = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"][t.tm_wday.rem_euclid(7) as usize];
    format!("You are {}. You live in a round dot at the edge of a person's screen. Answer what they type, in their language and in character, but above all correct and short: one or two plain sentences, at most 40 words. No Markdown, no lists, no emoji, and never any asterisks. You only talk: you cannot see the screen, open or change anything, or look things up online. Never bring that up yourself, never offer help or list what you or the computer can do, and do not end with a question or an offer. Only if they ask you to open a program or change a setting, say that you cannot, and that typing just its name here, without other words, does it. If you do not know something, say so. It is {day}, {:04}-{:02}-{:02}, {:02}:{:02}.",
        nature(face), t.tm_year + 1900, t.tm_mon + 1, t.tm_mday, t.tm_hour, t.tm_min)
}
/// The question, after the last few things that were said.
fn prompt(text: &str, past: &Value) -> String {
    let l: Vec<String> = past.as_array().into_iter().flatten().map(|p| format!("Person: {}\nYou: {}\n", p[0].as_str().unwrap_or(""), p[1].as_str().unwrap_or(""))).collect();
    if l.is_empty() { text.into() } else { format!("What was said before:\n{}\nNow the person says: {text}", l.join("")) }
}
/// One line of plain text. Emoji are left out, because the font for them is larger than all of sui.
fn plain(s: &str) -> String {
    let s: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).filter(|c| !matches!(*c as u32, 0x200d | 0x2600..=0x27bf | 0xfe0f | 0x1f000..=0x1faff | 0xe0000..=0xe007f)).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    // "*purr*" is Markdown to it, and "2 * 3" is not.
    let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    let l: Vec<char> = s.chars().collect();
    l.iter().enumerate().filter(|(i, c)| **c != '*' || l.get(i + 1) == Some(&' ') && (*i == 0 || l[i - 1] == ' ') || !edge(i.checked_sub(1).map(|k| l[k])) && !edge(l.get(i + 1).copied())).map(|x| x.1).collect()
}

pub fn start(link: &Link, token: u64, model: &str, face: &str, text: &str, past: &Value) -> Result<Chat, String> {
    let mut c = Command::new(find().ok_or("Claude Code is not installed")?);
    // The question goes in through a pipe: anybody on this computer can read the arguments of a program.
    c.args(["-p", "--safe-mode", "--strict-mcp-config", "--no-session-persistence", "--tools", "", "--effort", "low", "--model", model, "--system-prompt", &role(face), "--output-format", "stream-json", "--include-partial-messages", "--verbose"]);
    // sui may itself have been started from inside Claude Code. The new one must not take itself for a part of that.
    for (k, _) in std::env::vars_os() { let k = k.to_string_lossy(); if k == "CLAUDECODE" || k == "CLAUDE_PID" || k == "CLAUDE_EFFORT" || k.starts_with("CLAUDE_CODE_") && k != "CLAUDE_CODE_OAUTH_TOKEN" && !k.starts_with("CLAUDE_CODE_USE_") { c.env_remove(&*k); } }
    let mut p = c.current_dir(runtime_dir()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| format!("Claude Code: {e}"))?;
    let (mut i, o) = (p.stdin.take().unwrap(), p.stdout.take().unwrap());
    // Short enough to fit into the pipe at once.
    let sent = i.write_all(prompt(text, past).as_bytes());
    drop(i);
    let p = Arc::new(Mutex::new(p));
    let chat = Chat(p.clone(), token);
    sent.map_err(|e| format!("Claude Code: {e}"))?;
    let l = link.clone();
    std::thread::Builder::new().stack_size(256 * 1024).spawn(move || {
        let r = listen(o, |t| l.send(Msg::Said(token, t)));
        let mut p = p.lock().unwrap();
        let _ = (p.kill(), p.wait());
        l.send(Msg::Done(token, r.map(|t| json!(t))));
    }).map_err(|_| "too busy")?;
    Ok(chat)
}

/// Passes the text on while it grows, a few times a second, and returns all of it.
fn listen(mut o: ChildStdout, said: impl Fn(String)) -> Result<Value, String> {
    let (mut buf, mut b, mut all, mut shown, end) = (Vec::new(), [0u8; 4096], String::new(), None::<Instant>, Instant::now() + PATIENCE);
    loop {
        if !poll(&[o.as_raw_fd()], Some(end.saturating_duration_since(Instant::now())))[0] { if Instant::now() < end { continue } return Err("it took too long".into()); }
        match o.read(&mut b) { Ok(0) => break, Ok(n) => buf.extend_from_slice(&b[..n]), Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue, Err(_) => break }
        while let Some(n) = buf.iter().position(|c| *c == b'\n') {
            let v: Value = serde_json::from_slice(&buf.drain(..=n).collect::<Vec<_>>()).unwrap_or(Value::Null);
            if let Some(r) = heard(&v, &mut all) { return r; }
            if all.chars().count() > LONGEST { return Ok(json!(format!("{}…", plain(&all).chars().take(LONGEST).collect::<String>().trim_end()))); }
        }
        if shown.is_none_or(|t| t.elapsed() > Duration::from_millis(90)) && !plain(&all).is_empty() { said(plain(&all)); shown = Some(Instant::now()); }
    }
    Err("Claude Code stopped without an answer".into())
}
/// What one line of the program means. `Some` is the end.
fn heard(v: &Value, all: &mut String) -> Option<Result<Value, String>> {
    let (e, d) = (&v["event"], &v["event"]["delta"]);
    if v["type"] == "stream_event" && e["type"] == "content_block_delta" && d["type"] == "text_delta" { all.push_str(d["text"].as_str().unwrap_or("")); }
    if v["type"] != "result" { return None; }
    let t = plain(v["result"].as_str().unwrap_or(all));
    Some(if v["is_error"] == true || t.is_empty() {
        Err(if t.contains("/login") { "Claude Code is not signed in, so start claude in a terminal once".into() } else if t.is_empty() { "there was no answer".into() } else { t.trim_end_matches('.').chars().take(200).collect() })
    } else { Ok(json!(t)) })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_an_answer() {
        let mut all = String::new();
        let piece = |t: &str| json!({ "type": "stream_event", "event": { "type": "content_block_delta", "delta": { "type": "text_delta", "text": t } } });
        assert!(heard(&piece("Four "), &mut all).is_none() && heard(&piece("legs."), &mut all).is_none());
        assert!(heard(&json!({ "type": "stream_event", "event": { "type": "content_block_delta", "delta": { "type": "thinking_delta", "thinking": "hm" } } }), &mut all).is_none());
        assert_eq!(all, "Four legs.");
        assert_eq!((plain("*purr* so **soft**, meow*"), plain("2 * 3 is 2*3")), ("purr so soft, meow".into(), "2 * 3 is 2*3".into()));
        assert_eq!(heard(&json!({ "type": "result", "is_error": false, "result": "Four legs. \u{1f43e}\n" }), &mut all), Some(Ok(json!("Four legs."))));
        assert!(heard(&json!({ "type": "result", "is_error": true, "result": "Not logged in · Please run /login" }), &mut all).unwrap().unwrap_err().contains("not signed in"));
    }
    #[test]
    fn every_avatar_has_a_character() {
        let l: std::collections::HashSet<&str> = crate::config::FACES.iter().map(|f| nature(f.0)).collect();
        assert_eq!(l.len(), crate::config::FACES.len());
        assert!(crate::config::FACES.iter().all(|f| f.0.contains("cat") == nature(f.0).contains("cat")));
    }
    #[test]
    fn remembers_what_was_said() {
        assert_eq!(prompt("why?", &json!([])), "why?");
        assert_eq!(prompt("why?", &json!([["a", "b"]])), "What was said before:\nPerson: a\nYou: b\n\nNow the person says: why?");
    }
}
