//! Layer surfaces with shared-memory buffers. No GPU library: the compositor only gets finished pictures.
use crate::ui::Ui;
use cairo::{Context, Format, ImageSurface, Operator};
use std::{os::fd::{AsFd, FromRawFd, OwnedFd}, sync::{atomic::{AtomicBool, Ordering::*}, Arc}};
use wayland_client::{protocol::{wl_buffer::WlBuffer, wl_compositor::WlCompositor, wl_output::WlOutput, wl_shm::{Format as Px, WlShm}, wl_surface::WlSurface}, QueueHandle};
use wayland_protocols::ext::session_lock::v1::client::{ext_session_lock_surface_v1::ExtSessionLockSurfaceV1, ext_session_lock_v1::ExtSessionLockV1};
use wayland_protocols::wp::{fractional_scale::v1::client::{wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1, wp_fractional_scale_v1::WpFractionalScaleV1}, viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter}};
use wayland_protocols_wlr::layer_shell::v1::client::{zwlr_layer_shell_v1::{Layer, ZwlrLayerShellV1}, zwlr_layer_surface_v1::{Anchor, KeyboardInteractivity, ZwlrLayerSurfaceV1}};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part { Dot, Fan, Catch, Wall, Lock }
/// Which surface an event belongs to. The last number tells a new surface from an old one with the same role.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Id(pub u32, pub Part, pub u32);

pub struct Tools { pub qh: QueueHandle<Ui>, pub comp: WlCompositor, pub shm: WlShm, pub shell: ZwlrLayerShellV1, pub view: WpViewporter, pub frac: Option<WpFractionalScaleManagerV1> }

pub struct Buf { pub b: WlBuffer, ptr: *mut u8, len: usize, pub w: i32, pub h: i32, pub stride: i32, pub free: Arc<AtomicBool>, /// Half of the square that has something painted on it.
    used: i32 }
impl Buf {
    pub fn new(t: &Tools, w: i32, h: i32, stride: i32, px: Px) -> Option<Self> {
        let len = (stride as usize).checked_mul(h as usize).filter(|l| *l > 0)?;
        unsafe {
            let fd = libc::memfd_create(c"sui".as_ptr(), libc::MFD_CLOEXEC);
            if fd < 0 { return None; }
            let fd = OwnedFd::from_raw_fd(fd);
            if libc::ftruncate(std::os::fd::AsRawFd::as_raw_fd(&fd), len as i64) < 0 { return None; }
            let ptr = libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, std::os::fd::AsRawFd::as_raw_fd(&fd), 0);
            if ptr == libc::MAP_FAILED { return None; }
            let pool = t.shm.create_pool(fd.as_fd(), len as i32, &t.qh, ());
            let free = Arc::new(AtomicBool::new(true));
            let b = pool.create_buffer(0, w, h, stride, px, &t.qh, free.clone());
            pool.destroy();
            Some(Buf { b, ptr: ptr.cast(), len, w, h, stride, free, used: 0 })
        }
    }
    pub fn bytes(&self) -> &[u8] { unsafe { std::slice::from_raw_parts(self.ptr, self.len) } }
}
impl Drop for Buf { fn drop(&mut self) { self.b.destroy(); unsafe { libc::munmap(self.ptr.cast(), self.len); } } }

/// What the compositor takes a surface for: a layer of the desktop, or the cover of a locked monitor.
pub enum Role { Layer(ZwlrLayerSurfaceV1), Lock(ExtSessionLockSurfaceV1) }
pub struct Surf { pub id: Id, pub wl: WlSurface, pub role: Role, vp: WpViewport, fs: Option<WpFractionalScaleV1>, pub w: i32, pub h: i32, pub ready: bool, bufs: Vec<Buf>, /// The same for the picture that is on the screen now.
    shown: i32 }
