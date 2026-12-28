//! Volume, and which programs listen to a microphone, through the PulseAudio interface that PipeWire also offers. Runs in its own thread and only wakes for events.
use crate::{daemon::{Link, Msg}, util::Wake};
use libpulse_binding::{callbacks::ListResult, context::{subscribe::{Facility, InterestMaskSet}, Context, FlagSet, State},
    mainloop::{api::Mainloop as _, events::io::FlagSet as Io, standard::{IterateResult, Mainloop}}, volume::{ChannelVolumes, Volume}};
use serde_json::json;
use std::{cell::RefCell, rc::Rc, sync::mpsc::Receiver, time::Duration};

pub enum What { Set(f64), Change(f64), Mute(Option<bool>) }
/// Without `app` it is about the sound output, so about everything.
pub struct Cmd { pub token: u64, pub app: Option<String>, pub what: What }
#[derive(Default)]
struct Sink { index: u32, name: String, about: String, vol: ChannelVolumes, muted: bool, found: bool }
/// A program that plays sound, or has paused. It may do so through several streams, and they are changed together.
struct App { id: String, name: String, muted: bool, parts: Vec<(u32, ChannelVolumes)> }
impl App { fn level(&self) -> f64 { self.parts.iter().map(|p| percent(&p.1)).fold(0.0, f64::max) } }

const NORMAL: f64 = Volume::NORMAL.0 as f64;
fn percent(v: &ChannelVolumes) -> f64 { (v.avg().0 as f64 / NORMAL * 100.0).round() }

pub fn run(link: Link, cmds: Receiver<Cmd>, wake: Wake) {
    let cmds = Rc::new(cmds);
    loop {
        session(&link, &cmds, &wake);
        link.send(Msg::Set("audio", json!(null)));
        link.send(Msg::Set("microphone", json!([])));
        // The sound server went away. Answer anything that was waiting, then try again.
        while let Ok(c) = cmds.try_recv() { link.send(Msg::Done(c.token, Err("no sound server".into()))); }
        std::thread::sleep(Duration::from_secs(2));
    }
}

/// Tells which programs can hear something right now: not those that are paused, muted, or only record what the computer plays.
fn listeners(ctx: &Context, link: &Link, only: Option<String>) {
    let (open, by) = (Rc::new(RefCell::new(vec![])), RefCell::new(vec![]));
    let o = open.clone();
    // The answers come in the order of the questions, so the sources are known when the programs arrive.
    ctx.introspect().get_source_info_list(move |r| if let ListResult::Item(s) = r {
        if !s.mute && only.as_ref().map_or(s.monitor_of_sink.is_none(), |n| s.name.as_deref() == Some(n)) { o.borrow_mut().push(s.index); }
    });
    let l = link.clone();
    ctx.introspect().get_source_output_info_list(move |r| match r {
        ListResult::Item(p) => {
            let get = |k: &str| p.proplist.get_str(k).filter(|v| !v.is_empty());
            // A volume meter only looks at how loud it is.
            let meter = p.resample_method.as_deref() == Some("peaks") || get("stream.monitor").as_deref() == Some("true");
            if !p.corked && !p.mute && !meter && open.borrow().contains(&p.source) { by.borrow_mut().push(get("application.process.binary").or_else(|| get("application.name")).or_else(|| get("node.name")).unwrap_or_else(|| "unknown".into())); }
        }
        ListResult::End => { let mut v = by.take(); v.sort(); v.dedup(); l.send(Msg::Set("microphone", json!(v))); }
        ListResult::Error => {}
    });
}

fn done_none(link: &Link, token: u64, id: &str) { link.send(Msg::Done(token, Err(format!("no program called \"{id}\" plays sound")))) }
fn tell(link: &Link, s: &Sink, apps: &[App]) {
    if !s.found { return; }
    let l: Vec<_> = apps.iter().map(|a| json!({ "app": a.id, "name": a.name, "level": a.level() as i64, "muted": a.muted })).collect();
    link.send(Msg::Set("audio", json!({ "level": percent(&s.vol) as i64, "muted": s.muted, "device": s.about, "apps": l })));
}
/// Reads which programs play sound. With `only`, just those on our own output, for the tests.
fn players(ctx: &Context, link: &Link, sink: &Rc<RefCell<Sink>>, apps: &Rc<RefCell<Vec<App>>>, only: bool) {
    let (mut new, link, sink, apps) = (Vec::<App>::new(), link.clone(), sink.clone(), apps.clone());
    ctx.introspect().get_sink_input_info_list(move |r| match r {
        ListResult::Item(p) => {
            let get = |k: &str| p.proplist.get_str(k).filter(|v| !v.is_empty());
            // Short sounds of the desktop come and go too fast to be turned down by hand.
            if !p.has_volume || !p.volume_writable || get("media.role").as_deref() == Some("event") || only && p.sink != sink.borrow().index { return; }
            let Some(name) = get("application.name").or_else(|| get("application.process.binary")).or_else(|| get("node.name")) else { return };
            // Many programs run inside these, so there the name says more.
            let id = get("application.process.binary").filter(|b| !b.contains("wine") && !b.starts_with("python")).unwrap_or_else(|| name.clone());
            match new.iter_mut().find(|a| a.id == id) {
                Some(a) => { a.muted &= p.mute; a.parts.push((p.index, p.volume)); }
                None => new.push(App { id, name, muted: p.mute, parts: vec![(p.index, p.volume)] }),
            }
        }
        ListResult::End => { new.sort_by_key(|a| a.id.to_lowercase()); *apps.borrow_mut() = std::mem::take(&mut new); tell(&link, &sink.borrow(), &apps.borrow()); }
        ListResult::Error => {}
    });
}

