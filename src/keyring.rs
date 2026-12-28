//! The questions of the keyring, which GNOME's `gcr-prompter` shows as a grey window. A program asks us over the session bus, and gets the
//! password back encrypted, as GNOME's own `gcr` library expects it. All the encryption is done by `libgcrypt`, which every keyring brings along.
//! It is loaded for a question and given back afterwards.
use crate::{bus::WAIT, daemon::{Link, Msg}, polkit::{Extra, Gate}};
use dbus::{arg::{PropMap, RefArg, Variant}, blocking::{stdintf::org_freedesktop_dbus::RequestNameReply, Connection}, channel::default_reply, Message};
use std::{collections::HashMap, ffi::{c_char, c_int, c_uint, c_void, CStr}, ptr::{null, null_mut}};

pub const NAME: &str = "org.gnome.keyring.SystemPrompter";
pub const PATH: &str = "/org/gnome/keyring/Prompter";
const PROMPTER: &str = "org.gnome.keyring.internal.Prompter";
const CALLBACK: &str = "org.gnome.keyring.internal.Prompter.Callback";
/// The group that both sides use for the key, number 5 of RFC 3526. Its base is 2.
const PRIME: &str = "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a637ed6b0bff5cb6f406b7edee386bfb5a899fa5ae9f24117c4b1fe649286651ece45b3dc2007cb8a163bf0598da48361c55d39a69163fa8fd24cf5f83655d23dca3ad961c62f356208552bb9ed529077096966d670c354e4abc9804f1746c08ca237327ffffffffffffffff";

