//! Quick search: one line in the upper part of the screen, and below it what was found, sorted by what it is.
//! It finds the same as Start does. There is nothing here until its key is pressed: no window, no timer, no list of its own.
use crate::state::*;
use crate::ui::*;
use taskflex_core::i18n::tr;
use taskflex_core::{rect, Rect};

// On a screen 1080 pixels high; see `zoom`.
const W: f32 = 600.0;
const FIELD: f32 = 52.0;
const PAD: f32 = 8.0;
const HEAD: f32 = 24.0;
const TOP: f32 = 50.0;
const ROW: f32 = 36.0;
// Everything stands in two columns: the middle of every picture, the magnifier too, and the left edge of every name.
const MID: f32 = 30.0;
const NAME: f32 = 54.0;
const EDGE: f32 = 20.0;
/// The font leaves more room above its letters than below them: how far up they go, by their size, to be in the middle.
const LIFT: f32 = 0.053;

/// It takes the same share of every screen, whatever its resolution and scaling.
pub fn zoom(ctx: Ctx) -> f32 {
    (ctx.w.min(ctx.h) / 1080.0).max(0.6)
}
/// The ends of the line are round, and stay so when the list opens.
pub fn radius(w: f32) -> f32 {
    w / W * FIELD / 2.0
}

fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}
/// What a result is listed under.
fn group(h: &Hit) -> &'static str {
    match h.kind {
        k if k == tr("App") => tr("Apps"),
        k if k == tr("File") || k == tr("Folder") => tr("Files"),
        k => k,
    }
}
/// The results in the order they are shown, by their number: the best one, then the others group by group. The groups come in the
/// order of their best answers, and nothing moves within one.
pub fn order(hits: &[Hit]) -> Vec<usize> {
    let shown = &hits[..hits.len().min(super::start::ROWS)];
    let mut v: Vec<usize> = (0..shown.len()).collect();
    let first = |i: usize| shown[1..].iter().position(|h| group(h) == group(&shown[i]));
    v.get_mut(1..).unwrap_or_default().sort_by_key(|i| first(*i));
    v
}
/// The one above or below; it stops at both ends.
pub fn step(hits: &[Hit], selected: usize, down: bool) -> usize {
    let v = order(hits);
    let at = v.iter().position(|i| *i == selected).unwrap_or(0);
    v.get(if down { at + 1 } else { at.saturating_sub(1) }).copied().unwrap_or(selected)
}
/// Is there a heading above the `n`th line?
fn heading(st: &State, order: &[usize], n: usize) -> Option<&'static str> {
    let of = |n: usize| group(&st.results[order[n]]);
    match n {
        0 => Some(tr("Top hit")),
        1 => Some(of(1)),
        _ => (of(n) != of(n - 1)).then(|| of(n)),
    }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let k = zoom(ctx);
    let w = (W * k).min(ctx.w - 24.0);
    if !searching(st) {
        return (w, FIELD * k);
    }
    let order = order(&st.results);
    let heads = (0..order.len()).filter(|n| heading(st, &order, *n).is_some()).count() as f32;
    let list = if order.is_empty() { 110.0 } else { TOP + (order.len() - 1) as f32 * ROW + heads * HEAD };
    (w, (FIELD + 1.0 + list + PAD) * k)
}

pub fn draw(ui: &mut Ui) {
    let (st, c, k) = (ui.st, ui.c, zoom(ui.ctx));
    let mut a = ui.p.area();
    let top = a.cut_top(FIELD * k);
    // The glass itself is the field.
    let s = ui.spot(top, tr("Quick search"), FIELD * k / 2.0, Act::Field(Field::Search));
    s.role = Role::Field;
    s.glow = None;
    ui.p.icon(g::SEARCH, rect(top.x + (MID - 10.0) * k, top.y, 20.0 * k, top.h), 18.0 * k, c.dim);
    let line = rect(top.x + NAME * k, top.y - k, top.w - (NAME + EDGE) * k, top.h);
    ui.edit(line, Field::Search, tr("Quick search"), 19.0 * k);
    if !searching(st) {
        return;
    }
    ui.p.fill(a.cut_top(k).inset(EDGE * k, 0.0), 0.0, c.line);
    let order = order(&st.results);
    if order.is_empty() {
        return ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
    }
    let mut a = a.inset(PAD * k, 0.0);
    for (n, i) in order.iter().enumerate() {
        if let Some(t) = heading(st, &order, n) {
            let r = a.cut_top(HEAD * k);
            ui.text(t, rect(r.x + (EDGE - PAD) * k, r.y + 5.0 * k, r.w - 20.0 * k, 17.0 * k), 11.0 * k, 600, c.dim);
        }
        row(ui, a.cut_top(if n == 0 { TOP } else { ROW } * k), *i, n == 0, k);
    }
}

