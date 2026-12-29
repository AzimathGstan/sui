//! Wi-Fi through NetworkManager and Bluetooth through BlueZ: what is around, and joining it.
//! Joining can take half a minute, so it runs on a thread and a connection of its own.
use crate::bus::{connect, Objects, NM, WAIT};
use dbus::{arg::{prop_cast, PropMap, Variant}, blocking::{stdintf::org_freedesktop_dbus::{ObjectManager, Properties}, Connection}, channel::BusType, message::{MatchRule, MessageType}, Message, Path};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::{atomic::{AtomicU32, Ordering}, Arc}, time::{Duration, Instant}};

const ROOT: &str = "/org/freedesktop/NetworkManager";
const DEVICE: &str = "org.freedesktop.NetworkManager.Device";
const WIFI: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const POINT: &str = "org.freedesktop.NetworkManager.AccessPoint";
const PROFILE: &str = "org.freedesktop.NetworkManager.Settings.Connection";
const ACTIVE: &str = "org.freedesktop.NetworkManager.Connection.Active";
const BLUEZ: &str = "org.bluez";
const THING: &str = "org.bluez.Device1";
const RADIO: &str = "org.bluez.Adapter1";
const LONG: Duration = Duration::from_secs(20);
/// Errors that start with this mean: ask for the password again.
pub const PASSWORD: &str = "wrong password";

type Settings = HashMap<String, PropMap>;
fn say(e: dbus::Error) -> String { e.message().unwrap_or("it did not answer").trim_end_matches('.').to_string() }

struct Net { name: String, at: Path<'static>, strength: u8, needs: &'static str, active: bool, saved: Option<Path<'static>> }

/// What joining a network takes, from the flags its access point sends: nothing, a password, or more than sui can ask for.
fn needs(flags: u32, wpa: u32, rsn: u32) -> &'static str {
    let k = wpa | rsn;
    if k & 0x1800 != 0 || (flags & 1 == 0 && k == 0) { "" } else if k & 0x500 != 0 { "password" } else { "setup" }
}
fn nets(c: &Connection) -> Result<(Path<'static>, Vec<Net>), String> {
    let o: Objects = c.with_proxy(NM, "/org/freedesktop", WAIT).get_managed_objects().map_err(say)?;
    let (dev, d) = o.iter().find(|(_, i)| i.contains_key(WIFI)).ok_or("no Wi-Fi here")?;
    let here = prop_cast::<Path>(&d[WIFI], "ActiveAccessPoint").cloned();
    let mine = prop_cast::<Vec<Path>>(&d[WIFI], "AccessPoints");
    let saved: Vec<(Vec<u8>, Path)> = d.get(DEVICE).and_then(|d| prop_cast::<Vec<Path>>(d, "AvailableConnections")).into_iter().flatten().filter_map(|p| {
        let (s,): (Settings,) = c.with_proxy(NM, p, WAIT).method_call(PROFILE, "GetSettings", ()).ok()?;
        Some((prop_cast::<Vec<u8>>(s.get("802-11-wireless")?, "ssid")?.clone(), p.clone()))
    }).collect();
    let mut l: Vec<Net> = vec![];
    for (p, i) in &o {
        let Some(a) = i.get(POINT).filter(|_| mine.is_none_or(|m| m.contains(p))) else { continue };
        let Some(id) = prop_cast::<Vec<u8>>(a, "Ssid").filter(|s| s.iter().any(|b| *b != 0)) else { continue };
        let n = |k: &str| prop_cast::<u32>(a, k).copied().unwrap_or(0);
        let saved = saved.iter().find(|s| s.0 == *id).map(|s| s.1.clone());
        let new = Net { name: String::from_utf8_lossy(id).into_owned(), at: p.clone(), strength: prop_cast::<u8>(a, "Strength").copied().unwrap_or(0), active: here.as_ref() == Some(p),
            needs: if saved.is_some() { "" } else { needs(n("Flags"), n("WpaFlags"), n("RsnFlags")) }, saved };
        // Several access points with one name are one network. The one in use counts, otherwise the strongest.
        match l.iter_mut().find(|x| x.name == new.name) { Some(x) => if (new.active, new.strength) > (x.active, x.strength) { *x = new }, None => l.push(new) }
    }
    let rank = |n: &Net| (n.active, n.saved.is_some(), n.needs != "setup", n.strength);
    l.sort_by(|a, b| rank(b).cmp(&rank(a)).then(a.name.cmp(&b.name)));
    Ok((dev.clone(), l))
}
pub fn networks(c: &Connection, find: bool) -> Result<Value, String> {
    let (dev, l) = nets(c)?;
    // Refused if the last scan was only seconds ago, which is fine.
    if find { let _: Result<(), _> = c.with_proxy(NM, dev, WAIT).method_call(WIFI, "RequestScan", (PropMap::new(),)); }
    Ok(json!(l.iter().map(|n| json!({ "name": n.name, "strength": n.strength, "connected": n.active, "saved": n.saved.is_some(), "needs": n.needs })).collect::<Vec<_>>()))
}
pub fn leave(c: &Connection) -> Result<Value, String> {
    let (dev, _) = nets(c)?;
    c.with_proxy(NM, dev, WAIT).method_call::<(), _, _, _>(DEVICE, "Disconnect", ()).map_err(say)?;
    Ok(json!(true))
}