impl Surf {
    /// `at` is the top left corner on the monitor. `None` covers the whole monitor.
    pub fn new(t: &Tools, id: Id, out: &WlOutput, at: Option<(i32, i32, i32, i32)>, keys: bool) -> Self {
        let wl = t.comp.create_surface(&t.qh, id);
        let (name, layer) = match id.1 { Part::Dot => ("sui-dot", Layer::Overlay), Part::Fan => ("sui-fan", Layer::Overlay), Part::Catch => ("sui-catch", Layer::Overlay), _ => ("sui-wallpaper", Layer::Background) };
        let ls = t.shell.get_layer_surface(&wl, Some(out), layer, name.into(), &t.qh, id);
        ls.set_exclusive_zone(-1);
        let (mut w, mut h) = (0, 0);
        match at {
            Some((x, y, ww, hh)) => { (w, h) = (ww, hh); ls.set_anchor(Anchor::Top | Anchor::Left); ls.set_size(w as u32, h as u32); ls.set_margin(y, 0, 0, x); }
            None => ls.set_anchor(Anchor::all()),
        }
        ls.set_keyboard_interactivity(if keys { KeyboardInteractivity::Exclusive } else { KeyboardInteractivity::None });
        let s = Self::made(t, id, wl, Role::Layer(ls), w, h);
        s.wl.commit();
        s
    }
    /// Covers a monitor while the screen is locked. The compositor sends its size at once, and wants no empty commit before.
    pub fn lock(t: &Tools, id: Id, out: &WlOutput, by: &ExtSessionLockV1) -> Self {
        let wl = t.comp.create_surface(&t.qh, id);
        let l = by.get_lock_surface(&wl, out, &t.qh, id);
        Self::made(t, id, wl, Role::Lock(l), 0, 0)
    }
    fn made(t: &Tools, id: Id, wl: WlSurface, role: Role, w: i32, h: i32) -> Self {
        let vp = t.view.get_viewport(&wl, &t.qh, ());
        let fs = t.frac.as_ref().map(|f| f.get_fractional_scale(&wl, &t.qh, id));
        Surf { id, wl, role, vp, fs, w, h, ready: false, bufs: vec![], shown: 0 }
    }
    pub fn shift(&self, x: i32, y: i32) { if let Role::Layer(l) = &self.role { l.set_margin(y, 0, 0, x); } }
    /// Lets go of the keyboard.
    pub fn quiet(&self) { if let Role::Layer(l) = &self.role { l.set_keyboard_interactivity(KeyboardInteractivity::None); } }
    pub fn region(&self, t: &Tools, r: &[[i32; 4]]) {
        let g = t.comp.create_region(&t.qh, ());
        for [x, y, w, h] in r { g.add(*x, *y, *w, *h); }
        self.wl.set_input_region(Some(&g));
        g.destroy();
    }
    /// Draws a new picture. With `only`, half the size of a square in the middle, nothing outside that is painted, and only what changed is sent. Returns false if every buffer is still in use by the compositor.
    pub fn paint(&mut self, t: &Tools, scale: f64, frame: bool, only: Option<i32>, f: impl FnOnce(&Context)) -> bool {
        let (w, h) = if matches!(self.id.1, Part::Catch | Part::Lock) { (1, 1) } else { ((self.w as f64 * scale).ceil() as i32, (self.h as f64 * scale).ceil() as i32) };
        self.bufs.retain(|b| (b.w, b.h) == (w, h));
        let i = match self.bufs.iter().position(|b| b.free.load(Acquire)) {
            Some(i) => i,
            None if self.bufs.len() < 3 => match Buf::new(t, w, h, w * 4, Px::Argb8888) { Some(b) => { self.bufs.push(b); self.bufs.len() - 1 } None => return false },
            None => return false,
        };
        // An older and larger picture in this buffer has to go too.
        let (clear, sent) = (only.map(|n| n.max(self.bufs[i].used)), only.map(|n| n.max(self.shown)));
        if let Some(n) = only { (self.bufs[i].used, self.shown) = (n, n); }
        let (b, mid) = (&self.bufs[i], self.w / 2);
        // Safe because the surface is finished before the buffer can go away.
        let Ok(s) = (unsafe { ImageSurface::create_for_data_unsafe(b.ptr, Format::ARgb32, w, h, b.stride) }) else { return false };
        if let Ok(cr) = Context::new(&s) {
            if let Some(n) = clear { cr.scale(scale, scale); cr.rectangle((mid - n) as f64, (mid - n) as f64, 2.0 * n as f64, 2.0 * n as f64); cr.clip(); cr.identity_matrix(); }
            cr.set_operator(Operator::Clear);
            let _ = cr.paint();
            cr.set_operator(Operator::Over);
            cr.scale(scale, scale);
            f(&cr);
        }
        s.finish();
        b.free.store(false, Release);
        self.wl.attach(Some(&b.b), 0, 0);
        match sent { Some(n) => { let q = |v: i32| (v as f64 * scale).floor() as i32; self.wl.damage_buffer(q(mid - n), q(mid - n), q(2 * n) + 2, q(2 * n) + 2) } None => self.wl.damage_buffer(0, 0, w, h) }
        self.vp.set_destination(self.w, self.h);
        self.commit(t, frame);
        true
    }
    pub fn commit(&self, t: &Tools, frame: bool) { if frame { self.wl.frame(&t.qh, self.id); } self.wl.commit(); }
    /// Gives memory back once the compositor has taken its own copy.
    pub fn trim(&mut self) { if self.bufs.iter().all(|b| b.free.load(Acquire)) { self.bufs.clear(); } }
}
impl Drop for Surf { fn drop(&mut self) { if let Some(f) = &self.fs { f.destroy(); } self.vp.destroy(); match &self.role { Role::Layer(l) => l.destroy(), Role::Lock(l) => l.destroy() } self.wl.destroy(); } }
