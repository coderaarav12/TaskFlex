//! The tools of Windows itself, and what may be typed into its Run window: both are found by the search, the ones asked
//! for most are in the menu of the bar too.
use crate::search::hit;
use crate::state::*;
use crate::ui::g;
use taskflex_core::{i18n::tr, search};
use taskflex_platform::util;
use std::path::{Path, PathBuf};

pub struct Tool {
    pub name: &'static str,
    /// As in the Run window.
    pub line: &'static str,
    pub glyph: char,
    /// What else it is called.
    also: &'static str,
}
const fn tool(name: &'static str, line: &'static str, glyph: char, also: &'static str) -> Tool {
    Tool { name, line, glyph, also }
}
/// The first `IN_MENU` are in the menu of the bar as well.
pub const IN_MENU: usize = 7;
pub const TOOLS: &[Tool] = &[
    tool("Event Viewer", "eventvwr.msc", g::PULSE, "eventvwr|event log"),
    tool("System", "ms-settings:about", g::SYSTEM, ""),
    tool("Device Manager", "devmgmt.msc", g::DEVICES, "devmgmt|drivers"),
    tool("Network Connections", "ncpa.cpl", g::ETHERNET, "ncpa|network adapters"),
    tool("Disk Management", "diskmgmt.msc", g::DISK, "diskmgmt|partitions"),
    tool("Computer Management", "compmgmt.msc", g::TOOLS, "compmgmt"),
    tool("Run", RUN, g::PROMPT, ""),
    tool("Command Prompt", "cmd.exe", g::PROMPT, "cmd"),
    tool("Windows PowerShell", "powershell.exe", g::PROMPT, ""),
    tool("Control Panel", "control.exe", g::SETTINGS, "control"),
    tool("Services", "services.msc", g::TOOLS, ""),
    tool("Task Scheduler", "taskschd.msc", g::CLOCK, "taskschd"),
    tool("Registry Editor", "regedit.exe", g::TOOLS, "regedit"),
    tool("Programs and Features", "appwiz.cpl", g::APPS, "appwiz|uninstall a program"),
    tool("System Information", "msinfo32.exe", g::INFO, "msinfo32"),
    tool("System Configuration", "msconfig.exe", g::SETTINGS, "msconfig"),
    tool("System Properties", "sysdm.cpl", g::SYSTEM, "sysdm|advanced system settings"),
    tool("Environment Variables", "rundll32.exe sysdm.cpl,EditEnvironmentVariables", g::SYSTEM, "path variable"),
    tool("Resource Monitor", "resmon.exe", g::SPEED, "resmon"),
    tool("Performance Monitor", "perfmon.msc", g::SPEED, "perfmon"),
    tool("Disk Cleanup", "cleanmgr.exe", g::DISK, "cleanmgr"),
    tool("Defragment and Optimise Drives", "dfrgui.exe", g::DISK, "defrag|dfrgui|optimize drives"),
    tool("Local Group Policy Editor", "gpedit.msc", g::TOOLS, "gpedit"),
    tool("Local Security Policy", "secpol.msc", g::SHIELD, "secpol"),
    tool("Windows Firewall", "wf.msc", g::SHIELD, "wf|defender firewall"),
    tool("Power Options", "powercfg.cpl", g::POWER, "powercfg|power plan"),
    tool("Sound devices", "mmsys.cpl", g::SPEAKER, "mmsys"),
    tool("DirectX Diagnostic Tool", "dxdiag.exe", g::INFO, "dxdiag"),
    tool("Windows version", "winver.exe", g::INFO, "winver"),
];
const RUN: &str = "shell:::{2559a1f3-21d7-11d4-bdaf-00c04f60b9f0}";

fn is_address(line: &str) -> bool {
    ["shell:", "ms-settings:"].iter().any(|s| line.len() > s.len() && line.get(..s.len()).is_some_and(|b| b.eq_ignore_ascii_case(s)))
}
/// The program, the console or the panel of that name that comes with Windows.
fn find(name: &str) -> Option<PathBuf> {
    // A name only: what has a folder is a path, and those are looked for elsewhere.
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || "._-+".contains(c)) {
        return None;
    }
    let windows = PathBuf::from(std::env::var_os("SystemRoot")?);
    let ext = Path::new(name).extension().map(|e| e.to_string_lossy().to_lowercase());
    let file = match ext.as_deref() {
        Some("exe" | "msc" | "cpl") => name.to_string(),
        _ => format!("{name}.exe"),
    };
    [windows.join("System32"), windows].into_iter().map(|d| d.join(&file)).find(|p| p.is_file())
}
fn split(line: &str) -> (&str, &str) {
    line.trim().split_once(char::is_whitespace).map_or((line.trim(), ""), |(a, b)| (a, b.trim()))
}
/// What to start for a line, and with what. Off the thread of the interface.
fn command(line: &str) -> Option<(String, String)> {
    if is_address(line) {
        return Some((line.to_string(), String::new()));
    }
    let (name, args) = split(line);
    let at = find(name)?;
    let path = at.to_string_lossy().into_owned();
    // A panel is opened by the program of all panels.
    if at.extension().is_some_and(|e| e.eq_ignore_ascii_case("cpl")) {
        return Some((find("control.exe")?.to_string_lossy().into_owned(), format!("\"{path}\" {args}").trim().to_string()));
    }
    Some((path, args.to_string()))
}
pub fn run(line: &str, admin: bool) -> bool {
    let Some((what, args)) = command(line) else { return false };
    // Consoles start where the Run window starts them.
    util::run_in(&what, &args, admin, &std::env::var("USERPROFILE").unwrap_or_default())
}