pub fn join(name: &str, password: Option<String>) -> Result<Value, String> {
    let c = connect(BusType::System).ok_or("no system bus")?;
    let (dev, l) = nets(&c)?;
    let n = l.into_iter().find(|n| n.name == name).ok_or("out of range")?;
    if n.active && password.is_none() { return Ok(json!(true)); }
    let password = password.filter(|p| !p.is_empty());
    match (n.needs, &password) {
        ("setup", _) => return Err("needs a login name".into()),
        ("password", None) => return Err(PASSWORD.into()),
        (_, Some(p)) if !(8..=64).contains(&p.len()) => return Err(format!("{PASSWORD}, it has at least 8 characters")),
        _ => {}
    }
    // The device says why it gave up, but only in passing.
    let why = Arc::new(AtomicU32::new(0));
    let (w, mut rule) = (why.clone(), MatchRule::new_signal(DEVICE, "StateChanged"));
    rule.path = Some(dev.clone());
    let _ = c.add_match(rule, move |(new, _, reason): (u32, u32, u32), _, _| { if new == 120 { w.store(reason, Ordering::Relaxed); } true });
    let nm = c.with_proxy(NM, ROOT, LONG);
    let secret = |p: &String| -> PropMap { [("psk".to_string(), Variant(Box::new(p.clone()) as _))].into() };
    let (mut made, asked, locked) = (None, password.is_some(), password.is_some() || n.saved.is_some());
    let on: Path = match n.saved {
        Some(s) => {
            if let Some(p) = &password {
                let (mut old,): (Settings,) = c.with_proxy(NM, &s, LONG).method_call(PROFILE, "GetSettings", ()).map_err(say)?;
                old.entry("802-11-wireless-security".into()).or_default().extend(secret(p));
                c.with_proxy(NM, &s, LONG).method_call::<(), _, _, _>(PROFILE, "Update", (old,)).map_err(say)?;
            }
            nm.method_call(NM, "ActivateConnection", (s, dev, n.at)).map(|r: (Path,)| r.0).map_err(say)?
        }
        None => {
            // NetworkManager fills in everything else from the access point.
            let new: Settings = password.iter().map(|p| ("802-11-wireless-security".to_string(), secret(p))).collect();
            let (profile, on): (Path, Path) = nm.method_call(NM, "AddAndActivateConnection", (new, dev, n.at)).map_err(say)?;
            made = Some(profile);
            on
        }
    };
    let end = Instant::now() + Duration::from_secs(50);
    let r = loop {
        let _ = c.process(Duration::from_millis(200));
        match c.with_proxy(NM, &on, WAIT).get::<u32>(ACTIVE, "State") {
            Ok(2) => return Ok(json!(true)),
            Ok(4) | Err(_) => break match why.load(Ordering::Relaxed) { 7..=11 if locked => PASSWORD, 0 if asked => PASSWORD, 5 => "the network gave no address", 53 => "out of range", _ => "it did not work" },
            _ if Instant::now() > end => break "it took too long",
            _ => {}
        }
    };
    // A network that never worked should not stay behind among the saved ones.
    if let Some(p) = made { let _: Result<(), _> = c.with_proxy(NM, p, LONG).method_call(PROFILE, "Delete", ()); }
    Err(r.into())
}