type Mpi = *mut c_void;
#[repr(C)]
struct Piece { size: usize, off: usize, len: usize, data: *const c_void }
/// The few functions of libgcrypt that we need.
struct Crypt {
    lib: *mut c_void,
    scan: unsafe extern "C" fn(*mut Mpi, c_int, *const c_void, usize, *mut usize) -> c_uint,
    print: unsafe extern "C" fn(c_int, *mut u8, usize, *mut usize, Mpi) -> c_uint,
    new: unsafe extern "C" fn(c_uint) -> Mpi,
    free: unsafe extern "C" fn(Mpi),
    powm: unsafe extern "C" fn(Mpi, Mpi, Mpi, Mpi),
    hash: unsafe extern "C" fn(c_int, c_uint, *mut u8, *const Piece, c_int) -> c_uint,
    open: unsafe extern "C" fn(*mut *mut c_void, c_int, c_int, c_uint) -> c_uint,
    key: unsafe extern "C" fn(*mut c_void, *const u8, usize) -> c_uint,
    iv: unsafe extern "C" fn(*mut c_void, *const u8, usize) -> c_uint,
    encrypt: unsafe extern "C" fn(*mut c_void, *mut u8, usize, *const u8, usize) -> c_uint,
    close: unsafe extern "C" fn(*mut c_void),
}
const USG: c_int = 5;
impl Drop for Crypt { fn drop(&mut self) { unsafe { libc::dlclose(self.lib); } } }
impl Crypt {
    fn load() -> Option<Self> {
        unsafe {
            let lib = libc::dlopen(c"libgcrypt.so.20".as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
            if lib.is_null() { return None; }
            let get = |n: &CStr| { let p = libc::dlsym(lib, n.as_ptr()); if p.is_null() { None } else { Some(p) } };
            macro_rules! f { ($n:literal) => { match get($n) { Some(p) => std::mem::transmute(p), None => { libc::dlclose(lib); return None; } } } }
            let c = Crypt { lib, scan: f!(c"gcry_mpi_scan"), print: f!(c"gcry_mpi_print"), new: f!(c"gcry_mpi_new"), free: f!(c"gcry_mpi_release"), powm: f!(c"gcry_mpi_powm"), hash: f!(c"gcry_md_hash_buffers"),
                open: f!(c"gcry_cipher_open"), key: f!(c"gcry_cipher_setkey"), iv: f!(c"gcry_cipher_setiv"), encrypt: f!(c"gcry_cipher_encrypt"), close: f!(c"gcry_cipher_close") };
            // It has to be told that nobody else sets it up. The password is in our normal memory anyway, so its locked memory would not help.
            let version: unsafe extern "C" fn(*const c_char) -> *const c_char = std::mem::transmute(get(c"gcry_check_version")?);
            let control: unsafe extern "C" fn(c_int, ...) -> c_uint = std::mem::transmute(get(c"gcry_control")?);
            if version(null()).is_null() { return None; }
            control(37, 0); control(38, 0);
            Some(c)
        }
    }
    /// `base` to the power of `exp`, within the group. Always as long as the prime.
    fn power(&self, base: &[u8], exp: &[u8]) -> Option<Vec<u8>> {
        unsafe {
            let (mut n, mut out, mut len) = ([null_mut(); 3], vec![0u8; 192], 0);
            let ok = [base, exp, &prime()].iter().zip(&mut n).all(|(b, n)| (self.scan)(n, USG, b.as_ptr().cast(), b.len(), null_mut()) == 0);
            let r = (self.new)(1536);
            let ok = ok && { (self.powm)(r, n[0], n[1], n[2]); (self.print)(USG, out.as_mut_ptr(), 192, &mut len, r) == 0 };
            for m in n { (self.free)(m) }
            (self.free)(r);
            if !ok { return None; }
            out.truncate(len);
            let mut full = vec![0; 192 - len];
            full.extend(out);
            Some(full)
        }
    }
    fn hmac(&self, key: &[u8], text: &[u8]) -> Option<[u8; 32]> {
        let (p, mut out) = ([key, text].map(|b| Piece { size: 0, off: 0, len: b.len(), data: b.as_ptr().cast() }), [0; 32]);
        (unsafe { (self.hash)(8, 2, out.as_mut_ptr(), p.as_ptr(), 2) } == 0).then_some(out)
    }
    /// AES with 128 bits in CBC mode, filled up to whole blocks.
    fn lock(&self, key: &[u8], iv: &[u8], text: &[u8]) -> Option<Vec<u8>> {
        let mut t = text.to_vec();
        let n = 16 - t.len() % 16;
        t.resize(t.len() + n, n as u8);
        let (mut h, mut out) = (null_mut(), vec![0; t.len()]);
        unsafe {
            if (self.open)(&mut h, 7, 3, 0) != 0 { return None; }
            let ok = (self.key)(h, key.as_ptr(), 16) == 0 && (self.iv)(h, iv.as_ptr(), 16) == 0 && (self.encrypt)(h, out.as_mut_ptr(), out.len(), t.as_ptr(), t.len()) == 0;
            (self.close)(h);
            ok.then_some(out)
        }
    }
}
fn prime() -> Vec<u8> { (0..PRIME.len() / 2).map(|i| u8::from_str_radix(&PRIME[2 * i..2 * i + 2], 16).unwrap_or(0)).collect() }
fn random<const N: usize>() -> Option<[u8; N]> { let mut b = [0u8; N]; (unsafe { libc::getrandom(b.as_mut_ptr().cast(), N, 0) } == N as isize).then_some(b) }

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn base64(b: &[u8]) -> String {
    b.chunks(3).flat_map(|c| { let n = c.iter().fold(0u32, |a, b| a << 8 | *b as u32) << (8 * (3 - c.len())); (0..4).map(move |i| if i > c.len() { '=' } else { DIGITS[(n >> (18 - 6 * i) & 63) as usize] as char }) }).collect()
}
fn unbase64(s: &str) -> Option<Vec<u8>> {
    let (mut n, mut bits, mut o) = (0u32, 0, vec![]);
    for c in s.trim().trim_end_matches('=').bytes() { n = n << 6 | DIGITS.iter().position(|d| *d == c)? as u32; bits += 6; if bits >= 8 { bits -= 8; o.push((n >> bits) as u8); n &= (1 << bits) - 1; } }
    Some(o)
}

/// Our half of the key, and the finished key once the other half is there.
struct Exchange { secret: [u8; 192], public: Vec<u8>, key: Option<[u8; 16]> }
impl Exchange {
    fn new(c: &Crypt) -> Option<Self> { let mut secret = random::<192>()?; secret[0] &= 0x7f; Some(Exchange { public: c.power(&[2], &secret)?, secret, key: None }) }
    /// `old` is for programs with version 3 of GNOME's library: it leaves out the zeros at the start of the common number, where version 4 keeps them.
    fn hear(&mut self, c: &Crypt, text: &str, old: bool) -> Option<()> {
        if self.key.is_some() { return Some(()); }
        let peer = unbase64(text.lines().find_map(|l| l.trim().strip_prefix("public")?.trim_start().strip_prefix('='))?)?;
        // 0, 1 and the largest number would make a key that anybody can guess.
        let peer: Vec<u8> = peer.into_iter().skip_while(|b| *b == 0).collect();
        let mut top = prime(); top[191] -= 1;
        if peer.len() > 192 || peer.len() < 2 && peer.first().is_none_or(|b| *b < 2) || peer.len() == 192 && peer >= top { return None; }
        // HKDF with SHA-256, without salt.
        let common = c.power(&peer, &self.secret)?;
        let from = if old { common.iter().take_while(|b| **b == 0).count() } else { 0 };
        let first = c.hmac(&[0; 32], &common[from..])?;
        self.key = Some(c.hmac(&first, &[1])?[..16].try_into().ok()?);
        Some(())
    }
    fn say(&self, c: &Crypt, password: Option<&str>) -> Option<String> {
        let mut s = format!("[sx-aes-1]\npublic={}\n", base64(&self.public));
        if let Some(p) = password { let iv = random::<16>()?; s += &format!("secret={}\niv={}\n", base64(&c.lock(&self.key?, &iv, p.as_bytes())?), base64(&iv)); }
        Some(s)
    }
}

/// One program that has something to ask, maybe several times. `waits` is true while it waits for the person.
struct One { who: String, path: String, cookie: String, ex: Exchange, props: HashMap<String, String>, waits: bool }
#[derive(Default)]
pub struct Keys { pub on: bool, all: Vec<One>, count: u64 }

fn failed(m: &Message, t: &CStr) -> Option<Message> { Some(m.error(&"org.freedesktop.DBus.Error.Failed".into(), t)) }
impl Keys {
    /// From now on the bus sends such questions to us, instead of starting GNOME's window for them.
    pub fn register(&mut self, c: &Connection) { self.on = Crypt::load().is_some() && matches!(c.request_name(NAME, false, true, true), Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner)); }
    /// A program left the bus, and its questions with it.
    pub fn left(&mut self, name: &str, link: &Link) { self.all.retain(|o| { if o.who == name { link.send(Msg::GateGone(o.cookie.clone())); } o.who != name }); }
    fn ready(c: &Connection, o: &One, reply: &str, tick: Option<bool>, secret: String) {
        let mut p = PropMap::new();
        // The other side expects each value to be wrapped twice.
        let mut put = |k: &str, v: Box<dyn RefArg>| { p.insert(k.into(), Variant(Box::new(Variant(v)))); };
        if let Some(t) = tick { put("choice-chosen", Box::new(t)); }
        // Without this it believes that the new password is empty, and offers to keep everything unencrypted.
        if reply == "yes" && o.props.get("password-new").is_some_and(|v| v == "1") { put("password-strength", Box::new(1i32)); }
        if let Ok(m) = Message::new_method_call(&o.who[..], &o.path[..], CALLBACK, "PromptReady") { let _ = c.channel().send(m.append3(reply, p, secret)); }
    }
    pub fn call(&mut self, c: &Connection, m: Message, link: &Link) {
        let who = m.sender().map(|s| s.to_string()).unwrap_or_default();
        let r = if m.interface().is_some_and(|i| &*i == PROMPTER) {
            let path = m.read1::<dbus::Path>().map(|p| p.to_string()).unwrap_or_default();
            let at = self.all.iter().position(|o| o.who == who && o.path == path);
            match (m.member().as_deref(), at) {
                (Some("BeginPrompting"), None) if !path.is_empty() && self.all.len() < 20 => match Crypt::load().and_then(|k| { let ex = Exchange::new(&k)?; let s = ex.say(&k, None)?; Some((ex, s)) }) {
                    Some((ex, hello)) => {
                        self.count += 1;
                        let _ = c.channel().send(m.method_return());
                        self.all.push(One { who, path, cookie: format!("keyring {}", self.count), ex, props: HashMap::new(), waits: false });
                        if let Some(o) = self.all.last() { Self::ready(c, o, "", None, hello); }
                        None
                    }
                    None => failed(&m, c"no encryption here"),
                },
                (Some("PerformPrompt"), Some(i)) if !self.all[i].waits => match m.read4::<dbus::Path, String, PropMap, String>() {
                    Ok((_, kind, props, theirs)) if ["password", "confirm"].contains(&&kind[..]) => {
                        let o = &mut self.all[i];
                        for (k, v) in &props { o.props.insert(k.clone(), plain(&v.0)); }
                        let (program, old) = asker(c, &o.who);
                        if Crypt::load().and_then(|k| o.ex.hear(&k, &theirs, old)).is_none() { failed(&m, c"that is no key") } else {
                            o.waits = true;
                            link.send(Msg::Gate(gate(o, &kind, program)));
                            Some(m.method_return())
                        }
                    }
                    _ => failed(&m, c"that is no question"),
                },
                (Some("StopPrompting"), at) => {
                    if let Some(i) = at { let o = self.all.remove(i); link.send(Msg::GateGone(o.cookie)); if let Ok(m) = Message::new_method_call(&o.who[..], &o.path[..], CALLBACK, "PromptDone") { let _ = c.channel().send(m); } }
                    Some(m.method_return())
                }
                _ => failed(&m, c"not now"),
            }
        } else { default_reply(&m) };
        if let Some(r) = r { let _ = c.channel().send(r); }
    }
    /// The person has answered. `None` means no. A password that is wrong comes back as a new question.
    pub fn answer(&mut self, c: &Connection, cookie: &str, password: Option<&str>, tick: Option<bool>) {
        let Some(o) = self.all.iter_mut().find(|o| o.cookie == cookie && o.waits) else { return };
        o.waits = false;
        let confirm = password == Some("");
        let sent = Crypt::load().and_then(|k| o.ex.say(&k, password.filter(|_| !confirm)));
        // An answer that cannot be encrypted is a no.
        let yes = password.is_some() && sent.is_some();
        Self::ready(c, o, if yes { "yes" } else { "no" }, tick, sent.unwrap_or_default());
    }
}
/// Text as it is, and yes as "1".
fn plain(v: &dyn RefArg) -> String {
    let mut v: Box<dyn RefArg> = v.box_clone();
    while v.signature().starts_with('v') { match v.as_static_inner(0).map(|i| i.box_clone()) { Some(i) => v = i, None => break } }
    v.as_str().map(String::from).or(v.as_i64().map(|n| n.to_string())).unwrap_or_default()
}
/// The name of the program that asks, if it is not the keyring itself, and whether it uses version 3 of GNOME's library.
fn asker(c: &Connection, who: &str) -> (String, bool) {
    let pid: Result<(u32,), _> = c.with_proxy("org.freedesktop.DBus", "/", WAIT).method_call("org.freedesktop.DBus", "GetConnectionUnixProcessID", (who,));
    let read = |f: &str| pid.as_ref().ok().and_then(|p| std::fs::read(format!("/proc/{}/{f}", p.0)).ok()).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let name = read("comm").trim().to_string();
    // Another program with the name of the keyring can only leave out its own name.
    (if name.starts_with("gnome-keyring") { String::new() } else { name }, !read("maps").contains("/libgcr-4.so"))
}
fn gate(o: &One, kind: &str, program: String) -> Gate {
    let g = |k: &str| o.props.get(k).map(|s| s.trim().chars().take(400).collect::<String>()).unwrap_or_default();
    let label = |k: &str, or: &str| { let s = g(k).replace('_', ""); if s.is_empty() { or.into() } else { s } };
    let (title, about) = ([g("message"), g("title")].into_iter().find(|s| !s.is_empty()).unwrap_or("Keyring".into()), g("description"));
    let choice = g("choice-label");
    Gate { cookie: o.cookie.clone(), text: if about.is_empty() { title.clone() } else { about }, user: String::new(), other: false, program,
        extra: Some(Extra { title, note: g("warning"), choice: (!choice.is_empty()).then(|| (choice, g("choice-chosen") == "1")), fresh: g("password-new") == "1", confirm: kind == "confirm", yes: label("continue-label", "Continue"), no: label("cancel-label", "Cancel") }) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn letters() {
        for (a, b) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] { assert_eq!(base64(a.as_bytes()), b); assert_eq!(unbase64(b).unwrap(), a.as_bytes()); }
        assert!(unbase64("Zm9*").is_none());
    }
    #[test]
    fn both_sides_get_the_same_key() {
        let Some(c) = Crypt::load() else { return };
        // From RFC 4231, FIPS 197 and SP 800-38A, so that we do not only agree with ourselves.
        assert_eq!(c.hmac(b"Jefe", b"what do ya want for nothing?").unwrap()[..4], [0x5b, 0xdc, 0xc1, 0x46]);
        let h = |s: &str| (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect::<Vec<u8>>();
        assert_eq!(c.lock(&h("2b7e151628aed2a6abf7158809cf4f3c"), &h("000102030405060708090a0b0c0d0e0f"), &h("6bc1bee22e409f96e93d7e117393172a")).unwrap()[..16], h("7649abac8119b246cee98e9b12e9197d"));
        for _ in 0..20 {
            let (mut a, mut b) = (Exchange::new(&c).unwrap(), Exchange::new(&c).unwrap());
            let (x, y) = (a.say(&c, None).unwrap(), b.say(&c, None).unwrap());
            a.hear(&c, &y, true).unwrap(); b.hear(&c, &x, true).unwrap();
            assert_eq!(a.key, b.key);
        }
        for bad in ["", "public=", "public=AA==", "public=AQ==", "public=????"] { assert!(Exchange::new(&c).unwrap().hear(&c, bad, false).is_none(), "{bad}"); }
        let mut top = prime(); top[191] -= 1;
        assert!(Exchange::new(&c).unwrap().hear(&c, &format!("public={}", base64(&top)), false).is_none());
        assert!(Exchange::new(&c).unwrap().say(&c, Some("no key yet")).is_none());
    }
    /// Known numbers, worked out with Python's `pow` and `hmac` after the source of both versions of GNOME's library. The common number starts
    /// with a zero here, as it does once in 256 times, and only then the versions differ. Without that care the right password is refused.
    #[test]
    fn old_and_new_programs() {
        let Some(c) = Crypt::load() else { return };
        let hex = |b: &[u8]| b.iter().map(|b| format!("{b:02x}")).collect::<String>();
        for (old, want) in [(true, "e7af4c2062357e6e5267f0d7107489ff"), (false, "da1156bfb935e3eabfbebc627541449f")] {
            let mut secret = [0u8; 192]; secret[190..].copy_from_slice(&[4, 98]);
            let mut e = Exchange { public: vec![], secret, key: None };
            e.hear(&c, "[sx-aes-1]\npublic=PGz/A0C0kAOAVRTqMQFceYT8luhDEz0riFbCtxBTQhqTpyvy4tXmB76fKVxV5PErXfpnkMmy1k8ED9tQ9qUj1AE3Ptmm+4dQpUc1N39XMPDVc+q9FndNV+xSfE5+7E81DvF9qMqQOLyFTuH38zsZ2MXwmU1t8jnB0nf5lV0p2PiPIWXuxzAxldVbQ0cguPqotJUZrtkMR2u9DQuTGMOqAWvPrVmoNKZpGKfDnyCbr7WURXK3CXk69wKRi+Nfl/10\n", old).unwrap();
            assert_eq!(hex(&e.key.unwrap()), want);
        }
    }
}
