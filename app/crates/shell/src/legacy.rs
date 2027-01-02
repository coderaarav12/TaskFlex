//! Import only the public layout vocabulary of the 1.0.x WPF shell.
//! The provider handles the encrypted vault independently.
use crate::flex;
use std::path::{Path, PathBuf};
use taskflex_core::config::{BarLayout, Clock, Config, Edge, Finish, Hide, Island, Size, Theme};

pub fn previous_install() -> bool {
    if std::env::var_os("TASKFLEX_HOME").is_some() || std::env::var_os("TASKFLEX_TEST").is_some() {
        return false;
    }
    settings().is_some() || std::env::current_exe().ok().is_some_and(|p|
        p.with_file_name("previous-version.txt").is_file() || p.with_file_name("connections.bin").is_file())
}

pub fn settings() -> Option<PathBuf> {
    if std::env::var_os("TASKFLEX_TEST").is_some() || std::env::var_os("TASKFLEX_HOME").is_some() {
        return None;
    }
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    let beside = std::env::current_exe().ok()?.parent()?.to_path_buf();
    [beside, local.join("Programs/TaskFlex")].into_iter()
        .flat_map(|p| [p.join("taskflex.settings"), p.join("orbit.settings")])
        .find(|p| p.is_file())
}

pub fn load(path: &Path, current: &Config) -> Option<Config> {
    if path.metadata().ok()?.len() > 1024 * 1024 { return None; }
    convert(&std::fs::read_to_string(path).ok()?, current)
}

fn convert(text: &str, current: &Config) -> Option<Config> {
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    let flags: Vec<_> = lines.next()?.split(',').map(str::trim).collect();
    let has = |flag: &str| flags.contains(&flag);
    let value = |prefix: &str| flags.iter().find_map(|f| f.strip_prefix(prefix));
    if !has("hideWindows") && !has("keepWindows") && value("layout=").is_none() { return None; }
    let mut c = current.clone();
    let g = &mut c.general;
    if has("noUpdates") && !g.welcomed && g.seen_version.is_empty() {
        g.automatic_updates = false;
    }
    g.size = if has("small") { Size::Small } else if has("large") { Size::Large } else { Size::Normal };
    g.clock = if has("24h") { Clock::H24 } else { Clock::H12 };
    let b = &mut c.bar;
    b.edge = if has("top") { Edge::Top } else { Edge::Bottom };
    b.set_docked(has("docked"));
    if has("auto") { b.hide = Hide::Always; }
    b.magnify = !has("noZoom");
    b.previews = !has("noPreviews");
    b.compact_accounts = has("compactAccounts");
    b.alignment = if has("Left") { 1 } else if has("Right") { 2 } else { 0 };
    b.layout = match value("layout=") {
        Some("Split") => BarLayout::Split, Some("Dock") => BarLayout::Dock,
        Some("Tiles") => BarLayout::Tiles, Some("Matte") => BarLayout::Matte,
        _ => BarLayout::Stack,
    };
    c.search.list = has("List");
    c.search.tall = has("Tall");
    c.search.position = if has("Side") { 3 } else if has("Middle") { 2 } else { 1 };
    c.search.recent = has("recent");
    c.search.widgets = !has("noStartWidgets");
    c.look.theme = if has("light") { Theme::Light } else { Theme::Dark };
    c.look.set_effect(match value("finish=") {
        Some("Transparent") => Finish::Transparent,
        Some("Solid") => Finish::Solid,
        Some("Brushed metal") => Finish::BrushedMetal,
        _ => Finish::Glass,
    });
    if let Some(n) = value("transparency=").and_then(|s| s.parse::<u8>().ok()) { c.look.bar_transparency = n as f32 / 100.0; }
    if let Some(n) = value("popup=").and_then(|s| s.parse::<u8>().ok()) { c.look.panel_transparency = n as f32 / 100.0; }

    let rows: Vec<_> = lines.map(str::trim).collect();
    let mut names: Vec<_> = rows.iter().filter_map(|l| l.strip_prefix('+')).collect();
    let pins: Vec<_> = rows.iter().filter(|s| {
        let p = Path::new(s);
        p.is_absolute() && p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("exe") || e.eq_ignore_ascii_case("lnk"))
    }).map(|s| s.to_string()).collect();
    if !pins.is_empty() { b.pins = Some(pins); b.collapse_apps = false; }
    let zones: std::collections::HashMap<_,_> = rows.iter().filter_map(|s| s.strip_prefix('@')?.split_once('|')).collect();
    let zone = |name: &str| match zones.get(name).copied() {
        Some("Left" | "Stack") => 0,
        Some("Center") => 1,
        Some("Right") => 2,
        _ if name == "Apps" => 1,
        _ if matches!(name, "ChatGPT Usage" | "Pomodoro") || name.starts_with("Now Playing") => 0,
        _ => 2,
    };
    if !names.is_empty() {
        if !names.contains(&"Apps") { names.push("Apps"); }
        if b.layout != BarLayout::Dock { names.sort_by_key(|name| zone(name)); }
        b.order = vec![];
        let mut widgets = Vec::new();
        for name in names {
            let item = match name {
                "Apps" => { b.order.push(Island::Pill); Island::Apps }
                "Quick Toggles" => Island::Status,
                "Show Desktop" => Island::ShowDesktop,
                "Tray" => Island::Tray,
                _ => {
                    let Some(id) = flex::id(name) else { continue };
                    widgets.push(id);
                    Island::Flex(id)
                }
            };
            b.order.push(item);
        }
        b.stacks = rows.iter().filter_map(|s| s.strip_prefix('~')).map(|s|
            s.split('|').filter_map(flex::id).filter(|i| widgets.contains(i)).collect()
        ).collect();
    }
    c.repair();
    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn converts_old_layout_without_touching_new_account_or_shell_preferences() {
        let mut cfg = Config::default();
        cfg.general.replace_taskbar = false;
        cfg.home.focus_minutes = 50;
        let before = cfg.clone();
        let text = "\u{feff}light,top,small,24h,hideWindows,docked,layout=Tiles,finish=Brushed metal,popup=18,transparency=31,List,compactAccounts\r\nC:\\Tools\\Offline.lnk\r\n+Apps\r\n+CPU\r\n+RAM\r\n+Unknown\r\n+ChatGPT Usage\r\n@CPU|Left\r\n~CPU|RAM";
        let c = convert(text, &cfg).unwrap();
        assert_eq!(cfg, before);
        assert!(!c.general.replace_taskbar);
        assert_eq!(c.home.focus_minutes, 50);
        assert_eq!((c.look.theme, c.look.effect(), c.bar.layout), (Theme::Light, Finish::BrushedMetal, BarLayout::Tiles));
        assert_eq!((c.look.bar_transparency, c.look.panel_transparency), (0.31, 0.18));
        assert!(c.bar.compact_accounts && c.search.list);
        assert_eq!(c.bar.pins.unwrap(), [r"C:\Tools\Offline.lnk"]);
        assert_eq!(c.bar.stacks, [vec![flex::id("CPU").unwrap(), flex::id("RAM").unwrap()]]);
        assert!(!c.bar.order.contains(&Island::Flex(flex::id("RAM").unwrap())));
        assert!(convert("corrupt", &before).is_none());
    }
    #[test]
    fn respects_a_legacy_update_opt_out_on_initial_import_only() {
        let mut cfg = Config::default();
        let prefs = "keepWindows,noUpdates\n+Apps";
        assert!(!convert(prefs, &cfg).unwrap().general.automatic_updates);
        cfg.general.welcomed = true;
        assert!(convert(prefs, &cfg).unwrap().general.automatic_updates);
    }
}
