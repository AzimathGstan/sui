//! Password prompts. A program asks polkit, polkit asks us, and polkit's own helper judges the password. We only carry it there.
use crate::{bus::WAIT, daemon::{Link, Msg}};
use dbus::{arg::{prop_cast, PropMap, RefArg, Variant}, blocking::{stdintf::org_freedesktop_dbus::Properties, Connection}, channel::default_reply, Message};
use std::{collections::HashMap, io::{BufRead, BufReader, Write}, os::{fd::OwnedFd, unix::net::UnixStream}, process::{Command, Stdio}, time::Duration};

pub const NAME: &str = "org.freedesktop.PolicyKit1";
const AGENT: &str = "org.freedesktop.PolicyKit1.AuthenticationAgent";
const PATH: &str = "/org/freedesktop/PolicyKit1/AuthenticationAgent";
const LOGIN: &str = "org.freedesktop.login1";
type Begin = (String, String, String, HashMap<String, String>, String, Vec<(String, PropMap)>);

/// One request for a password. `other` means that it is somebody else's password, usually root's.
#[derive(Clone)]
pub struct Gate { pub cookie: String, pub text: String, pub user: String, pub other: bool, pub program: String, pub extra: Option<Extra> }
/// What only the keyring asks: a box to tick, a new password, which has to be typed twice, or just yes or no.
#[derive(Clone)]
pub struct Extra { pub title: String, pub note: String, pub choice: Option<(String, bool)>, pub fresh: bool, pub confirm: bool, pub yes: String, pub no: String }
/// Requests that polkit still waits for, and whether polkit knows about us.
#[derive(Default)]
pub struct Agent { pub on: bool, open: Vec<(String, Message)> }

fn session(c: &Connection) -> Option<String> {
    let id = |p: dbus::Path| c.with_proxy(LOGIN, p, WAIT).get::<String>("org.freedesktop.login1.Session", "Id").ok();
    let mine: Result<(dbus::Path,), _> = c.with_proxy(LOGIN, "/org/freedesktop/login1", WAIT).method_call("org.freedesktop.login1.Manager", "GetSessionByPID", (std::process::id(),));
    mine.ok().and_then(|p| id(p.0)).or_else(|| std::env::var("XDG_SESSION_ID").ok())
        // Started as a service we belong to no session. Then it is the one on the screen.
        .or_else(|| c.with_proxy(LOGIN, format!("/org/freedesktop/login1/user/_{}", unsafe { libc::getuid() }), WAIT).get::<(String, dbus::Path)>("org.freedesktop.login1.User", "Display").ok().map(|d| d.0))
}
fn user(id: u32) -> Option<String> { unsafe { let p = libc::getpwuid(id); (!p.is_null()).then(|| std::ffi::CStr::from_ptr((*p).pw_name).to_string_lossy().into_owned()) } }

