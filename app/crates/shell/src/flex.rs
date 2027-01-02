//! TaskFlex features implemented in the TaskFlex shell. All UI is painted by
//! the same compositor. A headless helper only returns provider readings.
use crate::app::{App, Tick};
use crate::jobs::{Link, Msg};
use crate::state::{Act, Field, Page, Quick, State, Tab, What};
use crate::ui::{bytes, g, Kind, Ui};
use crate::views::{bar, topic};
use serde_json::{json, Value};
use taskflex_core::config::{Config, Island, Theme};
use taskflex_core::{rect, Rect};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

pub fn catalog() -> &'static Vec<(&'static str, &'static str)> {
    static LIST: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    LIST.get_or_init(|| {
        include_str!("../../../widgets/catalog.txt")
            .lines()
            .flat_map(|line| {
                let mut it = line.split('|');
                let cat = it.next().unwrap();
                it.map(move |key| (key, cat))
            })
            .collect()
    })
}
const BUILTINS: [&str; 8] = ["AI token usage", "Processor", "Memory", "Disks", "Network activity",
                              "Screen time", "GitHub contributions", "Wallpaper"];
pub fn name(id: u8) -> &'static str {
    if let Some(label) = BUILTINS.get(id.wrapping_sub(240) as usize) { return label; }
    catalog().get(id as usize).map_or("Widget", |p| p.0)
}
pub fn category(id: u8) -> &'static str {
    catalog().get(id as usize).map_or("", |p| p.1)
}
pub fn id(key: &str) -> Option<u8> {
    BUILTINS.iter().position(|name| *name == key).map(|n| 240 + n as u8)
        .or_else(|| catalog().iter().position(|p| p.0 == key).map(|n| n as u8))
}
pub fn source(i: u8) -> &'static str {
    let k = name(i);
    if k == "Dodo Chart" {
        "Dodo Payments"
    } else if category(i) == "Finance" {
        k.strip_suffix(" Chart").unwrap_or(k)
    } else {
        k
    }
}
pub fn fields(i: u8) -> &'static [String] {
    static ALL: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();
    ALL.get_or_init(|| serde_json::from_str(include_str!("../../../widgets/fields.json")).unwrap()).get(source(i)).map_or(&[], Vec::as_slice)
}
pub fn group(c: &Config, i: u8) -> Vec<u8> {
    c.bar.stacks.iter().find(|g| g.contains(&i)).cloned().unwrap_or_else(|| vec![i])
}
pub fn pinned(c: &Config, i: u8) -> bool {
    c.bar.order.contains(&Island::unstacked(i)) || c.bar.order.contains(&Island::Flex(group(c, i)[0]))
}
pub fn pin(c: &mut Config, i: u8, enable: bool) {
    if pinned(c, i) == enable {
        return;
    }
    let b = &mut c.bar;
    if enable {
        let n = b.order.iter().position(|s| *s == Island::Status).unwrap_or(b.order.len());
        b.order.insert(n, Island::unstacked(i));
    } else {
        if let Some(g) = b.stacks.iter_mut().find(|v| v.contains(&i)) {
            g.retain(|&v| v != i);
            if let Some(slot) = b.order.iter_mut().find(|s| **s == Island::Flex(i)) {
                *slot = Island::Flex(g[0]);
            }
        }
        b.order.retain(|s| *s != Island::Flex(i) && *s != Island::unstacked(i));
    }
}
pub fn join(c: &mut Config, src: u8, dst: u8) {
    let mut target = group(c, dst);
    let moving = group(c, src);
    if target.contains(&src) || !pinned(c, src) || !pinned(c, dst) {
        return;
    }
    c.bar.stacks.retain(|g| !g.contains(&src) && !g.contains(&dst));
    c.bar.order.retain(|i| *i != Island::Flex(moving[0]) && *i != Island::unstacked(moving[0]));
    for item in &mut c.bar.order {
        if *item == Island::unstacked(target[0]) { *item = Island::Flex(target[0]); }
    }
    target.extend(moving);
    c.bar.stacks.push(target);
}
pub fn separate(c: &mut Config, i: u8) {
    let members = group(c, i);
    if let Some(n) = c.bar.order.iter().position(|s| *s == Island::Flex(members[0])) {
        c.bar.stacks.retain(|g| !g.contains(&i));
        c.bar.order.splice(n..=n, members.into_iter().map(Island::unstacked));
    }
}
#[derive(Default)]
pub struct Readings {
    pub task_list: bool,
    pub memo: String,
    pub accounts_open: bool,
    pub picking_accent: bool,
    pub week: bool,
    pub show_limits: bool,
    pub last_pause: Option<i64>,
    history: HashMap<String, Vec<Value>>,
    pub tokens: Value,
    pub window: Option<Rect>,
    pub expanded: bool,
    pub connected: Vec<String>,
    pub profiles: Vec<String>,
    pub aliases: HashMap<String, String>,
    pub legacy_accounts: bool,
    pub google: bool,
    pub values: HashMap<String, Value>,
    pub status: String,
    pub stack_target: Option<u8>,
    pub stacking: Option<(Island, Island)>,
    current: HashMap<u8, u8>,
    paused: Option<u8>,
    pub(crate) due: HashMap<u8, Instant>,
    slides: HashMap<u8, (Instant, u8, f32)>,
    watch: Option<Instant>,
    elapsed: Duration,
    laps: Vec<String>,
}
impl Readings {
    pub fn active(&self, i: u8) -> u8 {
        self.current.get(&i).copied().unwrap_or(i)
    }
    pub fn action(&self, i: u8) -> (String, Act) {
        let active = self.active(i);
        (name(active).to_owned(), action(active))
    }
    fn watch_time(&self) -> Duration {
        self.elapsed + self.watch.map_or(Duration::ZERO, |t| t.elapsed())
    }
    fn days(&self) -> [[u64; 2]; 7] {
        let mut result = [[0; 2]; 7];
        for bins in self.tokens["sources"].as_object().into_iter().flat_map(|m| m.values()) {
            for (i, day) in result.iter_mut().enumerate() {
                for (j, count) in day.iter_mut().enumerate() {
                    *count += bins[i][j].as_u64().unwrap_or(0);
                }
            }
        }
        result
    }
    fn present(&self) -> bool {
        self.tokens["sources"].as_object().is_some_and(|m| !m.is_empty())
    }
}

fn connect(link: Link, trial: bool) -> Option<Sender<String>> {
    let dir = std::env::current_exe().ok()?.parent()?.join("widgets");
    let py = dir.join("runtime/python.exe");
    let adapter = if py.exists() && dir.join("provider.pyc").is_file() { "provider.pyc" } else { "provider.py" };
    let mut child = Command::new(if py.exists() { py } else { "python".into() })
        .current_dir(dir)
        .env("TASKFLEX_TRIAL", if trial { "1" } else { "0" })
        .args(["-B", adapter])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .creation_flags(0x08000000)
        .spawn()
        .ok()?;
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
            if let Ok(frame) = serde_json::from_str(&line) {
                link.send(Msg::Widgets(frame));
            }
        }
        let _ = child.wait();
        link.send(Msg::Widgets(json!({"closed":true})));
    });
    Some(tx)
}

