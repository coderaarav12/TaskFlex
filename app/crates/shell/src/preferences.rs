//! The TaskFlex preferences window is the only WPF surface. It never edits
//! config.toml. A change travels back to the same App::set used by the shell.
use crate::{
    app::App,
    flex,
    jobs::{self, Link, Msg},
    state::{Act, Page, Quick, State, What},
    views,
};
use serde_json::{json, Value};
use taskflex_core::{
    config::{Config, Island},
    i18n,
};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Sender};

pub struct Preferences {
    input: Sender<String>,
    pid: u32,
}

fn connect(link: Link) -> Option<Preferences> {
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let mut child = Command::new(dir.join("TaskFlex.Settings.exe")).current_dir(dir).arg("--preferences").stdin(Stdio::piped()).stdout(Stdio::piped()).creation_flags(0x08000000).spawn().ok()?;
    let pid = child.id();
    let mut input = child.stdin.take()?;
    let output = child.stdout.take()?;
    let (tx, rx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        for cmd in rx {
            if writeln!(input, "{cmd}").is_err() {
                break;
            }
        }
    });
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if let Ok(v) = serde_json::from_str(&line) {
                link.send(Msg::Preferences(v))
            }
        }
        let _ = child.wait();
        link.send(Msg::Preferences(Value::Null));
    });
    Some(Preferences { input: tx, pid })
}
fn page_title(page: Page) -> &'static str {
    match page {
        Page::General => "Taskbar",
        Page::Look => "Appearance",
        Page::Bar => "Taskbar",
        Page::Search => "Start menu",
        Page::Home => "Home panel",
        Page::Widgets => "Layout",
        Page::Library => "Widget library",
        Page::Accounts | Page::Connection(_) => "Accounts",
        Page::Alerts => "Startup and alerts",
        Page::Keys => "Shortcuts",
        Page::Privacy => "Privacy",
        Page::Feeds => "Weather and feeds",
        Page::About => "About TaskFlex",
    }
}
pub fn snapshot(st: &State, page: Option<Page>) -> Value {
    let b = &st.cfg.bar;
    let order = b
        .order
        .iter()
        .map(|island| {
            let name = views::settings::island_name(*island);
            let group = island.stack_id().map(|id| flex::group(&st.cfg, id)).unwrap_or_default();
            let title = if group.is_empty() { name.into() } else { group.iter().map(|i| flex::name(*i)).collect::<Vec<_>>().join(" / ") };
            json!({"name":title,"members":group,"memberNames":group.iter().map(|i|flex::name(*i)).collect::<Vec<_>>(),"fixed":island.fixed()})
        })
        .collect::<Vec<_>>();
    let builtins = Island::ALL.iter().filter(|x| !x.fixed()).map(|i| {
        let on = i.stack_id().map_or_else(|| b.order.contains(i), |id| flex::pinned(&st.cfg,id));
        json!({"key":i,"label":views::settings::island_name(*i),"on":on})
    }).collect::<Vec<_>>();
    let pins = st.pins().iter().map(|k| st.app_name(k)).collect::<Vec<_>>();
    let languages = i18n::locales().iter().map(|l| json!({"code":l.code,"name":l.name()})).collect::<Vec<_>>();
    let profiles = flex::accounts(&st.flex);
    let mut cfg = serde_json::to_value(&st.cfg).unwrap();
    cfg["look"]["finish"] = json!(st.cfg.look.effect());
    cfg["feeds"]["calendars"] = json!(st.cfg.feeds.calendars.iter().map(|url| url.split('/').nth(2).unwrap_or("Calendar")).collect::<Vec<_>>());
    let mut data = json!({"cfg":cfg,"order":order,"builtins":builtins,"pins":pins,"languages":languages,
        "towns":st.towns,"dark":st.pal.dark,"trial":st.trial,"autostart":st.autostart,
        "page":page.map(page_title),"connected":st.flex.connected,"profiles":profiles,"google":st.flex.google,
        "status":st.flex.status,"target":if let Some(Page::Connection(i))=page{flex::source(i)}else{""}});
    data["readings"] = Value::Object(st.flex.values.iter().filter_map(|(k, v)| Some((k.clone(), v.get("value")?.clone()))).collect());
    data["resume"] = json!(matches!(page, Some(Page::General)));
    data["transparency"] = json!(st.look.transparency);
    data["legacyLayout"] = json!(!st.trial && crate::legacy::settings().is_some());
    data["legacyAccounts"] = json!(!st.trial && st.flex.legacy_accounts);
    data
}
fn change(c: &mut Config, path: &str, v: &Value) {
    if path == "bar.reserve_space" {
        if let Some(docked) = v.as_bool() { c.bar.set_docked(docked); }
        return;
    }
    if path == "look.finish" {
        if let Ok(effect) = serde_json::from_value(v.clone()) { c.look.set_effect(effect); }
        return;
    }
    let Some((section, key)) = path.split_once('.') else { return };
    if !matches!(section, "general" | "bar" | "look" | "home" | "alerts" | "search" | "feeds" | "weather" | "games") {
        return;
    }
    let mut value = serde_json::to_value(&*c).unwrap();
    let old = &value[section][key];
    if !matches!((old, v), (Value::Bool(_), Value::Bool(_)) | (Value::String(_), Value::String(_)) | (Value::Number(_), Value::Number(_))) {
        return;
    }
    value[section][key] = v.clone();
    if let Ok(next) = serde_json::from_value(value) {
        *c = next;
    }
}
impl App {
    pub fn open_preferences(&mut self, page: Page) -> bool {
        if self.preferences.is_none() {
            self.preferences = connect(self.link.clone());
        }
        if self.preferences.is_none() {
            return false;
        }
        self.close(false);
        self.st.autostart = crate::install::autostart();
        self.update_preferences(Some(page));
        true
    }
    pub fn update_preferences(&self, page: Option<Page>) {
        if let Some(tx) = &self.preferences {
            // The shell received the user's click. Grant only our child permission
            // to foreground its window, and never do this on background updates.
            if page.is_some() && !self.run.hands_off {
                unsafe { let _ = windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(tx.pid); }
            }
            let mut data = snapshot(&self.st, page);
            data["update"] = self.updater.snapshot();
            #[cfg(feature = "verify-ui")]
            let data = self.verification_data(data);
            let _ = tx.input.send(data.to_string());
        }
    }
    pub fn preferences_command(&mut self, msg: Value) {
        if msg.is_null() {
            self.preferences = None;
            self.st.flex.accounts_open = false;
            self.sync_widgets();
            return;
        }
        let op = msg["op"].as_str().unwrap_or_default();
        let key = msg["key"].as_str().unwrap_or_default();
        let val = &msg["value"];
        let text = val.as_str().unwrap_or_default().trim();
        let on = val.as_bool().unwrap_or(false);
        let index = key.parse::<usize>().unwrap_or(usize::MAX);
        let target = val.as_u64().map(|n| n as usize).unwrap_or(usize::MAX);
        let wid = flex::id(key);
        let act = match op {
            "set" => {
                self.set(|c| change(c, key, val));
                return;
            }
            "viewReleases" => Act::Url("https://github.com/coderaarav12/TaskFlex/releases/latest".into()),
            "checkUpdate" => return self.start_update(crate::updates::Job::Check),
            "downloadUpdate" => return self.start_update(crate::updates::Job::Fetch),
            "applyUpdate" => return self.start_update(crate::updates::Job::Apply),
            "autostart" => Act::Autostart(on),
            "guide" => Act::Open(What::Welcome(0)),
            "changes" => Act::Open(What::Welcome(views::welcome::CHANGES)),
            "importLayout" if !self.run.trial => {
                if let Some(imported) = crate::legacy::settings().and_then(|p| crate::legacy::load(&p, &self.st.cfg)) {
                    let backup = crate::app::file("before-layout-import.toml");
                    if !backup.exists() && self.st.cfg.save(&backup).is_err() {
                        self.say("Layout unchanged", "Could not back up the current settings.");
                        return;
                    }
                    self.set(|c| *c = imported);
                    self.say("Previous layout restored", "Your account connections are unchanged.");
                } else {
                    self.say("Layout unchanged", "Could not read your previous settings.");
                }
                return;
            }
            "importAccounts" if !self.run.trial => {
                self.request_widgets(json!({"cmd":"importAccounts"}));
                return;
            }
            #[cfg(feature = "verify-ui")]
            "exercise" if self.run.hands_off && self.run.trial => {
                self.exercise(key);
                self.update_preferences(None);
                return;
            }
            "testGuide" if self.run.hands_off && self.run.trial && matches!(self.panel(), Some(What::Welcome(_))) => {
                let Some((n, slot)) = self.front() else { return };
                let Some(surface) = self.screens[n].surface(slot) else { return };
                let Some(spot) = surface.page.out.spots.iter().find(|s| s.label == key) else { return };
                if matches!(spot.act, Act::Autostart(_)) { return }
                spot.act.clone()
            }
            "testReveal" if self.run.hands_off => {
                for screen in &self.screens {
                    screen.replay_reveal(&self.st, self.motion);
                }
                return;
            }
            "preview" => {
                if self.panel() != Some(&What::Start) { self.key(taskflex_platform::keys::Key::Win); }
                return;
            }
            "closePreview" if self.run.hands_off => Act::Close,
            "wallpapers" => Act::Open(What::Widget(Island::Wallpaper)),
            "tray" => Act::Open(What::Quick(Quick::Tray)),
            "tokens" => Act::Open(What::Widget(Island::Tokens)),
            "color" => {
                self.st.flex.picking_accent = true;
                Act::ColorPicker
            }
            "folder" => Act::Url(taskflex_platform::util::data_dir().to_string_lossy().into_owned()),
            "openNotifications" => Act::Flex("home:Notifications".into()),
            "touchpad" => Act::Url("ms-settings:devices-touchpad".into()),
            "notifications" => Act::Url("ms-settings:notifications".into()),
            "permission" => Act::Url("ms-settings:privacy-notifications".into()),
            "towns" if !text.is_empty() => {
                jobs::towns(&self.link, text);
                return;
            }
            "town" if index < self.st.towns.len() => Act::Town(self.st.towns[index].clone()),
            "clearTown" => {
                self.set(|c| c.weather.town = None);
                return;
            }
            "addCalendar" => {
                let s = text.replacen("webcal://", "https://", 1);
                if s.starts_with("https://") {
                    self.set(|c| {
                        if !c.feeds.calendars.contains(&s) {
                            c.feeds.calendars.push(s)
                        }
                    });
                }
                return;
            }
            "removeCalendar" => {
                self.set(|c| {
                    if index < c.feeds.calendars.len() {
                        c.feeds.calendars.remove(index);
                    }
                });
                return;
            }
            "unmute" => {
                self.set(|c| c.alerts.muted.retain(|s| s != key));
                return;
            }
            "unhide" => {
                self.set(|c| c.bar.hidden_apps.retain(|s| s != key));
                return;
            }
            "pin" if matches!(std::path::Path::new(text).extension().and_then(|v| v.to_str()).map(str::to_ascii_lowercase).as_deref(), Some("exe" | "lnk")) => Act::Pin(text.into()),
            "pinMove" | "unpin" => {
                let mut pins = self.st.pins().to_vec();
                if index >= pins.len() {
                    return;
                }
                if op == "unpin" {
                    pins.remove(index);
                } else if target < pins.len() {
                    pins.swap(index, target);
                }
                self.set(|c| c.bar.pins = Some(pins));
                return;
            }
            "move" => {
                self.set(|c| {
                    let order = &mut c.bar.order;
                    if index < order.len() && target < order.len() {
                        let item = order.remove(index);
                        order.insert(target, item);
                    }
                });
                return;
            }
            "builtin" => {
                if let Ok(island) = serde_json::from_value::<Island>(json!(key)) {
                    if !island.fixed() {
                        self.set(|c| {
                            if let Some(id) = island.stack_id() { return flex::pin(c,id,on); }
                            let b = &mut c.bar.order;
                            b.retain(|i| *i != island);
                            if on {
                                b.push(island)
                            }
                        });
                    }
                }
                return;
            }
            "widget" => {
                if let Some(i) = wid {
                    self.set(|c| flex::pin(c, i, on))
                }
                return;
            }
            "stack" => {
                if let (Some(i), Some(j)) = (wid, flex::id(text)) {
                    self.set(|c| flex::join(c, i, j))
                }
                return;
            }
            "separate" => {
                if let Some(i) = wid {
                    self.set(|c| flex::separate(c, i))
                }
                return;
            }
            "show" => {
                if let Some(i) = wid {
                    Act::Open(What::Widget(Island::Flex(i)))
                } else {
                    return;
                }
            }
            "accounts" => {
                self.st.flex.accounts_open = on;
                self.sync_widgets();
                return;
            }
            "refresh" => {
                self.widget_command("refresh");
                return;
            }
            "save" | "clear" | "login" | "logout" if wid.is_some() => {
                self.request_widgets(json!({"cmd":op,"key":key,"values":val,"profile":text}));
                return;
            }
            "quit" => Act::Quit,
            _ => return,
        };
        let at = self.keyboard();
        self.act(act, at);
        self.update_preferences(None);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_changes_the_shell_config() {
        let mut c = Config::default();
        change(&mut c, "look.theme", &json!("dark"));
        change(&mut c, "search.list", &json!(true));
        change(&mut c, "bar.edge", &json!("top"));
        change(&mut c, "bar.icon_size", &json!(29));
        change(&mut c, "home.focus_minutes", &json!(45));
        assert!(!c.look.dynamic_wallpaper);
        change(&mut c, "look.dynamic_wallpaper", &json!(true));
        assert!(c.look.dynamic_wallpaper);
        assert!(c.search.list);
        assert_eq!(c.bar.edge, taskflex_core::config::Edge::Top);
        assert_eq!(c.look.theme, taskflex_core::config::Theme::Dark);
        assert_eq!(c.bar.icon_size, 29.);
        assert_eq!(c.home.focus_minutes, 45);
    }
}