impl Agent {
    /// Offers to ask for passwords. Polkit takes one program for each session, so this fails while another one does it.
    pub fn register(&mut self, c: &Connection) {
        let mut who = PropMap::new();
        // For tests against the real polkit: answer for one process only and leave the session alone.
        let kind = if let Some(pid) = std::env::var("SUI_POLKIT_PROCESS").ok().and_then(|p| p.parse::<u32>().ok()) {
            let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
            let start: u64 = stat.rsplit(')').next().and_then(|s| s.split_whitespace().nth(19)?.parse().ok()).unwrap_or(0);
            who.insert("pid".into(), Variant(Box::new(pid) as Box<dyn RefArg>));
            who.insert("start-time".into(), Variant(Box::new(start)));
            "unix-process"
        } else {
            let Some(s) = session(c) else { return };
            who.insert("session-id".into(), Variant(Box::new(s)));
            "unix-session"
        };
        let lang = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty())).unwrap_or("C".into());
        let r: Result<(), _> = c.with_proxy(NAME, "/org/freedesktop/PolicyKit1/Authority", WAIT).method_call("org.freedesktop.PolicyKit1.Authority", "RegisterAuthenticationAgent", ((kind, who), lang, PATH));
        self.on = r.is_ok();
    }
    /// Polkit went away, and its questions with it.
    pub fn lost(&mut self, link: &Link) { self.on = false; for (k, _) in self.open.drain(..) { link.send(Msg::GateGone(k)); } }
    pub fn call(&mut self, c: &Connection, m: Message, link: &Link) {
        // Only polkit itself may make the dot ask for a password.
        let real = || c.with_proxy("org.freedesktop.DBus", "/", WAIT).method_call("org.freedesktop.DBus", "GetNameOwner", (NAME,)).is_ok_and(|r: (String,)| m.sender().is_some_and(|s| *s == *r.0));
        let mine = m.interface().is_some_and(|i| &*i == AGENT) && m.path().is_some_and(|p| &*p == PATH) && real();
        let r = match m.member().as_deref().filter(|_| mine) {
            Some("BeginAuthentication") => match m.read_all::<Begin>().ok().and_then(gate) {
                Some(g) => { self.open.push((g.cookie.clone(), m)); return link.send(Msg::Gate(g)); }
                None => Some(m.error(&"org.freedesktop.PolicyKit1.Error.Failed".into(), c"nobody here can answer that")),
            },
            Some("CancelAuthentication") => { let k = m.read1::<String>().unwrap_or_default(); self.done(c, &k, false); link.send(Msg::GateGone(k)); Some(m.method_return()) }
            _ => default_reply(&m),
        };
        if let Some(r) = r { let _ = c.channel().send(r); }
    }
    /// Tells polkit that we are finished. Whether the password was right it knows from its helper.
    pub fn done(&mut self, c: &Connection, cookie: &str, ok: bool) {
        let Some(i) = self.open.iter().position(|o| o.0 == cookie) else { return };
        let m = self.open.remove(i).1;
        let _ = c.channel().send(if ok { m.method_return() } else { m.error(&"org.freedesktop.PolicyKit1.Error.Cancelled".into(), c"the person said no") });
    }
}
fn gate((_, text, _, details, cookie, who): Begin) -> Option<Gate> {
    let me = unsafe { libc::getuid() };
    let ids: Vec<u32> = who.iter().filter(|w| w.0 == "unix-user").filter_map(|w| prop_cast::<u32>(&w.1, "uid").copied()).collect();
    let id = ids.iter().find(|i| **i == me).or(ids.first())?;
    let pid = details.get("polkit.subject-pid").or(details.get("polkit.caller-pid")).and_then(|p| p.parse::<u32>().ok());
    let program = pid.and_then(|p| std::fs::read_to_string(format!("/proc/{p}/comm")).ok()).unwrap_or_default().trim().to_string();
    Some(Gate { cookie, text: text.trim().chars().take(400).collect(), user: user(*id)?, other: *id != me, program, extra: None })
}