fn things(c: &Connection) -> Result<(Vec<(Path<'static>, bool)>, Vec<(Path<'static>, Value)>), String> {
    let o: Objects = c.with_proxy(BLUEZ, "/", WAIT).get_managed_objects().map_err(|_| "no Bluetooth here")?;
    let radios: Vec<_> = o.iter().filter_map(|(p, i)| Some((p.clone(), *prop_cast::<bool>(i.get(RADIO)?, "Powered")?))).collect();
    if radios.is_empty() { return Err("no Bluetooth here".into()); }
    let mut l: Vec<_> = o.iter().filter_map(|(p, i)| {
        let d = i.get(THING)?;
        let (s, b) = (|k: &str| prop_cast::<String>(d, k).cloned().unwrap_or_default(), |k: &str| prop_cast::<bool>(d, k) == Some(&true));
        let near = prop_cast::<i16>(d, "RSSI").copied();
        // Strangers without a name are mostly beacons and passing phones.
        if !b("Paired") && !b("Connected") && (near.is_none() || s("Name").is_empty()) { return None; }
        let battery = i.get("org.bluez.Battery1").and_then(|b| prop_cast::<u8>(b, "Percentage"));
        Some(((b("Connected"), b("Paired"), near.unwrap_or(-200)), p.clone(), json!({ "address": s("Address"), "name": s("Alias"), "kind": s("Icon"), "connected": b("Connected"), "paired": b("Paired"), "battery": battery })))
    }).collect();
    l.sort_by(|a, b| b.0.cmp(&a.0));
    Ok((radios, l.into_iter().map(|x| (x.1, x.2)).collect()))
}
pub fn devices(c: &Connection) -> Result<Value, String> { Ok(json!(things(c)?.1.into_iter().map(|x| x.1).collect::<Vec<_>>())) }
/// One device that `pair` would find, by its address.
pub fn device(address: &str) -> Result<Value, String> { devices(&connect(BusType::System).ok_or("no system bus")?)?.as_array().and_then(|l| l.iter().find(|d| d["address"].as_str().is_some_and(|a| a.eq_ignore_ascii_case(address))).cloned()).ok_or("out of range".into()) }
/// Looking around keeps the radio busy, so whoever starts this must also stop it.
pub fn search(c: &Connection, on: bool) {
    let Ok((radios, _)) = things(c) else { return };
    for (r, _) in radios.into_iter().filter(|r| r.1) { let _: Result<(), _> = c.with_proxy(BLUEZ, r, WAIT).method_call(RADIO, if on { "StartDiscovery" } else { "StopDiscovery" }, ()); }
}

/// Waits for one answer. Meanwhile it stands in for a person who agrees to the pairing they just asked for.
fn wait(c: &Connection, m: Message, secs: u64) -> Result<(), String> {
    let id = c.channel().send(m).map_err(|_| "no system bus")?;
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end {
        let Ok(Some(mut m)) = c.channel().blocking_pop_message(Duration::from_millis(500)) else { continue };
        if m.get_reply_serial() == Some(id) { return m.as_result().map(|_| ()).map_err(say); }
        if m.msg_type() == MessageType::MethodCall && m.interface().is_some_and(|i| &*i == "org.bluez.Agent1") {
            let r = m.method_return();
            let _ = c.channel().send(if m.member().is_some_and(|k| &*k == "RequestPinCode") { r.append1("0000") } else { r });
        }
    }
    Err("no answer".into())
}
pub fn pair(address: &str, on: bool) -> Result<Value, String> {
    let c = connect(BusType::System).ok_or("no system bus")?;
    let (p, d) = things(&c)?.1.into_iter().find(|x| x.1["address"].as_str().is_some_and(|a| a.eq_ignore_ascii_case(address))).ok_or("out of range")?;
    let call = |m: &str| Message::new_method_call(BLUEZ, &p, THING, m);
    if !on { return wait(&c, call("Disconnect")?, 10).map(|_| json!(true)); }
    let kind = |e: String| if ["timeout", "down", "Timeout", "unreachable", "no answer"].iter().any(|k| e.contains(k)) { "no answer, is it on?".to_string() } else if e.contains("uthenticat") { "it refused".into() } else { e };
    if d["paired"] != true {
        let (agent, boss) = (Path::from("/sui/agent"), c.with_proxy(BLUEZ, "/org/bluez", WAIT));
        let _: Result<(), _> = boss.method_call("org.bluez.AgentManager1", "RegisterAgent", (agent, "NoInputNoOutput"));
        wait(&c, call("Pair")?, 45).map_err(kind)?;
        let _ = c.with_proxy(BLUEZ, &p, WAIT).set(THING, "Trusted", true);
    }
    wait(&c, call("Connect")?, 30).map_err(kind).map(|_| json!(true))
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_a_network_needs() {
        use super::needs;
        // Open, WPA2 password, WPA3 password, both, company login, encrypted without a password, old WEP.
        assert_eq!([needs(0, 0, 0), needs(1, 0, 0x188), needs(1, 0, 0x488), needs(1, 0, 0x588), needs(1, 0, 0x288), needs(0, 0, 0x888), needs(1, 0, 0)], ["", "password", "password", "password", "setup", "", "setup"]);
    }
}
