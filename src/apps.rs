//! Installed programs, read from their .desktop files.
use crate::util::data_dirs;
use std::{collections::HashSet, path::PathBuf};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct App { pub id: String, pub name: String, pub icon: String, pub words: String, pub class: String }

fn dirs() -> Vec<PathBuf> { data_dirs().into_iter().map(|d| d.join("applications")).collect() }

/// The [Desktop Entry] part as key and value. Hidden entries give `None`.
fn parse(text: &str) -> Option<Vec<(&str, &str)>> {
    let v: Vec<_> = text.lines().skip_while(|l| l.trim() != "[Desktop Entry]").skip(1).take_while(|l| !l.starts_with('['))
        .filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim())).collect();
    let get = |k: &str| v.iter().find(|e| e.0 == k).map(|e| e.1);
    (get("Type") == Some("Application") && get("NoDisplay") != Some("true") && get("Hidden") != Some("true") && get("Exec").is_some()).then_some(v)
}
/// The command without the %u style placeholders.
fn command(exec: &str) -> String {
    let (mut out, mut it) = (String::new(), exec.chars());
    while let Some(c) = it.next() { if c == '%' { if it.next() == Some('%') { out.push('%') } } else { out.push(c) } }
    out.trim().to_string()
}

pub fn list() -> Vec<App> {
    let (mut seen, mut out) = (HashSet::new(), vec![]);
    for d in dirs() {
        for f in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let file = f.file_name().to_string_lossy().into_owned();
            let Some(id) = file.strip_suffix(".desktop") else { continue };
            // The first folder wins, even when it hides the entry.
            if !seen.insert(id.to_string()) { continue }
            let Ok(text) = std::fs::read_to_string(f.path()) else { continue };
            let Some(e) = parse(&text) else { continue };
            let get = |k: &str| e.iter().find(|x| x.0 == k).map_or("", |x| x.1).to_string();
            out.push(App { id: id.into(), name: get("Name"), icon: get("Icon"), words: format!("{} {}", get("GenericName"), get("Keywords")).to_lowercase(), class: get("StartupWMClass").to_lowercase() });
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

/// The shell command that starts a program.
pub fn launch_command(id: &str, terminal: &str) -> Result<String, String> {
    if id.is_empty() || id.contains('/') { return Err(format!("no program called \"{id}\"")); }
    for d in dirs() {
        let Ok(text) = std::fs::read_to_string(d.join(format!("{id}.desktop"))) else { continue };
        let Some(e) = parse(&text) else { break };
        let get = |k: &str| e.iter().find(|x| x.0 == k).map(|x| x.1);
        let mut c = command(get("Exec").unwrap_or(""));
        if get("Terminal") == Some("true") { c = format!("{terminal} -e {c}"); }
        if let Some(p) = get("Path").filter(|p| !p.is_empty()) { c = format!("cd '{}' && {c}", p.replace('\'', "'\\''")); }
        return Ok(c);
    }
    Err(format!("no program called \"{id}\""))
}

/// The icon of a window, found through its class.
pub fn icon_for(apps: &[App], class: &str) -> String { find(apps, class).map_or(class.to_lowercase(), |a| a.icon.clone()) }
pub fn find<'a>(apps: &'a [App], class: &str) -> Option<&'a App> {
    let c = class.to_lowercase();
    apps.iter().find(|a| a.class == c || a.id.to_lowercase() == c).or_else(|| apps.iter().find(|a| a.id.to_lowercase().rsplit('.').next() == Some(c.as_str())))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_files() {
        assert_eq!(command("foo --x %U 100%% %f"), "foo --x  100%");
        let t = "[Desktop Entry]\nType=Application\nName=A\nExec=a\n[Desktop Action x]\nName=B\n";
        assert_eq!(parse(t).unwrap().iter().filter(|e| e.0 == "Name").count(), 1);
        assert!(parse("[Desktop Entry]\nType=Application\nExec=a\nNoDisplay=true").is_none());
        assert!(launch_command("../../etc/passwd", "kitty").is_err());
    }
}
