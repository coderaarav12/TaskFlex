//! The first run: a short tour with live choices, also available in Settings.
use crate::state::*;
use crate::ui::*;
use taskflex_core::config::{Edge, Finish, Hide, Island, Theme};
use taskflex_core::i18n::tr;
use taskflex_core::{rect, Rect};
use std::rc::Rc;

pub const SIZE: (f32, f32) = (520.0, 440.0);

pub const LAST: u8 = 3;
pub const CHANGES: u8 = LAST + 1;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn startup(g: &taskflex_core::config::General, existing: bool) -> Option<What> {
    if g.seen_version == VERSION { return None; }
    let updating = existing || g.welcomed || !g.seen_version.is_empty();
    Some(What::Welcome(if updating { CHANGES } else { 0 }))
}

fn changes(ui: &mut Ui, mut a: Rect) {
    let c = ui.c;
    let mut foot = a.cut_bottom(40.);
    ui.button(foot.cut_right(130.), None, "Got it", Kind::Primary, Act::Close);
    ui.button(foot.cut_left(148.), Some(g::SETTINGS), "Settings", Kind::Normal, Act::Open(What::Settings(Page::General)));
    ui.text(&format!("What’s new in TaskFlex {VERSION}"), a.cut_top(36.), 24., 600, c.text);
    ui.text("Manage automatic updates in Settings → About TaskFlex.", a.cut_top(24.), 13., 400, c.dim);
    a.cut_top(10.);
    for (icon,title,detail) in [
        (g::APPS, "Stack widgets on the taskbar", "Drop one widget onto another. Separate them in Layout."),
        (g::PIN, "Keep your favorite apps visible", "Right-click an app in Start and choose Pin to taskbar."),
        (g::BRUSH, "Choose a taskbar effect", "Pick a finish in Appearance. Expand Customize for more options."),
        (g::PULSE, "See all accounts in one list", "Scroll through Plan limits. Import older connections in Accounts."),
        (g::BELL, "Notifications and floating mode", "Win + N opens notifications. Floating now turns on auto-hide."),
    ] {
        let mut line = a.cut_top(52.);
        ui.p.icon_mid(icon, line.cut_left(24.), 17., c.accent);
        line.cut_left(10.);
        line.cut_top(4.);
        ui.text(title, line.cut_top(21.), 14., 600, c.text);
        ui.text(detail, line.cut_top(20.), 12., 400, c.dim);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guide_for_new_users_changes_for_upgrades_once_per_version() {
        let mut g = taskflex_core::config::General::default();
        assert_eq!(startup(&g, false), Some(What::Welcome(0)));
        assert_eq!(startup(&g, true), Some(What::Welcome(CHANGES)));
        g.welcomed = true;
        assert_eq!(startup(&g, false), Some(What::Welcome(CHANGES)));
        g.seen_version = "1.1.0".into();
        assert_eq!(startup(&g, true), Some(What::Welcome(CHANGES)));
        g.seen_version = VERSION.into();
        assert_eq!(startup(&g, true), None);
        assert_eq!(startup(&g, false), None);
    }
}

pub fn draw(ui: &mut Ui, step: u8) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(34.0, 30.0);
    if step == CHANGES { return changes(ui, a); }
    let mut foot = a.cut_bottom(40.0);
    for i in 0..=LAST {
        let on = i == step;
        ui.p.fill(rect(foot.x + i as f32 * 14.0 + if i > step { 14.0 } else { 0.0 }, foot.cy() - 3.5, if on { 21.0 } else { 7.0 }, 7.0), 3.5, if on { c.accent } else { c.track });
    }
    let next = foot.cut_right(140.0);
    match step {
        0 => {
            mark(ui, rect(a.x, a.y, 54.0, 54.0));
            a.cut_top(74.0);
            ui.text("Welcome to TaskFlex", a.cut_top(38.0), 28.0, 600, c.text);
            a.cut_top(6.0);
            let h = ui.para("Your taskbar brings open apps, live widgets and quick controls together. Let’s make it yours.", a, 15.0, c.dim);
            a.cut_top(h + 22.0);
            for (gl, t) in [
                (g::KEYBOARD, "Press the Windows key to open Start and search."),
                (g::HOME, "Click the greeting for focus tools and background apps."),
                (g::SETTINGS, "Right-click the bar to open TaskFlex Settings."),
                (g::RESTART, "Quit TaskFlex to bring back the Windows taskbar."),
            ] {
                let mut r = a.cut_top(33.0);
                ui.p.icon(gl, r.cut_left(22.0), 16.0, c.accent);
                r.cut_left(12.0);
                ui.text(t, r, 13.5, 400, c.text);
            }
        }
        1 => {
            head(ui, &mut a, "Choose your widgets", "Find more in the Widget library. Drag to rearrange in Layout.");
            for (item, title, detail) in [
                (Island::Tokens, "AI token usage", "See local activity and connected account limits."),
                (Island::Cpu, "Processor", "Check CPU load and see which apps are busy."),
                (Island::Memory, "Memory", "Track how much RAM your apps are using."),
                (Island::Network, "Network", "Watch upload and download speeds."),
            ] {
                let id = item.stack_id().unwrap();
                let on = crate::flex::pinned(&st.cfg, id);
                let action = Act::Set(Rc::new(move |cfg| crate::flex::pin(cfg, id, !on)));
                row(ui, &mut a, title, detail, on, action);
            }
        }
        2 => {
            head(ui, &mut a, tr("How should it look?"), "Fine-tune your effect in Appearance → Customize.");
            ui.text(tr("Theme"), a.cut_top(26.0), 12.5, 600, c.dim);
            let t = st.cfg.look.theme;
            let set = |t: Theme| Act::Set(Rc::new(move |c| c.look.theme = t));
            ui.segments(
                a.cut_top(42.0),
                &[(tr("Dark").into(), t == Theme::Dark, set(Theme::Dark)), (tr("Light").into(), t == Theme::Light, set(Theme::Light)), (tr("Like Windows").into(), t == Theme::Auto, set(Theme::Auto))],
            );
            a.cut_top(14.0);
            ui.text("Taskbar effect", a.cut_top(26.0), 12.5, 600, c.dim);
            let effects = [("Glass", Finish::Glass), ("Transparent", Finish::Transparent),
                           ("Brushed metal", Finish::BrushedMetal), ("Solid", Finish::Solid)];
            ui.segments(a.cut_top(42.0), &effects.map(|(label, effect)| {
                (label.into(), st.cfg.look.effect() == effect, Act::Set(Rc::new(move |cfg| cfg.look.set_effect(effect))))
            }));
            a.cut_top(14.0);
            let columns = a.cut_top(68.0).columns(2, 16.0);
            let (mut edge, mut style) = (columns[0], columns[1]);
            ui.text("Screen edge", edge.cut_top(26.0), 12.5, 600, c.dim);
            let e = st.cfg.bar.edge;
            let set = |e: Edge| Act::Set(Rc::new(move |c| c.bar.edge = e));
            ui.segments(edge, &[(tr("Bottom").into(), e == Edge::Bottom, set(Edge::Bottom)), (tr("Top").into(), e == Edge::Top, set(Edge::Top))]);
            ui.text("Placement", style.cut_top(26.0), 12.5, 600, c.dim);
            let docked = st.cfg.bar.reserve_space;
            let dock = |v| Act::Set(Rc::new(move |cfg| cfg.bar.set_docked(v)));
            ui.segments(style, &[("Floating".into(), !docked, dock(false)), ("Docked".into(), docked, dock(true))]);
            a.cut_top(8.0);
            if !docked && st.cfg.bar.hide == Hide::Always {
                ui.text("Move to the screen edge to show the floating bar.", a.cut_top(22.0), 12.5, 400, c.dim);
            }
        }
        _ => {
            head(ui, &mut a, "Startup and shortcuts", "You can revisit this guide in Settings under About TaskFlex.");
            let g = &st.cfg.general;
            type Row<'a> = (&'a str, &'a str, bool, Act);
            let rows: [Row; 3] = [
                (tr("Replace the taskbar"), "Turn off to use the Windows taskbar instead.", g.replace_taskbar, Act::Set(Rc::new(|c| c.general.replace_taskbar ^= true))),
                (tr("Windows key and Alt+Tab"), "Use TaskFlex Start and the window switcher.", g.win_key && g.alt_tab, {
                    let on = !(g.win_key && g.alt_tab);
                    Act::Set(Rc::new(move |c| (c.general.win_key, c.general.alt_tab) = (on, on)))
                }),
                (tr("Start with Windows"), "Launch TaskFlex when you sign in.", st.autostart, Act::Autostart(!st.autostart)),
            ];
            for (t, s, on, act) in rows {
                row(ui, &mut a, t, s, on, act);
            }
        }
    }
    if step > 0 {
        ui.button(foot.cut_right(110.0).inset(6.0, 0.0), None, tr("Back"), Kind::Quiet, Act::Open(What::Welcome(step - 1)));
    }
    let (label, act) = if step < LAST {
        (tr("Continue"), Act::Open(What::Welcome(step + 1)))
    } else {
        ("Finish", Act::Close)
    };
    ui.button(next, None, label, Kind::Primary, act);
}