fn row(ui: &mut Ui, r: Rect, i: usize, best: bool, k: f32) {
    let (st, c) = (ui.st, ui.c);
    let h = &st.results[i];
    let on = i == st.selected;
    let (text, dim) = if on { (c.on_accent, c.on_accent.alpha(0.75)) } else { (c.text, c.dim) };
    let q = r.inset(0.0, 1.0);
    if on {
        ui.p.fill(q, 10.0 * k, c.accent);
    }
    let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 10.0 * k, Act::Result(i));
    s.role = Role::Radio(on);
    s.alt = match (&h.act, &h.icon) {
        (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
        (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
        _ => Act::None,
    };
    let side = if best { 32.0 } else { 20.0 } * k;
    let pic = rect(r.x + (MID - PAD) * k - side / 2.0, q.cy() - side / 2.0, side, side);
    match &h.icon {
        IconRef::Glyph(gl) => ui.p.icon(*gl, pic, if best { 20.0 } else { 16.0 } * k, text),
        i => ui.picture(i, pic),
    }
    let mut a = rect(r.x + (NAME - PAD) * k, q.y, r.w - (NAME - PAD + 10.0) * k, q.h);
    if best {
        let sub = if h.sub.is_empty() { h.kind } else { h.sub.as_str() };
        ui.text(&h.title, rect(a.x, a.cy() - 19.0 * k, a.w, 20.0 * k), 14.0 * k, 600, text);
        return ui.text(sub, rect(a.x, a.cy() + k, a.w, 16.0 * k), 11.5 * k, 400, dim);
    }
    a.y -= 13.0 * LIFT * k;
    let w = ui.p.measure(&h.title, 13.0 * k, 400).ceil() + 1.0;
    let title = a.cut_left(w.min(a.w));
    ui.text(&h.title, title, 13.0 * k, 400, text);
    a.cut_left(10.0 * k);
    if a.w > 60.0 * k {
        // Smaller, on the same line of writing.
        ui.text(&h.sub, a.offset(0.0, 0.55 * k), 11.5 * k, 400, dim);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hit(title: &str, kind: &'static str) -> Hit {
        Hit { title: title.into(), sub: String::new(), icon: IconRef::Glyph(g::FILE), act: Act::None, kind, more: vec![], score: 0 }
    }
    #[test]
    fn the_best_comes_first_and_the_rest_in_groups() {
        assert!(order(&[]).is_empty());
        assert_eq!(step(&[], 0, true), 0);
        let hits = [hit("a", "App"), hit("b", "Settings"), hit("c", "App"), hit("d", "Folder"), hit("e", "Settings"), hit("f", "File"), hit("g", "Web"), hit("h", "App")];
        // Only as many as there is room for.
        assert_eq!(order(&hits), [0, 1, 4, 2, 3, 5, 6]);
        // The arrows follow what is seen, and stop at both ends.
        let mut at = 0;
        for next in [1, 4, 2, 3, 5, 6, 6] {
            at = step(&hits, at, true);
            assert_eq!(at, next);
        }
        assert_eq!((step(&hits, 2, false), step(&hits, 0, false)), (4, 0));
    }
    #[test]
    fn it_is_one_line_until_something_is_typed() {
        let look = taskflex_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0 };
        assert_eq!(size(&st, ctx), (W, FIELD));
        st.drafts.insert(Field::Search, taskflex_core::edit::TextBox::new("a"));
        st.results = vec![hit("a", "App"), hit("b", "App"), hit("c", "Web")];
        assert_eq!(size(&st, ctx).1, FIELD + 1.0 + TOP + 2.0 * ROW + 3.0 * HEAD + PAD);
        assert_eq!(size(&st, Ctx { w: 756.0, h: 1400.0, ..ctx }).0, 420.0);
        // The same share of the screen on all of them, on its side and with any scaling.
        let part = |w: f32, h: f32| (size(&st, Ctx { w, h, ..ctx }).0 / w.max(h) * 1000.0).round();
        for (w, h) in [(2560.0, 1440.0), (3840.0, 2160.0), (1536.0, 864.0), (1920.0 / 1.5, 1080.0 / 1.5), (1080.0, 1920.0)] {
            assert_eq!(part(w, h), part(1920.0, 1080.0), "{w}x{h}");
        }
    }
}
