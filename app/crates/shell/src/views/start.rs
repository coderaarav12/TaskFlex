//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
use taskflex_core::i18n::tr;
use taskflex_core::{rect, Rect};

const PAD: f32 = 18.0;
fn grid(st: &State) -> (usize, f32) {
    match (st.cfg.search.tall, st.cfg.search.list) {
        (true, true) => (1, 48.0),
        (true, false) => (4, 77.0),
        (false, true) => (2, 48.0),
        (false, false) => (6, 77.0),
    }
}
fn shortcuts(st: &State) -> Vec<(String, char, Act)> {
    use taskflex_core::config::Island;
    if !st.cfg.search.widgets {
        return vec![];
    }
    st.cfg
        .bar
        .order
        .iter()
        .filter_map(|i| match i {
            Island::Flex(id) => {
                let (title, act) = st.flex.action(*id);
                Some((title, crate::flex::glyph(st.flex.active(*id)), act))
            }
            Island::Tokens => Some(("AI token usage".to_owned(), g::PULSE, Act::Open(What::Widget(*i)))),
            _ => None,
        })
        .take(6)
        .collect()
}
fn shortcut_height(st: &State) -> f32 {
    match shortcuts(st).len() {
        0 => 0.0,
        n => 34.0 + n.div_ceil(2) as f32 * 42.0,
    }
}
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 202.0;
const LINE: f32 = 36.0;

/// What is pinned in Start: the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> Vec<String> {
    match &st.cfg.bar.start_pins {
        Some(p) => p.clone(),
        None => st.pins().to_vec(),
    }
}
/// The apps listed below the pins.
fn listed(st: &State) -> &[taskflex_platform::apps::App] {
    if st.cfg.search.all_apps {
        &st.apps
    } else {
        &[]
    }
}
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD);
    }
    let (cols, tile_h) = grid(st);
    let pins = pinned(st).len().div_ceil(cols).clamp(1, if st.cfg.search.list { 6 } else { 3 }) as f32;
    let recent = if st.cfg.search.recent { st.recent.len().min(6).div_ceil(2) as f32 } else { 0.0 };
    // Pins, recent files and the beginning of all apps, so that it is clear there is more below.
    let apps = if listed(st).is_empty() { 0.0 } else { 34.0 + if st.cfg.search.list { 2.0 * tile_h } else { 2.4 * tile_h } };
    let list = shortcut_height(st) + 30.0 + pins * tile_h + if recent > 0.0 { 34.0 + recent * 48.0 } else { 0.0 } + apps;
    (if st.cfg.search.tall { 402.0 } else { 640.0 }, (PAD + 48.0 + 12.0 + list + 10.0 + 40.0 + PAD).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let top = a.cut_top(48.0);
    ui.field(top, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 15.0);
    a.cut_top(12.0);
    if searching(st) {
        return results(ui, a);
    }
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    let (cols, tile_h) = grid(st);
    let list = shortcut_height(st)
        + 30.0
        + pinned(st).len().div_ceil(cols).max(1) as f32 * tile_h
        + if recent(st) > 0 { 34.0 + recent(st).div_ceil(2) as f32 * 48.0 } else { 0.0 }
        + if listed(st).is_empty() { 0.0 } else { 34.0 + listed(st).len().div_ceil(cols) as f32 * tile_h };
    ui.out.body = Some((a, list));

    let me = foot.cut_left(260.0_f32.min(foot.w - 160.0));
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    ui.p.fill(pic, 15.0, c.accent);
    let name = st.name();
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 10.0, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    let named = (30.0 + 10.0 + ui.p.measure(name, 13.0, 600) + 14.0).min(me.w);
    ui.spot(rect(me.x - 4.0, me.y + 1.0, named + 4.0, me.h - 2.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::APPS, "Widget library", Act::Flex("library".into())),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, "TaskFlex Settings", Act::Open(What::Settings(Page::General))),
    ] {
        let b = foot.cut_right(40.0).center(36.0, 36.0);
        ui.sign(gl, b, 16.0, c.dim);
        ui.spot(b, l, 18.0, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}

fn tile(ui: &mut Ui, r: Rect, id: &str) {
    let name = ui.st.app_name(id);
    let q = r.inset(4.0, 3.0);
    ui.spot(q, &name, 16.0, Act::Launch(id.into())).alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    if ui.st.cfg.search.list {
        let mut line = q.inset(10.0, 0.0);
        ui.picture(&IconRef::App(key.into()), line.cut_left(28.0).center(22.0, 22.0));
        line.cut_left(11.0);
        ui.text(&name, line, 13.0, 400, ui.c.text);
        return;
    }
    ui.picture(&IconRef::App(key.into()), rect(q.cx() - 16.0, q.y + 8.0, 32.0, 32.0));
    ui.center(&name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, ui.c.text);
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let (cols, tile_h) = grid(st);
    ui.text(tr("Pinned"), a.cut_top(30.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    let pins = pinned(st);
    if pins.is_empty() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(tile_h).inset(6.0, 0.0), 13.0, 400, c.faint);
    }
    for row in pins.chunks(cols) {
        for (id, r) in row.iter().zip(a.cut_top(tile_h).columns(cols, 0.0)) {
            tile(ui, r, id);
        }
    }
    let widgets = shortcuts(st);
    if !widgets.is_empty() {
        ui.text("Widgets", a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in widgets.chunks(2) {
            for ((title, glyph, act), r) in row.iter().zip(a.cut_top(42.0).columns(2, 6.0)) {
                ui.button(r.inset(0.0, 2.0), Some(*glyph), title, Kind::Normal, act.clone());
            }
        }
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            let line = a.cut_top(48.0);
            for (i, (name, path)) in row.iter().enumerate() {
                // The pictures begin where those of the apps above do.
                let x = line.x + line.w * (i as f32 / 2.0 + 0.5 / cols.max(4) as f32) - 20.0;
                let mut r = rect(x - 8.0, line.y + 2.0, line.x + line.w * (i + 1) as f32 / 2.0 - 6.0 - x + 8.0, line.h - 4.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(26.0).center(22.0, 22.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    // The list takes a moment after the start.
    if !listed(st).is_empty() {
        ui.text(tr("All apps"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    }
    for row in listed(st).chunks(cols) {
        for (app, r) in row.iter().zip(a.cut_top(tile_h).columns(cols, 0.0)) {
            tile(ui, r, &app.id);
        }
    }
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
        return;
    }
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 2.0);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    // The button is always lit: more room below it than between the lines.
    side.cut_top(4.0);
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(4.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}
