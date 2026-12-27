//! Volume, and which programs listen to a microphone, through the PulseAudio interface that PipeWire also offers. Runs in its own thread and only wakes for events.
use crate::{daemon::{Link, Msg}, util::Wake};
use libpulse_binding::{callbacks::ListResult, context::{subscribe::{Facility, InterestMaskSet}, Context, FlagSet, State},
    mainloop::{api::Mainloop as _, events::io::FlagSet as Io, standard::{IterateResult, Mainloop}}, volume::{ChannelVolumes, Volume}};
use serde_json::json;
use std::{cell::RefCell, rc::Rc, sync::mpsc::Receiver, time::Duration};

pub enum Cmd { Set(u64, f64), Change(u64, f64), Mute(u64, Option<bool>) }
#[derive(Default)]
struct Sink { name: String, vol: ChannelVolumes, muted: bool, found: bool }

const NORMAL: f64 = Volume::NORMAL.0 as f64;
fn percent(v: &ChannelVolumes) -> f64 { (v.avg().0 as f64 / NORMAL * 100.0).round() }

pub fn run(link: Link, cmds: Receiver<Cmd>, wake: Wake) {
    let cmds = Rc::new(cmds);
    loop {
        session(&link, &cmds, &wake);
        link.send(Msg::Set("audio", json!(null)));
        link.send(Msg::Set("microphone", json!([])));
        // The sound server went away. Answer anything that was waiting, then try again.
        while let Ok(c) = cmds.try_recv() { let (Cmd::Set(t, _) | Cmd::Change(t, _) | Cmd::Mute(t, _)) = c; link.send(Msg::Done(t, Err("no sound server".into()))); }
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

fn session(link: &Link, cmds: &Rc<Receiver<Cmd>>, wake: &Wake) -> Option<()> {
    let mut ml = Mainloop::new()?;
    let ctx = Rc::new(RefCell::new(Context::new(&ml, "sui")?));
    ctx.borrow_mut().connect(None, FlagSet::NOAUTOSPAWN, None).ok()?;
    loop {
        if !matches!(ml.iterate(true), IterateResult::Success(_)) { return None; }
        match ctx.borrow().get_state() { State::Ready => break, State::Failed | State::Terminated => return None, _ => {} }
    }
    let sink = Rc::new(RefCell::new(Sink::default()));
    // Set by events, handled after the callback returns, because the context is borrowed while a callback runs.
    let (stale, heard) = (Rc::new(RefCell::new(true)), Rc::new(RefCell::new(true)));
    {
        let (s, h) = (stale.clone(), heard.clone());
        ctx.borrow_mut().set_subscribe_callback(Some(Box::new(move |f, _, _| match f { Some(Facility::Sink | Facility::Server) => *s.borrow_mut() = true, Some(Facility::Source | Facility::SourceOutput) => *h.borrow_mut() = true, _ => {} })));
        ctx.borrow_mut().subscribe(InterestMaskSet::SINK | InterestMaskSet::SERVER | InterestMaskSet::SOURCE | InterestMaskSet::SOURCE_OUTPUT, |_| {});
    }
    let w = wake.clone();
    let _io = ml.new_io_event(wake.fd(), Io::INPUT, Box::new(move |_, _, _| w.drain()))?;
    let fixed = std::env::var("SUI_SINK").ok();
    loop {
        if std::mem::take(&mut *stale.borrow_mut()) {
            let (s2, l2, c2) = (sink.clone(), link.clone(), ctx.clone());
            let read = move |name: String| {
                let (s3, l3) = (s2.clone(), l2.clone());
                c2.borrow().introspect().get_sink_info_by_name(&name, move |r| if let ListResult::Item(i) = r {
                    let mut s = s3.borrow_mut();
                    *s = Sink { name: i.name.as_deref().unwrap_or("").into(), vol: i.volume, muted: i.mute, found: true };
                    l3.send(Msg::Set("audio", json!({ "level": percent(&i.volume) as i64, "muted": i.mute, "device": i.description.as_deref().unwrap_or("") })));
                });
            };
            match &fixed {
                Some(n) => read(n.clone()),
                // "@DEFAULT_SINK@" would work too, but the real name is needed to set the volume.
                None => read("@DEFAULT_SINK@".into()),
            }
        }
        // A test has its own output, and what records from that one stands in for a microphone.
        if std::mem::take(&mut *heard.borrow_mut()) { listeners(&ctx.borrow(), link, fixed.as_ref().map(|n| format!("{n}.monitor"))); }
        while let Ok(c) = cmds.try_recv() {
            let mut s = sink.borrow_mut();
            let (Cmd::Set(token, _) | Cmd::Change(token, _) | Cmd::Mute(token, _)) = c;
            if !s.found { link.send(Msg::Done(token, Err("no sound output".into()))); continue }
            let l = link.clone();
            let mut intro = ctx.borrow().introspect();
            let level = match c { Cmd::Set(_, n) => n, Cmd::Change(_, n) => percent(&s.vol) + n, Cmd::Mute(_, on) => {
                let on = on.unwrap_or(!s.muted);
                s.muted = on;
                intro.set_sink_mute_by_name(&s.name, on, Some(Box::new(move |ok| l.send(Msg::Done(token, if ok { Ok(json!({ "muted": on })) } else { Err("the sound server refused".into()) })))));
                continue
            } }.clamp(0.0, 100.0);
            let channels = s.vol.len().max(1);
            s.vol.set(channels, Volume((NORMAL * level / 100.0).round() as u32));
            intro.set_sink_volume_by_name(&s.name, &s.vol, Some(Box::new(move |ok| l.send(Msg::Done(token, if ok { Ok(json!({ "level": level as i64 })) } else { Err("the sound server refused".into()) })))));
        }
        if *stale.borrow() || *heard.borrow() { continue }
        if !matches!(ml.iterate(true), IterateResult::Success(_)) || ctx.borrow().get_state() != State::Ready { return None; }
    }
}