/// Asks polkit's helper whether the password is right. The helper is started now and not while the person is still typing: one that
/// is left waiting counts as a wrong password, and a few of those lock the account.
pub fn check(g: &Gate, password: &str) -> Result<(), String> {
    let e = |e: std::io::Error| format!("The password could not be checked: {e}.");
    let at = std::env::var("SUI_POLKIT_HELPER").unwrap_or("/run/polkit/agent-helper.socket".into());
    let mut child = None;
    let mut s = match UnixStream::connect(at) {
        Ok(mut s) => { s.write_all(format!("{}\n", g.user).as_bytes()).map_err(e)?; s }
        // Older versions have a program with special rights instead of a socket.
        Err(_) => {
            let (a, b) = UnixStream::pair().map_err(e)?;
            child = Some(Command::new("/usr/lib/polkit-1/polkit-agent-helper-1").arg(&g.user).stdin(OwnedFd::from(b.try_clone().map_err(e)?)).stdout(OwnedFd::from(b)).stderr(Stdio::null()).spawn().map_err(e)?);
            a
        }
    };
    let r = talk(&mut s, &g.cookie, password);
    drop(s);
    if let Some(mut c) = child { let _ = c.wait(); }
    r
}
fn talk(s: &mut UnixStream, cookie: &str, password: &str) -> Result<(), String> {
    let e = |e: std::io::Error| format!("The password could not be checked: {e}.");
    s.set_read_timeout(Some(Duration::from_secs(50))).map_err(e)?;
    s.write_all(format!("{cookie}\n").as_bytes()).map_err(e)?;
    let (mut said, mut given) = (String::new(), false);
    for l in BufReader::new(s.try_clone().map_err(e)?).lines() {
        let l = l.map_err(e)?;
        let (k, t) = l.split_once(' ').unwrap_or((&l, ""));
        match k {
            "PAM_PROMPT_ECHO_OFF" | "PAM_PROMPT_ECHO_ON" if given => return Err("This login asks for more than a password.".into()),
            "PAM_PROMPT_ECHO_OFF" | "PAM_PROMPT_ECHO_ON" => { given = true; s.write_all(format!("{password}\n").as_bytes()).map_err(e)?; }
            "PAM_ERROR_MSG" | "PAM_TEXT_INFO" => said = unescape(t),
            "SUCCESS" => return Ok(()),
            _ => break,
        }
    }
    Err(if said.is_empty() { "That password did not work.".into() } else { said })
}
/// The helper writes line ends and foreign letters as `\n` and `\303\251`.
fn unescape(s: &str) -> String {
    let (b, mut o, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() {
        if b[i] != b'\\' || i + 1 == b.len() { o.push(b[i]); i += 1; continue }
        let n = b[i + 1..].iter().take(3).take_while(|c| (b'0'..=b'7').contains(c)).count();
        if n > 0 { o.push(b[i + 1..=i + n].iter().fold(0u32, |a, c| a * 8 + (c - b'0') as u32) as u8); i += 1 + n; }
        else { o.push(match b[i + 1] { b'n' | b't' | b'r' => b' ', c => c }); i += 2; }
    }
    String::from_utf8_lossy(&o).trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Plays the helper: says these lines, and gives back what it was told.
    fn helper(lines: &'static [&'static str]) -> (Result<(), String>, Vec<String>) {
        let (mut a, b) = UnixStream::pair().unwrap();
        let t = std::thread::spawn(move || {
            let (mut w, mut r, mut got) = (b.try_clone().unwrap(), BufReader::new(b), vec![]);
            let mut hear = || { let mut l = String::new(); r.read_line(&mut l).unwrap(); got.push(l.trim_end().to_string()); };
            hear();
            for l in lines { let _ = writeln!(w, "{l}"); if l.starts_with("PAM_PROMPT") { hear(); } }
            drop(w); drop(r); got
        });
        let r = talk(&mut a, "cookie-1", "pass word");
        drop(a);
        (r, t.join().unwrap())
    }
    #[test]
    fn talks_to_the_helper() {
        let (r, got) = helper(&["PAM_PROMPT_ECHO_OFF Password: ", "SUCCESS"]);
        assert_eq!((r, got), (Ok(()), vec!["cookie-1".to_string(), "pass word".into()]));
        assert_eq!(helper(&["PAM_PROMPT_ECHO_OFF Password: ", "FAILURE"]).0, Err("That password did not work.".into()));
        assert_eq!(helper(&["PAM_TEXT_INFO The account is locked.\\n(9 minutes left)", "PAM_PROMPT_ECHO_OFF ", "FAILURE"]).0, Err("The account is locked. (9 minutes left)".into()));
        assert!(helper(&["PAM_PROMPT_ECHO_OFF Password: ", "PAM_PROMPT_ECHO_ON Code: "]).0.unwrap_err().contains("more than"));
        // A helper that dies must never look like a yes.
        assert!(helper(&[]).0.is_err() && helper(&["PAM_PROMPT_ECHO_OFF Password: "]).0.is_err());
        assert_eq!(unescape("caf\\303\\251 \\\"x\\\" a\\\\b"), "café \"x\" a\\b");
    }
}
