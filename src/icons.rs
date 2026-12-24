//! Program icons, kept as small bitmaps. SVG files are converted by a short-lived helper, so no SVG library is ever loaded here.
use crate::util::{cache_dir, data_dirs, Wake};
use cairo::{Context, Format, ImageSurface};
use std::{collections::HashMap, path::{Path, PathBuf}, sync::{Arc, Mutex}};

pub struct Icons { map: HashMap<String, Option<ImageSurface>>, theme: Vec<String>, px: i32, wake: Wake, ready: Arc<Mutex<Vec<Done>>>, pub age: u32, /// Small pictures of covers and copied images. Only kept while a fan is open.
    pub thumbs: HashMap<String, Option<ImageSurface>> }
/// A finished helper: the name it worked on, and the pixels if it was a small picture.
type Done = (String, Option<Vec<u8>>);
const THUMB: i32 = 104;

impl Icons {
    pub fn new(wake: Wake) -> Self { Icons { map: HashMap::new(), theme: vec![], px: 32, wake, ready: Default::default(), age: 0, thumbs: HashMap::new() } }
    pub fn setup(&mut self, theme: &str, scale: f64) {
        let gtk = std::fs::read_to_string(crate::util::config_dir().with_file_name("gtk-3.0").join("settings.ini")).unwrap_or_default();
        let auto = gtk.lines().find_map(|l| l.strip_prefix("gtk-icon-theme-name")?.trim_start().strip_prefix('=')).unwrap_or("").trim().to_string();
        let mut t: Vec<String> = vec![if theme.is_empty() { auto } else { theme.into() }];
        t.retain(|x| !x.is_empty() && !x.contains('/'));
        for x in ["hicolor", "breeze", "Papirus", "Adwaita"] { if !t.iter().any(|y| y == x) { t.push(x.into()); } }
        let px = (20.0 * scale.max(1.0)).ceil() as i32;
        if t != self.theme || px != self.px { self.theme = t; self.px = px; self.map.clear(); self.age += 1; }
    }
    fn find(&self, name: &str) -> Option<PathBuf> {
        if name.starts_with('/') { return Some(name.into()).filter(|p: &PathBuf| p.exists()); }
        if name.is_empty() || name.contains('/') { return None; }
        let dirs = data_dirs();
        for t in &self.theme {
            for d in &dirs {
                let base = d.join("icons").join(t);
                if !base.is_dir() { continue }
                for kind in ["apps", "status", "devices", "panel"] {
                    for size in ["48x48", "scalable", "64x64", "32x32", "128x128", "256x256", "512x512", "24x24", "22x22", "symbolic", "48", "64", "32", "24", "22"] {
                        for sub in [format!("{size}/{kind}"), format!("{kind}/{size}")] {
                            for e in ["png", "svg"] { let p = base.join(&sub).join(format!("{name}.{e}")); if p.exists() { return Some(p); } }
                        }
                    }
                }
            }
        }
        dirs.iter().flat_map(|d| ["png", "svg"].map(|e| d.join("pixmaps").join(format!("{name}.{e}")))).find(|p| p.exists())
    }
    fn shrink(&self, s: &ImageSurface) -> Option<ImageSurface> {
        let (w, h) = (s.width() as f64, s.height() as f64);
        if w < 1.0 || h < 1.0 { return None; }
        let o = ImageSurface::create(Format::ARgb32, self.px, self.px).ok()?;
        let cr = Context::new(&o).ok()?;
        let k = self.px as f64 / w.max(h);
        cr.translate((self.px as f64 - w * k) / 2.0, (self.px as f64 - h * k) / 2.0);
        cr.scale(k, k);
        cr.set_source_surface(s, 0.0, 0.0).ok()?;
        cr.source().set_filter(cairo::Filter::Best);
        cr.paint().ok()?;
        drop(cr);
        Some(o)
    }
    fn png(&self, p: &Path) -> Option<ImageSurface> { self.shrink(&ImageSurface::create_from_png(&mut std::fs::File::open(p).ok()?).ok()?) }
    /// Pictures that tray programs send: width, height, then big-endian colours.
    fn raw(&self, p: &Path) -> Option<ImageSurface> {
        let d = std::fs::read(p).ok()?;
        let n = |i: usize| Some(u32::from_le_bytes(d.get(i..i + 4)?.try_into().ok()?) as usize);
        let (w, h) = (n(0)?, n(4)?);
        if w == 0 || h == 0 || w > 256 || h > 256 || d.len() != 8 + w * h * 4 { return None; }
        let px: Vec<u8> = d[8..].chunks_exact(4).flat_map(|c| { let a = c[0] as u32; let m = |v: u8| (v as u32 * a / 255) as u8; [m(c[3]), m(c[2]), m(c[1]), c[0]] }).collect();
        self.shrink(&ImageSurface::create_for_data(px, Format::ARgb32, w as i32, h as i32, w as i32 * 4).ok()?)
    }
    fn load(&self, name: &str) -> Option<ImageSurface> {
        let p = self.find(name)?;
        match p.extension()?.to_str()? {
            "png" => self.png(&p),
            "argb" => self.raw(&p),
            "svg" => {
                let key = format!("{}@{}", p.display(), self.px).replace(['/', '%'], "%");
                // Very long paths would not fit in a file name.
                let f = cache_dir().join("icons").join(format!("{}.png", if key.len() > 200 { &key[key.char_indices().map(|c| c.0).find(|i| key.len() - i <= 200)?..] } else { &key }));
                let new = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
                if new(&f).is_some_and(|t| Some(t) >= new(&p)) { return self.png(&f); }
                let (w, r, n, s) = (self.wake.clone(), self.ready.clone(), name.to_string(), self.px.to_string());
                let _ = std::thread::Builder::new().stack_size(128 * 1024).spawn(move || {
                    let _ = std::fs::create_dir_all(f.parent().unwrap());
                    let tmp = f.with_extension("part");
                    let ok = std::process::Command::new("rsvg-convert").args(["-a", "-w", &s, "-h", &s, "-o"]).arg(&tmp).arg(&p).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success());
                    if ok && std::fs::rename(&tmp, &f).is_ok() { r.lock().unwrap().push((n, None)); w.wake(); }
                });
                None
            }
            _ => None,
        }
    }
    /// The icon, or nothing yet. When a conversion finishes, `finished` reports it.
    pub fn get(&mut self, name: &str) -> Option<&ImageSurface> {
        if !self.map.contains_key(name) {
            if self.map.len() > 200 { self.map.clear(); }
            let i = self.load(name);
            self.map.insert(name.into(), i);
        }
        self.map[name].as_ref()
    }
    /// A square picture of a file, or of the copied image in "clip:7". A helper makes it, so no picture library is loaded here.
    pub fn thumb(&mut self, name: &str) -> Option<&ImageSurface> {
        if !self.thumbs.contains_key(name) {
            if self.thumbs.len() > 24 { self.thumbs.clear(); }
            self.thumbs.insert(name.into(), None);
            let (w, r, n) = (self.wake.clone(), self.ready.clone(), name.to_string());
            let _ = std::thread::Builder::new().stack_size(128 * 1024).spawn(move || {
                let mut c = match n.strip_prefix("clip:") {
                    Some(id) => { let mut c = std::process::Command::new("sh"); c.args(["-c", r#"i=$1; shift; cliphist decode "$i" | magick "$@""#, "sh", id, "-[0]"]); c }
                    None => { let mut c = std::process::Command::new("magick"); c.arg(format!("{n}[0]")); c }
                };
                let s = format!("{THUMB}x{THUMB}");
                c.args(["-auto-orient", "-thumbnail", &format!("{s}^"), "-background", "#2c2926", "-gravity", "center", "-extent", &s, "-alpha", "remove", "-alpha", "off", "-depth", "8", "BGRA:-"]);
                let mut d = c.stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null()).output().map(|o| o.stdout).unwrap_or_default();
                let len = (THUMB * THUMB * 4) as usize;
                if d.len() >= len { d.truncate(len); r.lock().unwrap().push((n, Some(d))); w.wake(); }
            });
        }
        self.thumbs[name].as_ref()
    }
    pub fn finished(&mut self) -> bool {
        let l = std::mem::take(&mut *self.ready.lock().unwrap());
        let any = !l.is_empty();
        for (n, px) in l { match px {
            None => { self.map.remove(&n); }
            Some(d) => if let Some(t) = self.thumbs.get_mut(&n) { *t = ImageSurface::create_for_data(d, Format::ARgb32, THUMB, THUMB, THUMB * 4).ok(); }
        } }
        if any { self.age += 1; }
        any
    }
}