pub fn action(i: u8) -> Act {
    let open = |w| Act::Toggle(w);
    let native = Island::unstacked(i);
    if !matches!(native, Island::Flex(_)) { return open(What::Widget(native)); }
    match name(i) {
        "CPU" | "Top CPU" => open(What::Widget(Island::Cpu)),
        "RAM" | "Top RAM" => open(What::Widget(Island::Memory)),
        "Storage" => open(What::Widget(Island::Disk)),
        "Network" => open(What::Widget(Island::Network)),
        "Screen Time" | "Day Timeline" => open(What::Widget(Island::ScreenTime)),
        "Wallpaper Gallery" => open(What::Widget(Island::Wallpaper)),
        "Search" | "Commands" => open(What::Find),
        "Show Desktop" => Act::ShowDesktop,
        "Tray" => open(What::Quick(Quick::Tray)),
        "Quick Toggles" | "Brightness" => open(What::Quick(Quick::Main)),
        "Audio Output" => open(What::Quick(Quick::Sound)),
        "Theme Toggle" => Act::Flex("theme".into()),
        "Do Not Disturb" => Act::Set(std::rc::Rc::new(|c| c.alerts.do_not_disturb ^= true)),
        "Recycle Bin" => Act::Url("shell:RecycleBinFolder".into()),
        "Recently Opened" => open(What::Start),
        "Screenshot Capture" => Act::Url("ms-screenclip:".into()),
        "WhatsApp" => Act::Url("whatsapp:".into()),
        "Keyboard" => Act::Url("osk.exe".into()),
        "Language" => Act::Url("ms-settings:regionlanguage".into()),
        "Todos" | "Calendar" | "Notifications" => Act::Flex(format!("home:{}", name(i))),
        "Clock" => open(What::Home),
        k if k.starts_with("Battery") => open(What::Quick(Quick::Power)),
        k if k.starts_with("Now Playing") => open(What::Home),
        _ if category(i) == "Weather" || matches!(name(i), "Clock & Weather" | "Today" | "7 Days") => open(What::Weather),
        _ => open(What::Widget(Island::Flex(i))),
    }
}
impl App {
    pub fn request_widgets(&mut self, msg: Value) {
        if self.widgets.is_none() {
            self.widgets = connect(self.link.clone(), self.run.trial);
        }
        if !self.widgets.as_ref().is_some_and(|tx| tx.send(msg.to_string()).is_ok()) {
            self.st.flex.tokens = json!({"error":true});
            self.st.flex.status = "Python provider unavailable".into();
        }
    }
    pub fn sync_widgets(&mut self) {
        let c = &self.st.cfg;
        let mut keys = vec![];
        let open = self.panel().cloned();
        if pinned(c, Island::Tokens.stack_id().unwrap()) || open == Some(What::Widget(Island::Tokens)) {
            keys.push("tokens")
        } else {
            self.st.flex.tokens = Value::Null;
        }
        let mut ids: Vec<_> = c.bar.order.iter().flat_map(|slot| if let Island::Flex(i) = slot { group(c, *i) } else { vec![] }).collect();
        if self.st.flex.accounts_open {
            keys.push("AI Limits");
        }
        if c.bar.usage_alerts || self.st.flex.accounts_open || open == Some(What::Widget(Island::Tokens)) {
            keys.push("ChatGPT Usage");
        }
        match self.panel() {
            Some(What::Widget(Island::Flex(i)) | What::Settings(Page::Connection(i))) => ids.push(*i),
            Some(What::Settings(Page::Accounts)) => keys.push("AI Limits"),
            _ => (),
        }
        for i in ids {
            if category(i) == "Hardware" || !fields(i).is_empty() || matches!(name(i), "AI Limits" | "Total Revenue" | "Microphone" | "Temperature" | "World Time" | "World Clocks" | "Language") {
                keys.push(source(i));
            }
        }
        let groups = &c.bar.stacks;
        self.st.flex.current.retain(|k, v| groups.iter().any(|g| g.first() == Some(k) && g.contains(v)));
        if !keys.is_empty() || self.widgets.is_some() {
            self.request_widgets(json!({"cmd":"sync","keys":keys}));
        }
    }
    pub fn widget_readings(&mut self, msg: Value) {
        if msg["closed"] == true {
            self.widgets = None;
            self.st.flex.tokens = json!({"error":true});
            self.st.flex.status = "Provider stopped. Check Python and refresh.".into();
        }
        if let Some(v) = msg.get("tokens") {
            self.st.flex.tokens = v.clone();
        }
        if let Some(k) = msg["key"].as_str().or_else(|| msg["saved"].as_str()) {
            if k == "ChatGPT Usage" && self.st.cfg.bar.usage_alerts {
                let low = |v: &Value| v["points"].as_array().is_some_and(|a| a.iter().any(|n| n.as_f64().is_some_and(|x| x <= 10.)));
                if !self.quiet() && low(&msg["value"]) && !self.st.flex.values.get(k).is_some_and(low) {
                    self.say("Codex usage", "10% or less remains in a plan window.");
                }
            }
            let mut data = msg["value"].clone();
            if let Some(n) = data.get("reading").filter(|n| n.is_number()) {
                let points = self.st.flex.history.entry(k.to_owned()).or_default();
                points.push(n.clone());
                if points.len() > 12 {
                    points.remove(0);
                }
                data["points"] = json!(points);
            }
            self.st.flex.values.insert(k.into(), data);
            if msg.get("saved").is_some() {
                self.st.flex.status = "Connection updated".into();
                self.sync_widgets();
            }
        }
        if let Some(s) = msg["error"].as_str() {
            self.st.flex.status = s.into();
        }
        if msg.get("connected").is_some() {
            self.st.flex.connected = serde_json::from_value(msg["connected"].clone()).unwrap_or_default();
            self.st.flex.profiles = serde_json::from_value(msg["profiles"].clone()).unwrap_or_default();
            self.st.flex.google = msg["google"] == true;
            self.st.flex.aliases = serde_json::from_value(msg["aliases"].clone()).unwrap_or_default();
            self.st.flex.legacy_accounts = msg["legacy"] == true;
            self.st.flex.status = msg["status"].as_str().unwrap_or_default().into();
        }
        self.dirty |= topic::FLEX;
    }
    fn rotate(&mut self, i: u8, d: i32) {
        let g = group(&self.st.cfg, i);
        if g.len() < 2 {
            return;
        }
        let f = &mut self.st.flex;
        let old = f.active(i);
        let at = g.iter().position(|v| *v == old).unwrap_or(0);
        f.current.insert(i, g[(at as i32 + d).rem_euclid(g.len() as i32) as usize]);
        f.due.insert(i, Instant::now() + Duration::from_secs(5));
        if self.st.look.animations {
            f.slides.insert(i, (Instant::now(), old, d as f32));
            self.after(Tick::WidgetSlide, 16);
        }
        self.dirty |= topic::FLEX;
    }
    pub fn widget_tick(&mut self) {
        self.after(Tick::Widgets, 1000);
        if self.st.cfg.bar.rotate && self.st.look.animations && self.panel().is_none() && self.shown.held.is_none() && self.screens.iter().any(|s| s.side == crate::overlay::Side::Here) {
            for g in self.st.cfg.bar.stacks.clone() {
                let i = g[0];
                let due = self.st.flex.due.entry(i).or_insert_with(|| Instant::now() + Duration::from_secs(5));
                if Instant::now() >= *due && self.st.flex.paused != Some(i) {
                    self.rotate(i, 1);
                }
            }
        }
        if self.st.flex.watch.is_some() || self.st.cfg.bar.order.iter().any(|x| matches!(x, Island::Flex(_))) {
            self.dirty |= topic::FLEX;
        }
    }
    pub fn widget_slide(&mut self) {
        self.st.flex.slides.retain(|_, v| v.0.elapsed().as_millis() < 300);
        if !self.st.flex.slides.is_empty() {
            self.after(Tick::WidgetSlide, 16);
        }
        self.dirty |= topic::FLEX;
    }
    pub fn widget_command(&mut self, command: &str) {
        let mut parts = command.split(':');
        let op = parts.next().unwrap_or("");
        let k = parts.next().unwrap_or("");
        let i = id(k);
        match op {
            "limits" => {
                self.st.flex.show_limits = true;
                self.dirty |= topic::FLEX | topic::VIEW;
            }
            "library" | "layout" | "accounts" => self.open(
                What::Settings(match op {
                    "library" => Page::Library,
                    "accounts" => Page::Accounts,
                    _ => Page::Widgets,
                }),
                None,
                None,
            ),
            "memo" => {
                let text = self.st.draft(Field::Memo).to_owned();
                if taskflex_core::store::write_atomic(&taskflex_platform::util::data_dir().join("notes.txt"), text.as_bytes()).is_ok() {
                    self.st.flex.memo = text;
                    self.set_field(None);
                } else {
                    self.say("Note", "Could not save the note");
                }
            }
            "preview" => self.open(What::Start, None, None),
            "expand" => {
                self.st.flex.expanded ^= true;
                self.st.flex.window = None;
            }
            "options" => {
                if let Some(i) = i {
                    self.open(What::Widget(Island::Flex(i)), None, None);
                }
            }
            "home" => {
                if k == "Notifications" { return self.open_notifications(); }
                self.st.tab = Tab::Todo;
                self.st.month = k == "Calendar";
                self.open(What::Home, None, None);
            }
            "theme" => {
                let dark = self.st.pal.dark;
                self.set(|c| c.look.theme = if dark { Theme::Light } else { Theme::Dark });
            }
            "pause" => self.st.flex.paused = i,
            "resume" => {
                if let Some(n) = self.st.flex.paused.take() {
                    self.st.flex.due.insert(n, Instant::now() + Duration::from_secs(5));
                }
            }
            "next" | "prev" => {
                if let Some(i) = i {
                    self.rotate(i, if op == "next" { 1 } else { -1 })
                }
            }
            "join" => {
                if let (Some(a), Some(b)) = (i, parts.next().and_then(id)) {
                    self.set(|c| join(c, a, b));
                    self.st.flex.stack_target = None;
                }
            }
            "stack" => {
                self.st.flex.stack_target = if self.st.flex.stack_target == i { None } else { i };
            }
            "refresh" => {
                self.sync_widgets();
                self.request_widgets(json!({"cmd":"refresh"}));
            }
            "watch" => {
                let f = &mut self.st.flex;
                if let Some(t) = f.watch.take() {
                    f.elapsed += t.elapsed();
                } else {
                    f.watch = Some(Instant::now());
                }
            }
            "lap" => {
                let f = &mut self.st.flex;
                f.laps.insert(0, duration(f.watch_time().as_secs()));
            }
            "reset" => {
                let f = &mut self.st.flex;
                f.watch = None;
                f.elapsed = Duration::ZERO;
                f.laps.clear();
            }
            "save" | "clear" | "login" | "logout" | "toggle" => {
                if let Some(i) = i {
                    let values: Vec<String> = fields(i).iter().enumerate().map(|(n, label)| self.st.draft(Field::Connection(n as u8, label.starts_with('*'))).to_owned()).collect();
                    self.st.drafts.retain(|f, _| !matches!(f, Field::Connection(..)));
                    self.set_field(None);
                    self.st.flex.status = if op == "login" { "Waiting for sign-in…" } else { "Updating…" }.into();
                    self.request_widgets(json!({"cmd":op,"key":source(i),"values":values,"profile":parts.next().unwrap_or("")}));
                }
            }
            _ => (),
        }
        self.dirty |= topic::VIEW | topic::FLEX;
    }
}
pub fn glyph(i: u8) -> char {
    match name(i) {
        "CPU" | "Top CPU" => g::CPU,
        "RAM" | "Top RAM" => g::MEMORY,
        "Temperature" | "CPU Temperature" | "GPU Temperature" => '\u{E9CA}',
        "GPU" => g::SCREEN,
        "GPU Memory" => g::MEMORY,
        "GPU Power" => '\u{E945}',
        "Fan Speed" => g::SPEED,
        "Network" => g::NETWORK,
        "Tray" => g::UP,
        "Quick Toggles" => g::SETTINGS,
        "Language" => g::GLOBE,
        "Keyboard" => g::KEYBOARD,
        "Brightness" => g::SUN,
        "Do Not Disturb" => g::MOON,
        "Notifications" => g::BELL,
        "Theme Toggle" => g::BRUSH,
        "Calendar" | "Date" | "Day Number" => g::CALENDAR,
        "Pomodoro" => g::FOCUS,
        "Timer" | "Stopwatch" => g::TIMER,
        "Todos" => g::TODO,
        "Notes" => g::EDIT,
        "Search" => g::SEARCH,
        "Commands" => g::PROMPT,
        "Storage" => g::DISK,
        "Screenshot Capture" => g::CAMERA,
        "Recycle Bin" => g::DELETE,
        "Show Desktop" => g::SCREEN,
        "Microphone" => g::MIC,
        "Audio Output" => g::SPEAKER,
        "Gmail" => '\u{E715}',
        "Wallpaper Gallery" => g::PICTURE,
        "Currency" => g::CALC,
        "GitHub" | "GitHub Activity" | "GitHub Overview" => g::CODE,
        k if k.starts_with("Battery") => g::BATTERY[8],
        _ => match category(i) {
            "Weather" => g::SUN,
            "Clocks" | "Productivity" => g::CLOCK,
            "Media & Audio" => g::PLAY,
            "Finance" | "Stocks" | "Analytics" => g::PULSE,
            "AI" => g::PROMPT,
            "Developer" => g::CODE,
            "Social" => g::PERSON,
            "Online & Mail" => g::GLOBE,
            _ => g::WINDOW,
        },
    }
}
fn duration(n: u64) -> String {
    if n >= 3600 {
        format!("{}:{:02}:{:02}", n / 3600, n / 60 % 60, n % 60)
    } else {
        format!("{:02}:{:02}", n / 60, n % 60)
    }
}
fn value(st: &State, i: u8) -> String {
    let key = name(i);
    let day = st.today();
    let time = st.clock(taskflex_core::date::minutes(st.now));
    let part = st.now.rem_euclid(86400) as f32 / 86400.;
    let w = &st.weather;
    match key {
        "Top CPU" | "Top RAM" => {
            let cpu = key == "Top CPU";
            let proc = st.top.iter().max_by(|a, b| if cpu { a.cpu.total_cmp(&b.cpu) } else { a.memory.cmp(&b.memory) });
            proc.map_or_else(|| "Reading…".into(), |p| format!("{}  {}", if cpu { bar::percent(p.cpu) } else { bytes(p.memory) }, p.exe.trim_end_matches(".exe")))
        }
        "CPU" => bar::percent(st.stats.cpu),
        "RAM" => bar::percent(st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32),
        "Network" => format!("↓ {}", bar::speed(st.stats.down)),
        "Storage" => st.stats.disks.first().map_or("Storage".into(), |d| bytes(d.free)),
        "Audio Output" => bar::percent(st.sound.volume),
        "Brightness" => st.screens.first().map_or("Brightness".into(), |s| bar::percent(s.level)),
        "Do Not Disturb" => {
            if st.cfg.alerts.do_not_disturb {
                "Quiet".into()
            } else {
                "Alerts".into()
            }
        }
        "Theme Toggle" => {
            if st.pal.dark {
                "Dark".into()
            } else {
                "Light".into()
            }
        }
        "Notifications" => format!("{} alerts", st.notes.len()),
        "Pomodoro" | "Timer" => {
            st.timer.as_ref().map_or_else(|| duration(if key == "Pomodoro" { st.cfg.home.focus_minutes as u64 * 60 } else { st.timer_pick.max(0) as u64 }), |t| duration(t.left().as_secs()))
        }
        "Stopwatch" => duration(st.flex.watch_time().as_secs()),
        "Todos" => format!("{} open", st.todos.iter().filter(|t| !t.done).count()),
        "Notes" if !st.flex.memo.is_empty() => st.flex.memo.clone(),
        "Day Timeline" | "Screen Time" => taskflex_core::i18n::span(st.screen.total(day)),
        "Clock" | "Flip Clock" | "Segment Clock" | "Analog Minimal" => time,
        "Day Number" => day.d.to_string(),
        "Calendar" | "Date" => format!("{} {}", taskflex_core::i18n::weekday_short(day.weekday()), day.d),
        "Day Progress" => bar::percent(part),
        "Month Progress" => bar::percent((day.d as f32 - 1. + part) / day.month_len() as f32),
        "Year Progress" => {
            let jan = taskflex_core::date::Date::new(day.y, 1, 1).days();
            bar::percent(((day.days() - jan) as f32 + part) / (taskflex_core::date::Date::new(day.y + 1, 1, 1).days() - jan) as f32)
        }
        k if k.starts_with("Battery") => st.battery.as_ref().map_or("AC".into(), |b| format!("{}%", b.percent)),
        k if k.starts_with("Now Playing") => st.track.as_ref().map_or("Media".into(), |t| t.title.clone()),
        "Clock & Weather" | "Today" => w.as_ref().map_or_else(|| time.clone(), |v| format!("{time}  {}", bar::degrees(st, v.temp))),
        "Sunrise & Sunset" => w.as_ref().map_or("Sunrise".into(), |v| v.sun.clone()),
        "Hourly" => w.as_ref().map_or("Hourly".into(), |v| v.hours.iter().take(3).map(|h| bar::degrees(st, h.1)).collect::<Vec<_>>().join("  ")),
        "7 Days" | "Today & Forecast" => w.as_ref().map_or("Forecast".into(), |v| v.days.iter().take(3).map(|h| bar::degrees(st, h.2)).collect::<Vec<_>>().join("  ")),
        _ if category(i) == "Weather" => w.as_ref().map_or("Weather".into(), |v| bar::degrees(st, v.temp)),
        _ => st.flex.values.get(source(i)).and_then(|v| v["value"].as_str()).unwrap_or(key).to_owned(),
    }
}
pub fn width(st: &State, i: u8, sh: &taskflex_compose::painter::Shared, ctx: crate::ui::Ctx) -> f32 {
    let g = group(&st.cfg, i);
    let width = g
        .iter()
        .map(|&i| match name(i) {
            _ if !matches!(Island::unstacked(i), Island::Flex(_)) => bar::size(st, sh, ctx, Island::unstacked(i)).0.ceil() as i32,
            "CPU" | "RAM" | "Timer" | "Pomodoro" | "Todos" | "Clock" | "Battery" | "Date" | "Calendar" | "Audio Output" | "Stopwatch" => 106,
            "Tray" | "Show Desktop" | "Search" | "Quick Toggles" | "Keyboard" | "Screenshot Capture" | "Recycle Bin" | "Wallpaper Gallery" => 42,
            "Temperature" | "CPU Temperature" | "GPU" | "GPU Temperature" | "GPU Memory" | "GPU Power" | "Fan Speed" => 166,
            "Flip Clock" | "Segment Clock" | "Analog Minimal" | "Battery Ring" | "Battery Core" => 110,
            "Battery Dots" | "Battery Gauge" | "Now Playing Mini" => 126,
            "Now Playing" | "Now Playing Bar" | "Notes" | "Top CPU" | "Top RAM" => 188,
            "ChatGPT Usage" if !st.cfg.bar.compact_accounts => 152 + 42 * st.flex.values.get("ChatGPT Usage").and_then(|v| v["accounts"].as_array()).map_or(0, |a| a.len().min(3)) as i32,
            _ => 152,
        })
        .max()
        .unwrap_or(128);
    width as f32 + if g.len() > 1 { 17. } else { 0. }
}
fn clock_face(ui: &Ui, mut r: Rect, key: &str) {
    let c = ui.c;
    let minutes = taskflex_core::date::minutes(ui.st.now);
    let time = ui.st.clock(minutes);
    if key == "Analog Minimal" {
        let dial = r.cut_left(44.);
        let (x, y) = (dial.cx(), dial.cy());
        ui.p.stroke(dial.center(25., 25.), 12.5, 1.5, c.dim);
        for (turns, len, ink) in [(minutes as f32 / 720., 6., c.text), (minutes as f32 / 60., 9., c.accent)] {
            let (sin, cos) = (turns * std::f32::consts::TAU).sin_cos();
            ui.p.polygon(&[(x - cos, y - sin), (x + cos, y + sin), (x + len * sin + cos, y - len * cos + sin), (x + len * sin - cos, y - len * cos - sin)], 0., ink);
        }
        ui.p.circle(x, y, 1.6, c.text);
        ui.text(&time, r, 13., 600, c.text);
        return;
    }
    let (digits, period) = time.split_once(' ').unwrap_or((&time, ""));
    let flip = key == "Flip Clock";
    let w = if period.is_empty() { 18. } else { 14. };
    let mut row = r.center(w * 4. + 12. + if period.is_empty() { 0. } else { 23. }, 24.);
    for ch in format!("{digits:0>5}").chars() {
        if ch == ':' {
            let cell = row.cut_left(8.);
            for dy in [-3., 3.] {
                ui.p.circle(cell.cx(), cell.cy() + dy, 1.3, c.accent);
            }
        } else {
            let cell = row.cut_left(w + 1.).inset(1., 0.);
            if flip {
                ui.p.fill(cell, 4., c.track);
            }
            ui.center(&ch.to_string(), cell, if flip { 15. } else { 18. }, 600, if flip { c.text } else { c.accent });
            if flip {
                ui.p.fill(rect(cell.x, cell.cy(), cell.w, 1.), 0., c.track);
            }
        }
    }
    if !period.is_empty() {
        ui.center(period, row, 10., 500, c.dim);
    }
}
fn battery_face(ui: &Ui, mut r: Rect, key: &str) {
    let c = ui.c;
    let Some(b) = &ui.st.battery else {
        ui.center("AC power", r, 13., 600, c.text);
        return;
    };
    let frac = b.percent as f32 / 100.;
    let level = if b.charging {
        taskflex_core::color::rgb(0x4ade80)
    } else if b.percent <= 15 {
        taskflex_core::color::rgb(0xfb7185)
    } else {
        c.accent
    };
    r.cut_left(10.);
    let meter = r.cut_left(r.w - 61.);
    match key {
        "Battery Ring" => ui.p.ring(meter.cx(), meter.cy(), 11., 3., frac, level, c.track),
        "Battery Core" => {
            let a = meter.center(27., 14.);
            ui.p.stroke(a, 4., 1.6, c.dim);
            ui.p.fill(rect(a.right() + 2., a.cy() - 3., 2., 6.), 1., c.dim);
            ui.p.fill(rect(a.x + 2., a.y + 2., 23. * frac, 10.), 2., level);
        }
        "Battery Dots" => {
            for j in 0..8 {
                ui.p.circle(meter.cx() + 6.5 * (j as f32 - 3.5), meter.cy(), 2.4, if frac * 8. > j as f32 { level } else { c.track });
            }
        }
        _ => {
            for j in 0..10 {
                let h = 6. + 1.4 * j as f32;
                ui.p.fill(rect(meter.cx() + 5. * (j as f32 - 4.5) - 1.7, meter.cy() + 9. - h, 3.4, h), 1.7, if frac * 10. > j as f32 { level } else { c.track });
            }
        }
    }
    r.cut_right(8.);
    ui.center(&format!("{}%", b.percent), r, 13., 600, c.text);
}
fn media_face(ui: &Ui, mut r: Rect, key: &str) {
    let c = ui.c;
    r.cut_left(9.);
    r.cut_right(10.);
    let icon = r.cut_left(27.).center(26., 26.);
    if let Some(cover) = &ui.st.cover {
        ui.p.image(&cover.1, icon, 7., 1.);
    } else {
        ui.p.icon(g::PLAY, icon, 16., c.accent);
    }
    r.cut_left(7.);
    let Some(t) = &ui.st.track else {
        ui.text("Media", r, 13., 600, c.text);
        return;
    };
    if key == "Now Playing" {
        r.cut_top(2.);
        ui.text(&t.title, r.cut_top(19.), 12.5, 600, c.text);
        ui.text(&t.artist, r.cut_top(15.), 11., 400, c.dim);
    } else if key == "Now Playing Bar" && t.duration > 0. {
        ui.text(&t.title, r.cut_top(28.), 12.5, 600, c.text);
        let mut line = r.cut_top(3.);
        ui.p.fill(line, 1.5, c.track);
        line.w *= (t.now() / t.duration).clamp(0., 1.) as f32;
        ui.p.fill(line, 1.5, c.accent);
    } else {
        ui.text(&t.title, r, 12., 600, c.text);
    }
}
fn paint_reading(ui: &mut Ui, mut r: Rect, i: u8) {
    let native = Island::unstacked(i);
    if !matches!(native, Island::Flex(_)) { return bar::stacked(ui, r, native); }
    match name(i) {
        k @ ("Flip Clock" | "Segment Clock" | "Analog Minimal") => return clock_face(ui, r, k),
        k @ ("Battery Core" | "Battery Ring" | "Battery Dots" | "Battery Gauge") => return battery_face(ui, r, k),
        k if k.starts_with("Now Playing") => return media_face(ui, r, k),
        _ => (),
    }
    let c = ui.c;
    if r.w < 50. {
        ui.p.icon(glyph(i), r, 16., c.text);
        return;
    }
    r.cut_left(12.);
    let icon = r.cut_left(18.);
    if category(i) == "AI" {
        sparkle(ui, icon);
    } else {
        ui.p.icon(glyph(i), icon, 16., c.dim);
    }
    r.cut_left(8.);
    let k = name(i);
    let val = value(ui.st, i);
    let v = ui.st.flex.values.get(source(i));
    if category(i) == "Hardware" || k == "Temperature" {
        let label = match k {
            "Temperature" => "System",
            "GPU Temperature" | "GPU" => "GPU",
            "CPU Temperature" => "CPU",
            "Fan Speed" => "Fan",
            "GPU Power" => "Power",
            _ => "VRAM",
        };
        let mut line = r;
        line.cut_right(10.);
        let current = v.and_then(|d| d["value"].as_str()).unwrap_or("…");
        if let Some(points) = v.and_then(|d| d["points"].as_array()).filter(|p| p.len() > 2 && matches!(k, "GPU" | "CPU Temperature" | "GPU Temperature")) {
            mini(ui, line.cut_right(36.).inset(2., 11.), points);
        }
        ui.text(label, line.cut_left(if label.len() <= 3 { 32. } else { 46. }), 12., 500, c.dim);
        ui.text(current, line, 13., 600, c.text);
        return;
    }
    if k == "ChatGPT Usage" && !ui.st.cfg.bar.compact_accounts {
        if let Some(accounts) = v.and_then(|v| v["accounts"].as_array()) {
            for (n, account) in accounts.iter().take(3).enumerate().rev() {
                let cell = r.cut_right(42.);
                let pct = account["points"][0].as_f64().map(|p| format!("{p:.0}%")).unwrap_or_else(|| "—".into());
                ui.center(&format!("P{}", n + 1), rect(cell.x, cell.y + 2., cell.w, 15.), 10., 500, c.dim);
                ui.center(&pct, rect(cell.x, cell.y + 15., cell.w, 21.), 12., 600, c.text);
            }
        }
    }
    if let Some(points) = v.and_then(|v| v["points"].as_array()).filter(|v| v.len() > 2) {
        mini(ui, r.cut_right(44.).inset(4., 11.), points);
    } else if !fields(i).is_empty() && val != k {
        let label = k.split_whitespace().next().unwrap_or(k);
        let n = ui.p.measure(label, 12., 400).min(56.) + 6.;
        ui.text(label, r.cut_left(n), 12., 400, c.dim);
    }
    r.cut_right(8.);
    ui.text(if k == "ChatGPT Usage" { val.trim_end_matches(" left") } else { &val }, r, 13., 600, c.text);
}
fn mini(ui: &Ui, r: Rect, points: &[Value]) {
    if points.is_empty() {
        return;
    }
    let max = points.iter().filter_map(Value::as_f64).fold(1., f64::max) as f32;
    let w = r.w / points.len().min(12) as f32;
    for (n, v) in points.iter().rev().take(12).enumerate() {
        let h = (r.h * v.as_f64().unwrap_or(0.) as f32 / max).max(2.);
        ui.p.fill(rect(r.right() - (n + 1) as f32 * w, r.bottom() - h, (w * 0.64).min(20.), h), 2., if n == 0 { ui.c.accent } else { ui.c.accent.mix(ui.c.track, 0.5) });
    }
}
pub fn face(ui: &mut Ui, mut a: Rect, i: u8) {
    let f = &ui.st.flex;
    let active = f.active(i);
    let g = group(&ui.st.cfg, i);
    if g.len() > 1 {
        let rail = a.cut_right(17.);
        if g.len() > 5 {
            ui.p.icon(g::DOWN, rail, 10., ui.c.dim);
        } else {
            for (n, &k) in g.iter().enumerate() {
                ui.p.circle(rail.x + 4., a.cy() + 5.8 * (n as f32 - (g.len() - 1) as f32 / 2.), 1.9, if k == active { ui.c.accent } else { ui.c.track });
            }
        }
    }
    let transition = f.slides.get(&i).copied();
    ui.p.clip(a);
    let mut dy = 0.;
    if let Some((start, old, dir)) = transition {
        let t = (start.elapsed().as_secs_f32() / 0.30).min(1.);
        let e = t * t * (3. - 2. * t);
        paint_reading(ui, a.offset(0., -dir * 40. * e), old);
        dy = dir * 40. * (1. - e);
    }
    paint_reading(ui, a.offset(0., dy), active);
    ui.p.unclip();
}
fn rows(st: &State, i: u8) -> Vec<String> {
    let k = name(i);
    if k == "Stopwatch" {
        return st.flex.laps.iter().enumerate().map(|(n, s)| format!("Lap {}     {s}", st.flex.laps.len() - n)).collect();
    }
    let Some(data) = st.flex.values.get(source(i)) else { return vec![] };
    let mut rows: Vec<String> = data["rows"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect();
    for a in data["accounts"].as_array().into_iter().flatten() {
        rows.push(format!("{}   {}", a["email"].as_str().unwrap_or("Profile"), a["value"].as_str().unwrap_or("Unavailable")));
    }
    rows
}
pub fn widget_panel(ui: &mut Ui, mut a: Rect, i: u8) {
    let st = ui.st;
    let c = ui.c;
    let k = name(i);
    let mut header = a.cut_top(34.);
    ui.p.icon(glyph(i), header.cut_left(24.), 17., c.accent);
    header.cut_left(8.);
    let on = pinned(&st.cfg, i);
    if group(&st.cfg, i).len() > 1 {
        ui.icon_button(header.cut_right(40.).center(32., 32.), g::UNPIN, "Separate stack",
            Act::Set(std::rc::Rc::new(move |c| separate(c, i))));
    } else {
        ui.icon_button(header.cut_right(40.).center(32., 32.), if on { g::UNPIN } else { g::PIN }, if on { "Unpin" } else { "Pin" }, Act::Set(std::rc::Rc::new(move |c| pin(c, i, !on))));
    }
    ui.icon_button(header.cut_right(40.).center(32., 32.), g::SETTINGS, "Arrange widgets", Act::Open(What::Settings(Page::Widgets)));
    ui.text(if k == "Temperature" { "System temperature" } else { k }, header, 16., 600, c.text);
    a.cut_top(10.);
    let mut foot = a.cut_bottom(34.);
    if k == "ChatGPT Usage" {
        ui.button(foot.cut_left(114.), Some(g::REFRESH), "Refresh", Kind::Normal, Act::Flex("refresh".into()));
        ui.button(foot.cut_right(130.), Some(g::PERSON), "Accounts", Kind::Normal, Act::Open(What::Settings(Page::Connection(i))));
        return plan_limits(ui, a);
    }
    ui.button(foot.cut_left(126.), Some(g::WINDOW), "Library", Kind::Normal, Act::Flex("library".into()));
    if !fields(i).is_empty() {
        ui.button(foot.cut_right(132.), Some(g::LINK), "Connection", Kind::Normal, Act::Open(What::Settings(Page::Connection(i))));
    } else if k == "Calendar" {
        ui.button(foot.cut_right(126.), Some(g::LINK), "Calendars", Kind::Normal, Act::Open(What::Settings(Page::Feeds)));
    } else if k == "Pomodoro" || k == "Timer" {
        ui.button(foot.cut_right(126.), Some(g::HOME), "Home", Kind::Normal, Act::Open(What::Home));
    } else if k == "AI Limits" {
        ui.button(foot.cut_right(126.), Some(g::PERSON), "Accounts", Kind::Normal, Act::Flex("accounts".into()));
    } else if k == "Total Revenue" {
        ui.button(foot.cut_right(126.), Some(g::PERSON), "Accounts", Kind::Normal, Act::Flex("accounts".into()));
    } else if !matches!(action(i), Act::Toggle(What::Widget(Island::Flex(_)))) {
        ui.button(foot.cut_right(126.), None, "Open", Kind::Primary, action(i));
    }
    if k == "Notes" {
        ui.field(a.cut_top(48.), Field::Memo, "Write a note", Some(g::EDIT), 14.);
        a.cut_top(12.);
        ui.button(a.cut_top(36.), None, "Save on this PC", Kind::Primary, Act::Submit(Field::Memo));
        a.cut_top(14.);
        ui.p.clip(a);
        ui.para(&st.flex.memo, a, 14., c.dim);
        ui.p.unclip();
        return;
    }
    let data = st.flex.values.get(source(i));
    let hero = a.cut_top(86.);
    ui.card(hero);
    let mut inner = hero.inset(14., 8.);
    if matches!(k, "Timer" | "Pomodoro" | "Stopwatch") {
        let dial = inner.cut_right(70.);
        let progress = if k == "Stopwatch" { st.flex.watch_time().as_secs_f32() % 60. / 60. } else { st.timer.as_ref().map_or(1., |t| t.left().as_secs_f32() / t.total.max(1) as f32) };
        ui.p.ring(dial.cx(), dial.cy(), 26., 4., progress, c.accent, c.track);
        ui.p.icon(glyph(i), dial, 19., c.accent);
    }
    if let Some(points) = data.and_then(|v| v["points"].as_array()).filter(|p| p.len() > 1) {
        mini(ui, inner.cut_right(105.).inset(3., 10.), points);
    }
    let text = value(st, i);
    let label = data.and_then(|v| v["error"].as_str()).unwrap_or_else(|| if text == k && !fields(i).is_empty() { "Connect account" } else { &text });
    ui.text(label, inner.cut_top(43.), if label.len() > 18 { 17. } else { 24. }, 600, c.text);
    let detail = match k {
        "Timer" | "Pomodoro" if st.timer.as_ref().is_some_and(|t| t.focus && t.paused.is_some()) => "Focus paused",
        "Timer" | "Pomodoro" if st.timer.as_ref().is_some_and(|t| t.focus) => "Focus · Alerts are quiet",
        "Pomodoro" => "Focus session",
        "Timer" => "Countdown",
        "Stopwatch" => "Elapsed time",
        _ => data.and_then(|v| v["detail"].as_str()).unwrap_or(category(i)),
    };
    ui.text(detail, inner, if detail.len() > 44 { 11. } else { 12.5 }, 400, c.dim);
    a.cut_top(12.);
    let controls = a.cut_top(34.);
    let buttons = match k {
        "Timer" | "Pomodoro" if st.timer.is_some() => vec![(if st.timer.as_ref().unwrap().paused.is_some() { "Resume" } else { "Pause" }, Act::TimerPause), ("Stop", Act::TimerStop)],
        "Timer" => vec![("1 min", Act::Timer(60)), ("5 min", Act::Timer(300)), ("15 min", Act::Timer(900)), ("Custom", Act::Open(What::Home))],
        "Pomodoro" => vec![("Start focus", Act::Focus), ("5 min break", Act::Timer(300)), ("Duration", Act::Open(What::Home))],
        "Stopwatch" => vec![(if st.flex.watch.is_some() { "Pause" } else { "Start" }, Act::Flex("watch".into())), ("Lap", Act::Flex("lap".into())), ("Reset", Act::Flex("reset".into()))],
        "Calendar" => vec![("Open calendar", action(i))],
        "Microphone" => vec![("Toggle microphone", Act::Flex("toggle:Microphone".into()))],
        _ if data.is_some() || !fields(i).is_empty() => vec![("Refresh", Act::Flex("refresh".into()))],
        _ => vec![("Open Home", Act::Open(What::Home))],
    };
    for (j, ((name, act), r)) in buttons.iter().zip(controls.columns(buttons.len(), 8.)).enumerate() {
        ui.button(r, None, name, if j == 0 { Kind::Primary } else { Kind::Normal }, act.clone());
    }
    a.cut_top(8.);
    a.cut_bottom(10.);
    let list = rows(st, i);
    if !list.is_empty() {
        ui.out.body = Some((a, list.len() as f32 * 32.));
    }
}
pub fn widget_body(ui: &mut Ui, mut a: Rect, i: u8) {
    if name(i) == "ChatGPT Usage" { return plan_body(ui, a); }
    for row in rows(ui.st, i) {
        ui.text(&row, a.cut_top(32.).inset(5., 0.), 13., 400, ui.c.dim);
    }
}
fn short(n: u64) -> String {
    match n {
        0..=999 => n.to_string(),
        1000..=999_999 => format!("{:.1}K", n as f64 / 1e3),
        1_000_000..=999_999_999 => format!("{:.1}M", n as f64 / 1e6),
        _ => format!("{:.1}B", n as f64 / 1e9),
    }
}

fn grouped(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn sparkle(ui: &Ui, r: Rect) {
    let star = |x: f32, y: f32, b: f32| {
        let d = b * 0.29;
        ui.p.polygon(&[(x, y - b), (x + d, y - d), (x + b, y), (x + d, y + d), (x, y + b), (x - d, y + d), (x - b, y), (x - d, y - d)], 0.95, ui.c.accent);
    };
    star(r.cx() - 1.5, r.cy() + 1.3, 7.0);
    star(r.cx() + 5.4, r.cy() - 5.6, 2.8);
}

pub fn token_face(ui: &mut Ui, mut r: Rect) {
    let f = &ui.st.flex;
    let c = ui.c;
    let total = f.days().map(|p| p[0] + p[1]);
    let peak = total.iter().copied().max().unwrap_or(0).max(1) as f32;
    r.cut_left(12.0);
    sparkle(ui, r.cut_left(18.0));
    r.cut_left(7.0);
    let compact = r.w < 100.0;
    let mut bars = r.cut_right(if compact { 6.0 } else { 52.0 });
    ui.text(&if f.present() { format!("AI {}", short(total[6])) } else { "AI tokens".into() }, r, 13.0, 600, c.text);
    if compact { return; }
    for (i, n) in total.iter().enumerate() {
        let x = bars.cut_left(5.8).x;
        let h = 3.0 + 15.0 * (*n as f32 / peak);
        ui.p.fill(
            rect(x, 29.0 - h, 3.8, h),
            1.9,
            if *n == 0 {
                c.track
            } else if i == 6 {
                c.accent
            } else {
                c.accent.mix(c.track, 0.42)
            },
        );
    }
}

/// Join readings by stable profile ID. A late refresh after sign-out must never
/// put another account's limits or email on the remaining profile.
pub fn accounts(f: &Readings) -> Vec<Value> {
    let main = f.values.get("ChatGPT Usage").unwrap_or(&Value::Null);
    std::iter::once("").chain(f.profiles.iter().map(String::as_str)).enumerate().map(|(i, key)| {
        let data = if i == 0 { main } else {
            main["accounts"].as_array().and_then(|a| a.iter().find(|r| r["profile"] == key)).unwrap_or(&Value::Null)
        };
        let label = f.aliases.get(key).cloned().unwrap_or_else(|| if i == 0 { "Default account".to_owned() } else { format!("Codex profile {i}") });
        let email = data["email"].as_str().filter(|s| !s.trim().is_empty()).unwrap_or(&label);
        let windows = data["points"].as_array().into_iter().flatten().take(2).enumerate().filter_map(|(j, p)| {
            let left = p.as_f64().filter(|x| (0.0..=100.0).contains(x))?;
            let row = data["rows"][j].as_str().unwrap_or("");
            let (title, reset) = row.split_once('·').unwrap_or((row, ""));
            let period = data["windows"][j].as_str().unwrap_or(title.trim());
            let period = if period.is_empty() { if j==0 { "Current period" } else { "Other period" } } else { period };
            Some(json!({"period":period,"left":left,"reset":reset.trim()}))
        }).collect::<Vec<_>>();
        let status = if data.is_null() {
            if f.tokens["error"] == true { "Usage unavailable" } else { "Checking limits…" }
        } else {
            data["error"].as_str().or_else(|| data["value"].as_str()).unwrap_or("Limits unavailable")
        };
        json!({"id":key,"email":email,"label":label,"status":status,"windows":windows})
    }).collect()
}

fn account_height(account: &Value) -> f32 {
    let count = account["windows"].as_array().map_or(0, Vec::len);
    let title = if account["email"] == account["label"] { 42. } else { 62. };
    title + if count == 0 { 36. } else { count as f32 * 56. + 10. }
}

fn plan_limits(ui: &mut Ui, mut a: Rect) {
    // Leave the tab switcher and Accounts button outside the shared scrolling viewport.
    a.cut_bottom(8.);
    let total = accounts(&ui.st.flex).iter().map(account_height).sum::<f32>();
    ui.out.body = Some((a, total));
}

pub fn plan_body(ui: &mut Ui, mut a: Rect) {
    let c = ui.c;
    for account in accounts(&ui.st.flex) {
        let mut card = a.cut_top(account_height(&account)).inset(2., 4.);
        ui.card(card);
        card = card.inset(12., 7.);
        let email = account["email"].as_str().unwrap();
        let label = account["label"].as_str().unwrap();
        ui.text(label, card.cut_top(20.), 14., 600, c.text);
        if email != label {
            ui.text(email, card.cut_top(20.), 12., 400, c.dim);
        }
        let windows = account["windows"].as_array().unwrap();
        if windows.is_empty() {
            ui.text(account["status"].as_str().unwrap(), card.cut_top(28.), 13., 400, c.dim);
        }
        for w in windows {
            let mut row = card.cut_top(56.);
            row.cut_top(5.);
            let mut line = row.cut_top(20.);
            let left = w["left"].as_f64().unwrap() as f32;
            let color = if left <= 10. { c.warn } else { c.accent };
            ui.right(&format!("{left:.0}% left"), line.cut_right(82.), 13., 600, color);
            ui.text(w["period"].as_str().unwrap(), line, 13., 500, c.text);
            row.cut_top(3.);
            let mut track = row.cut_top(5.);
            ui.p.fill(track, 2.5, c.track);
            track.w *= left / 100.;
            if track.w > 0. { ui.p.fill(track, 2.5_f32.min(track.w / 2.), color); }
            row.cut_top(3.);
            let reset = w["reset"].as_str().unwrap();
            ui.text(if reset.is_empty() { "Reset time unavailable" } else { reset }, row, 12., 400, c.dim);
        }
    }
}

pub fn panel(ui: &mut Ui, mut a: Rect) {
    let f = &ui.st.flex;
    let c = ui.c;
    let mut header = a.cut_top(32.0);
    sparkle(ui, header.cut_left(20.0));
    header.cut_left(9.0);
    ui.icon_button(header.cut_right(32.0), g::REFRESH, "Refresh usage", Act::Flex("refresh".into()));
    ui.text("AI token usage", header, 17.0, 600, c.text);
    a.cut_top(10.0);
    ui.segments(a.cut_top(35.0), &[
        ("Today".into(), !f.show_limits && !f.week, Act::TokenRange(false)),
        ("Last 7 days".into(), !f.show_limits && f.week, Act::TokenRange(true)),
        ("Plan limits".into(), f.show_limits, Act::Flex("limits".into())),
    ]);
    a.cut_top(12.0);
    let mut foot = a.cut_bottom(31.0);
    if f.show_limits {
        ui.button(foot.cut_right(114.0), Some(g::PERSON), "Accounts", Kind::Normal, Act::Open(What::Settings(Page::Connection(id("ChatGPT Usage").unwrap()))));
        ui.text("Codex  ·  Local reset times", foot, 12.0, 400, c.dim);
        return plan_limits(ui, a);
    }
    ui.button(foot.cut_right(114.0), Some(g::PERSON), "Accounts", crate::ui::Kind::Normal, Act::Flex("accounts".into()));
    let note = if f.tokens["skipped"].as_u64().unwrap_or(0) > 0 { "Some logs were unreadable" } else { "Local logs · cached input included" };
    ui.text(note, foot, 12.0, 400, c.dim);
    if !f.present() {
        let r = a.center(a.w, 132.0);
        let label = if f.tokens.is_null() {
            "Reading local usage…"
        } else if f.tokens["error"] == true {
            "Usage unavailable"
        } else {
            "No token activity found"
        };
        ui.center(label, rect(r.x, r.y, r.w, 40.0), 18.0, 600, c.text);
        ui.center("Codex, Claude Code and Pi sessions on this PC", rect(r.x, r.y + 40.0, r.w, 26.0), 13.0, 400, c.dim);
        ui.center(
            if f.tokens["error"] == true { "Check Python and the widget host, then refresh." } else { "Only recorded input and output tokens count." },
            rect(r.x, r.y + 66.0, r.w, 26.0),
            13.0,
            400,
            c.dim,
        );
        return;
    }
    let days = f.days();
    let from = if f.week { 0 } else { 6 };
    let sum = |i: usize| days[from..].iter().map(|d| d[i]).sum::<u64>();
    let mut hero = a.cut_top(157.0);
    ui.card(hero);
    hero = hero.inset(14.0, 10.0);
    let mut line = hero.cut_top(38.0);
    let mut labels = line.cut_right(128.0);
    ui.right(&format!("{} input", short(sum(0))), labels.cut_top(19.0), 12.5, 500, c.dim);
    ui.right(&format!("{} output", short(sum(1))), labels, 12.5, 500, c.dim);
    ui.text(&grouped(sum(0) + sum(1)), line, 26.0, 600, c.text);
    let peak = days.iter().map(|d| d[0] + d[1]).max().unwrap_or(0).max(1) as f32;
    let w = hero.w / 7.0;
    for (i, d) in days.iter().enumerate() {
        let mut col = hero.cut_left(w);
        let label = col.cut_bottom(22.0);
        let n = d[0] + d[1];
        let h = (col.h - 8.0) * n as f32 / peak;
        let color = if i >= from { c.accent } else { c.accent.mix(c.track, 0.64) };
        ui.p.fill(rect(col.cx() - 12.0, col.bottom() - h.max(3.0), 24.0, h.max(3.0)), 4.0, if n == 0 { c.track } else { color });
        ui.center(f.tokens["days"][i].as_str().unwrap_or(""), label, 12.0, if i == 6 { 600 } else { 400 }, if i == 6 { c.text } else { c.dim });
    }
    a.cut_top(8.0);
    for (key, bins) in f.tokens["sources"].as_object().into_iter().flatten().take(3) {
        let total = (from..7).map(|i| bins[i][0].as_u64().unwrap_or(0) + bins[i][1].as_u64().unwrap_or(0)).sum::<u64>();
        let mut line = a.cut_top(36.0).inset(4.0, 0.0);
        ui.p.icon(
            match key.as_str() {
                "Codex" => g::CODE,
                "Pi" => g::PROMPT,
                _ => g::PULSE,
            },
            line.cut_left(22.0),
            15.0,
            c.dim,
        );
        line.cut_left(6.0);
        ui.right(&grouped(total), line.cut_right(132.0), 13.0, 600, c.text);
        ui.text(key, line, 13.0, 400, c.text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtins_and_catalog_widgets_stack_and_separate_without_duplicates() {
        assert!(catalog().len() < 240);
        let mut c = Config::default();
        let cpu = Island::Cpu.stack_id().unwrap();
        let ram = Island::Memory.stack_id().unwrap();
        let clock = id("Clock").unwrap();
        c.bar.order = vec![Island::Cpu, Island::Memory, Island::Flex(clock)];
        join(&mut c, cpu, ram);
        c.repair();
        join(&mut c, clock, ram);
        c.repair();
        assert_eq!(group(&c, cpu), vec![ram, cpu, clock]);
        assert!(pinned(&c, cpu) && pinned(&c, ram) && pinned(&c, clock));
        assert!(!c.bar.order.contains(&Island::Cpu));
        assert!(matches!(action(cpu), Act::Toggle(What::Widget(Island::Cpu))));
        separate(&mut c, ram);
        c.repair();
        assert!(c.bar.stacks.is_empty());
        assert!(c.bar.order.contains(&Island::Cpu) && c.bar.order.contains(&Island::Memory));
        assert!(c.bar.order.contains(&Island::Flex(clock)));
        join(&mut c, cpu, ram);
        pin(&mut c, ram, false);
        c.repair();
        assert!(c.bar.order.contains(&Island::Cpu) && !pinned(&c, ram));
    }

    #[test]
    fn profile_readings_survive_reordering_and_missing_accounts() {
        let mut f = Readings::default();
        f.profiles = vec!["two".into(), "one".into(), "new".into()];
        f.values.insert("ChatGPT Usage".into(),json!({
            "email":"main@example.com", "points":[70,0], "windows":["5h","Weekly"],
            "rows":["5h · Resets 10:00","Weekly · Resets 19 May"],
            "accounts":[{"profile":"one","email":"first@example.com","error":"Unavailable"},
                        {"profile":"two","email":"second@example.com","points":[21],"windows":["3h"]}]}));
        let a = accounts(&f);
        assert_eq!(a.len(), 4);
        assert_eq!(a[0]["windows"][1]["left"], 0.0);
        assert_eq!(a[0]["windows"][1]["reset"], "Resets 19 May");
        assert_eq!(a[1]["email"], "second@example.com");
        assert_eq!(a[1]["windows"][0]["period"], "3h");
        assert_eq!(a[2]["status"], "Unavailable");
        assert_eq!(a[3]["email"], "Codex profile 3");
        assert!(a[3]["windows"].as_array().unwrap().is_empty());
    }
    #[test]
    fn grouping_survives_saving_and_unpinning_a_leader() {
        let (a, b, c) = (id("CPU").unwrap(), id("RAM").unwrap(), id("Timer").unwrap());
        let mut cfg = Config::default();
        for n in [a, b, c] {
            pin(&mut cfg, n, true);
        }
        join(&mut cfg, b, a);
        join(&mut cfg, c, a);
        cfg.repair();
        assert_eq!(group(&cfg, b), vec![a, b, c]);
        assert!(!cfg.bar.order.contains(&Island::Flex(c)));
        assert!(pinned(&cfg, b));
        let dir = std::env::temp_dir().join(format!("next-stacks-{}.toml", std::process::id()));
        cfg.save(&dir).unwrap();
        let mut saved = Config::load(&dir);
        let _ = std::fs::remove_file(dir);
        assert_eq!(cfg, saved);
        pin(&mut saved, a, false);
        saved.repair();
        assert_eq!(group(&saved, c), vec![b, c]);
        assert!(!pinned(&saved, a));
        separate(&mut saved, b);
        for n in [b, c] {
            assert!(saved.bar.order.contains(&Island::Flex(n)));
        }
    }
    #[test]
    fn catalog_has_one_unique_id_per_widget() {
        let list = catalog();
        assert_eq!(list.len(), 116);
        for (n, &(key, _)) in list.iter().enumerate() {
            assert_eq!(id(key), Some(n as u8));
            assert!(!name(n as u8).is_empty());
        }
        assert!(fields(id("ChatGPT Usage").unwrap())[0].starts_with('*'));
    }
    #[test]
    fn counters_cover_only_recorded_days() {
        let mut r = Readings::default();
        assert!(!r.present());
        r.tokens = json!({"sources":{"Codex":[[20,5]],"Pi":[[5,0],[30,1]]}});
        assert_eq!(r.days(), [[25, 5], [30, 1], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0]]);
        assert_eq!(grouped(9910020), "9,910,020");
    }
}