fn found(title: &str, sub: &str, glyph: char, line: &str, score: i32) -> Hit {
    let mut h = hit(title, sub, IconRef::Glyph(glyph), tr("Command"), Act::Run(line.into(), false), score);
    if !is_address(line) {
        h.more = vec![(g::SHIELD, tr("Run as administrator"), Act::Run(line.into(), true))];
    }
    h
}
/// The tools a query means, then the query itself where the Run window would understand it.
pub fn hits(st: &State, q: &str) -> Vec<Hit> {
    let mut v = vec![];
    let named = |n: &str| st.apps.iter().any(|a| a.name.eq_ignore_ascii_case(n));
    let (name, args) = split(q);
    let mut known = false;
    for t in TOOLS {
        let file = split(t.line).0;
        known |= args.is_empty() && (file.eq_ignore_ascii_case(q) || Path::new(file).file_stem().is_some_and(|s| s.eq_ignore_ascii_case(q)));
        let names = [tr(t.name), t.name, t.line].into_iter().chain(t.also.split('|').filter(|a| !a.is_empty()));
        let Some(s) = names.enumerate().filter_map(|(i, n)| {
            // A line and a nickname count from their start: "exe" is in nearly all of them.
            search::score(q, n).filter(|s| i < 2 || *s >= 800)
        }).max() else { continue };
        // It is there as an app already, unless it is called by its other name.
        if (named(tr(t.name)) || named(t.name)) && search::score(q, t.name).or(search::score(q, tr(t.name))).is_some() {
            continue;
        }
        if is_address(t.line) || find(file).is_some() {
            v.push(found(tr(t.name), tr("Windows tools"), t.glyph, t.line, s - 20));
        }
    }
    if is_address(q) {
        v.push(found(q, tr("Run"), g::PROMPT, q, 940));
    } else if !known {
        let full = [".exe", ".msc", ".cpl"].iter().any(|e| name.to_lowercase().ends_with(e));
        // "find my keys" is no command, "ping -t 1.1.1.1" is.
        if (args.is_empty() || full || args.starts_with(['/', '-'])) && find(name).is_some() {
            v.push(found(q, tr("Run"), g::PROMPT, q, if full || !args.is_empty() { 945 } else { 58 }));
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state(apps: &[&str]) -> State {
        let look = util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.apps = apps.iter().map(|n| taskflex_platform::apps::App { id: n.to_lowercase(), name: n.to_string(), ..Default::default() }).collect();
        st
    }
    fn first(st: &State, q: &str) -> String {
        crate::search::results(st, q)[0].title.clone()
    }
    #[test]
    fn tools_of_windows_are_found() {
        let st = state(&[]);
        for t in TOOLS.iter().filter(|t| is_address(t.line) || find(split(t.line).0).is_some()) {
            assert_eq!(first(&st, t.name), t.name);
        }
        for (q, name) in [("disk man", "Disk Management"), ("device", "Device Manager"), ("devmgmt.msc", "Device Manager"), ("ncpa", "Network Connections"), ("cmd", "Command Prompt"), ("regedit", "Registry Editor")] {
            assert_eq!(first(&st, q), name, "{q}");
        }
    }
    #[test]
    fn a_tool_that_is_an_app_is_there_once() {
        let st = state(&["Event Viewer", "Command Prompt"]);
        let n = |q: &str, name: &str| crate::search::results(&st, q).iter().filter(|h| h.title == name).count();
        assert_eq!((n("event viewer", "Event Viewer"), n("command", "Command Prompt"), n("cmd", "Command Prompt")), (1, 1, 1));
    }
    #[test]
    fn what_the_run_window_understands() {
        let st = state(&[]);
        let runs = |q: &str| hits(&st, q).iter().any(|h| h.title == q && matches!(&h.act, Act::Run(l, false) if l == q));
        for q in ["shell:startup", "ms-settings:display", "ping.exe 1.1.1.1", "ping -t 1.1.1.1", "ping", "main.cpl"] {
            assert!(runs(q), "{q}");
        }
        for q in ["find my keys", "zzzz", "shell:", "a\\b.exe", ""] {
            assert!(!runs(q), "{q}");
        }
    }
    #[test]
    fn a_panel_goes_through_its_program() {
        let (what, args) = command("ncpa.cpl").unwrap();
        assert!(what.to_lowercase().ends_with("control.exe") && args.to_lowercase().ends_with("ncpa.cpl\""));
        assert!(command("ping -n 1 x").unwrap().1 == "-n 1 x" && command("nothing-of-that-name").is_none());
    }
}