fn session(link: &Link, cmds: &Rc<Receiver<Cmd>>, wake: &Wake) -> Option<()> {
    let mut ml = Mainloop::new()?;
    let ctx = Rc::new(RefCell::new(Context::new(&ml, "sui")?));
    ctx.borrow_mut().connect(None, FlagSet::NOAUTOSPAWN, None).ok()?;
    loop {
        if !matches!(ml.iterate(true), IterateResult::Success(_)) { return None; }
        match ctx.borrow().get_state() { State::Ready => break, State::Failed | State::Terminated => return None, _ => {} }
    }
    let (sink, apps) = (Rc::new(RefCell::new(Sink::default())), Rc::new(RefCell::new(Vec::<App>::new())));
    // Set by events, handled after the callback returns, because the context is borrowed while a callback runs.
    let (stale, heard, played) = (Rc::new(RefCell::new(true)), Rc::new(RefCell::new(true)), Rc::new(RefCell::new(true)));
    {
        let (s, h, p) = (stale.clone(), heard.clone(), played.clone());
        ctx.borrow_mut().set_subscribe_callback(Some(Box::new(move |f, _, _| match f { Some(Facility::Sink | Facility::Server) => *s.borrow_mut() = true, Some(Facility::Source | Facility::SourceOutput) => *h.borrow_mut() = true, Some(Facility::SinkInput) => *p.borrow_mut() = true, _ => {} })));
        ctx.borrow_mut().subscribe(InterestMaskSet::SINK | InterestMaskSet::SINK_INPUT | InterestMaskSet::SERVER | InterestMaskSet::SOURCE | InterestMaskSet::SOURCE_OUTPUT, |_| {});
    }
    let w = wake.clone();
    let _io = ml.new_io_event(wake.fd(), Io::INPUT, Box::new(move |_, _, _| w.drain()))?;
    let fixed = std::env::var("SUI_SINK").ok();
    loop {
        if std::mem::take(&mut *stale.borrow_mut()) {
            let (s2, a2, l2, c2) = (sink.clone(), apps.clone(), link.clone(), ctx.clone());
            let read = move |name: String| {
                let (s3, a3, l3) = (s2.clone(), a2.clone(), l2.clone());
                c2.borrow().introspect().get_sink_info_by_name(&name, move |r| if let ListResult::Item(i) = r {
                    let mut s = s3.borrow_mut();
                    *s = Sink { index: i.index, about: i.description.as_deref().unwrap_or("").into(), name: i.name.as_deref().unwrap_or("").into(), vol: i.volume, muted: i.mute, found: true };
                    tell(&l3, &s, &a3.borrow());
                });
            };
            match &fixed {
                Some(n) => read(n.clone()),
                // "@DEFAULT_SINK@" would work too, but the real name is needed to set the volume.
                None => read("@DEFAULT_SINK@".into()),
            }
        }
        if std::mem::take(&mut *played.borrow_mut()) { players(&ctx.borrow(), link, &sink, &apps, fixed.is_some()); }
        // A test has its own output, and what records from that one stands in for a microphone.
        if std::mem::take(&mut *heard.borrow_mut()) { listeners(&ctx.borrow(), link, fixed.as_ref().map(|n| format!("{n}.monitor"))); }
        while let Ok(c) = cmds.try_recv() {
            let mut s = sink.borrow_mut();
            let (token, c) = (c.token, (c.app, c.what));
            if !s.found { link.send(Msg::Done(token, Err("no sound output".into()))); continue }
            let l = link.clone();
            let mut intro = ctx.borrow().introspect();
            let done = move |ok, v| l.send(Msg::Done(token, if ok { Ok(v) } else { Err("the sound server refused".into()) }));
            if let Some(id) = c.0 {
                let mut apps = apps.borrow_mut();
                let Some(a) = apps.iter_mut().find(|a| a.id == id) else { done_none(link, token, &id); continue };
                let level = match c.1 { What::Set(n) => n, What::Change(n) => a.level() + n, What::Mute(on) => {
                    a.muted = on.unwrap_or(!a.muted);
                    let (on, mut done) = (a.muted, Some(done));
                    for (n, _) in &a.parts { let d = done.take(); intro.set_sink_input_mute(*n, on, d.map(|d| Box::new(move |ok| d(ok, json!({ "muted": on }))) as Box<dyn FnMut(bool)>)); }
                    continue
                } }.clamp(0.0, 100.0);
                let mut done = Some(done);
                for (n, v) in &mut a.parts {
                    v.set(v.len().max(1), Volume((NORMAL * level / 100.0).round() as u32));
                    let d = done.take();
                    intro.set_sink_input_volume(*n, v, d.map(|d| Box::new(move |ok| d(ok, json!({ "level": level as i64 }))) as Box<dyn FnMut(bool)>));
                }
                continue
            }
            let level = match c.1 { What::Set(n) => n, What::Change(n) => percent(&s.vol) + n, What::Mute(on) => {
                let on = on.unwrap_or(!s.muted);
                s.muted = on;
                intro.set_sink_mute_by_name(&s.name, on, Some(Box::new(move |ok| done(ok, json!({ "muted": on })))));
                continue
            } }.clamp(0.0, 100.0);
            let channels = s.vol.len().max(1);
            s.vol.set(channels, Volume((NORMAL * level / 100.0).round() as u32));
            intro.set_sink_volume_by_name(&s.name, &s.vol, Some(Box::new(move |ok| done(ok, json!({ "level": level as i64 })))));
        }
        if *stale.borrow() || *heard.borrow() || *played.borrow() { continue }
        if !matches!(ml.iterate(true), IterateResult::Success(_)) || ctx.borrow().get_state() != State::Ready { return None; }
    }
}
