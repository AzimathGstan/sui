//! The password of the lock screen. The check runs in a short-lived process of its own: it takes a second or two, and the modules it loads
//! would otherwise stay in the memory of sui.
use crate::util::*;
use std::{ffi::{c_char, c_int, c_void, CStr, CString}, io::{Read, Write}, path::Path, process::{Command, Stdio}};

/// Asks the system whether this is the password of the person who is logged in. Each call is one try: a few wrong ones block the account for a while.
pub fn check(password: &str) -> Result<(), String> {
    let e = |e: std::io::Error| format!("The password could not be checked: {e}.");
    let mut c = match std::env::var_os("SUI_LOCK_HELPER") { Some(h) => Command::new(h), None => { let mut c = Command::new(exe().map_err(e)?); c.arg("check-password"); c } };
    let mut c = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(e)?;
    // The pipe closes here, and that is the end of the password.
    c.stdin.take().unwrap().write_all(password.as_bytes()).map_err(e)?;
    let o = c.wait_with_output().map_err(e)?;
    if o.status.success() { return Ok(()); }
    let said = String::from_utf8_lossy(&o.stdout).split_whitespace().collect::<Vec<_>>().join(" ");
    Err(if said.is_empty() { "That password did not work.".into() } else { said })
}

#[repr(C)] struct Message { style: c_int, text: *const c_char }
#[repr(C)] struct Response { text: *mut c_char, code: c_int }
#[repr(C)] struct Talk { f: extern "C" fn(c_int, *mut *const Message, *mut *mut Response, *mut c_void) -> c_int, data: *mut c_void }
struct Known { password: CString, said: Vec<String> }
/// Every hidden question is answered with the password. What the system has to say, for example that the account is blocked, is kept.
extern "C" fn talk(n: c_int, ask: *mut *const Message, answer: *mut *mut Response, data: *mut c_void) -> c_int {
    unsafe {
        let k = &mut *data.cast::<Known>();
        // Freed by PAM.
        let r = libc::calloc(n.max(1) as usize, std::mem::size_of::<Response>()).cast::<Response>();
        if r.is_null() { return 5; }
        for i in 0..n.max(0) as usize {
            let m = &**ask.add(i);
            match m.style { 1 => (*r.add(i)).text = libc::strdup(k.password.as_ptr()), 3 | 4 if !m.text.is_null() => k.said.push(CStr::from_ptr(m.text).to_string_lossy().into_owned()), _ => {} }
        }
        *answer = r;
    }
    0
}
/// The short-lived process: reads the password and says with its exit code whether it was right. PAM is only loaded here.
pub fn helper() -> i32 {
    let mut p = String::new();
    if std::io::stdin().read_to_string(&mut p).is_err() || p.is_empty() { return 1; }
    let Ok(password) = CString::new(p) else { return 1 };
    let service = ["sui", "hyprlock", "swaylock"].into_iter().find(|s| Path::new("/etc/pam.d").join(s).exists()).unwrap_or("login");
    unsafe {
        libc::prctl(libc::PR_SET_DUMPABLE, 0);
        let (lib, who) = (libc::dlopen(c"libpam.so.0".as_ptr(), libc::RTLD_NOW), libc::getpwuid(libc::getuid()));
        if lib.is_null() || who.is_null() { println!("The password could not be checked: no PAM, or no such user."); return 2; }
        let get = |n: &CStr| libc::dlsym(lib, n.as_ptr());
        let (start, auth, end) = (get(c"pam_start"), get(c"pam_authenticate"), get(c"pam_end"));
        if start.is_null() || auth.is_null() || end.is_null() { println!("The password could not be checked: PAM is incomplete."); return 2; }
        let start: extern "C" fn(*const c_char, *const c_char, *const Talk, *mut *mut c_void) -> c_int = std::mem::transmute(start);
        let (auth, end): (extern "C" fn(*mut c_void, c_int) -> c_int, extern "C" fn(*mut c_void, c_int) -> c_int) = (std::mem::transmute(auth), std::mem::transmute(end));
        let mut known = Known { password, said: vec![] };
        let (t, mut h, service) = (Talk { f: talk, data: (&raw mut known).cast() }, std::ptr::null_mut(), CString::new(service).unwrap());
        if start(service.as_ptr(), (*who).pw_name, &t, &mut h) != 0 { println!("The password could not be checked: PAM did not start."); return 2; }
        let r = auth(h, 0);
        end(h, r);
        if r != 0 { println!("{}", known.said.join(" ")); }
        (r != 0) as i32
    }
}