fn row(ui: &mut Ui, a: &mut Rect, title: &str, detail: &str, on: bool, act: Act) {
    let r = a.cut_top(62.0).inset(0.0, 4.0);
    ui.card(r);
    let q = r.inset(16.0, 0.0);
    ui.text(title, rect(q.x, q.y + 7.0, q.w - 60.0, 20.0), 13.5, 600, ui.c.text);
    ui.text(detail, rect(q.x, q.y + 27.0, q.w - 60.0, 18.0), 12.0, 400, ui.c.dim);
    ui.toggle(r, 16.0, 16.0, on, title, act);
}

fn head(ui: &mut Ui, a: &mut Rect, title: &str, sub: &str) {
    ui.text(title, a.cut_top(36.0), 24.0, 600, ui.c.text);
    ui.text(sub, a.cut_top(24.0), 13.5, 400, ui.c.dim);
    a.cut_top(18.0);
}
/// Use the same asset as the taskbar process and Settings.
pub fn mark(ui: &Ui, r: Rect) {
    let mut icons = ui.st.icons.borrow_mut();
    let logo = icons.entry("taskflex:brand".into()).or_insert_with(|| {
        let pixels = taskflex_platform::image::decode_icon(include_bytes!("../../res/TaskFlex.ico"), 128).ok()?;
        Some(taskflex_compose::Bitmap::new(pixels.w, pixels.h, pixels.bgra))
    });
    if let Some(b) = logo { ui.p.image(b, r, 0.0, 1.0); }
}
