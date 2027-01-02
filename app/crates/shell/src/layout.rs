//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::bar;
use taskflex_compose::painter::Shared;
use taskflex_core::config::{BarLayout, Edge, Island};
use taskflex_core::layout::{fit_apps, grow, row, Item, Placed};
use taskflex_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const MARGIN: f32 = 8.0;
/// The strip kept free for the bar.
pub const STRIP: f32 = bar::PILL_H + MARGIN * 2.0;

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let mode = st.cfg.bar.layout;
    let scale = match mode {
        BarLayout::Stack => 0.5,
        BarLayout::Matte => 0.25,
        _ => 1.0,
    };
    let gap = scale
        * match st.cfg.bar.spacing {
            1 => 4.0,
            2 => 14.0,
            _ => GAP,
        };
    let mut items: Vec<_> = order.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // Keep the user's position in the order even when all favourite apps are closed.
    items.retain(|i| i.kind != Island::Tray || i.w > 0.0);
    // The apps take what the others leave.
    let tasks = st.tasks_on(ctx.monitor);
    let n = tasks.len();
    let visible = if st.cfg.bar.collapse_apps {
        tasks.iter().take_while(|t| !t.windows.is_empty() || st.cfg.bar.always_show.contains(&t.id)).count()
    } else { n };
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + gap).sum();
        let (least, room) = (10.0 + bar::SLOT, ctx.w - MARGIN * 2.0 - others);
        // Preserve space on both sides of the centered greeting. Overflow gets one slot.
        let mut budget = room;
        if mode == BarLayout::Split {
            if let (Some(p), Some(a)) = (items.iter().position(|i| i.kind == Island::Pill), items.iter().position(|i| i.kind == Island::Apps)) {
                let side = (ctx.w - items[p].w) / 2.0 - MARGIN;
                let opposite = |k: usize| k != p && (k < p) != (a < p);
                let occupied: f32 = items.iter().enumerate().filter(|(k, _)| opposite(*k)).map(|(_, i)| i.w + gap).sum();
                if occupied > side {
                    // Keep the greeting centered and preserve the outermost indicators.
                    if let Some((k, _)) = items.iter().enumerate().filter(|(k, i)| opposite(*k) && !i.kind.fixed()).min_by_key(|(k, _)| k.abs_diff(p)) {
                        items.remove(k);
                        continue;
                    }
                }
                let taken: f32 = items.iter().enumerate().filter(|(k,_)| *k != a && *k != p && !opposite(*k)).map(|(_,i)| i.w + gap).sum();
                budget = budget.min((side - taken - gap).max(least + bar::SLOT));
            }
        }
        ctx.apps = fit_apps(n, bar::SLOT, least, budget).min(visible);
        if (ctx.apps >= visible.min(4) || budget < room) && room >= least + if n>0 { bar::SLOT } else { 0.0 } {
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| far(i)).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    // At the end of the row, the button for the desktop goes to the corner, where Windows has its own. The rest stays in the middle.
    let corner = items.pop_if(|i| i.kind == Island::ShowDesktop).map(|i| Placed { kind: i.kind, x: (ctx.w - MARGIN - i.w).floor(), w: i.w });
    let mut placed = row(&items, ctx.w, gap);
    let corner = corner.filter(|c| {
        let room = placed.last().is_none_or(|p| p.x + p.w + gap <= c.x);
        if !room {
            items.push(Item { kind: c.kind, w: c.w });
            placed = row(&items, ctx.w, gap);
        }
        room
    });
    if let (Some(first), Some(last)) = (placed.first(), placed.last()) {
        let limit = corner.as_ref().map_or(ctx.w - MARGIN, |c| c.x - gap);
        let left = MARGIN - first.x;
        let right = limit - last.x - last.w;
        let dx = match st.cfg.bar.alignment {
            1 => left,
            2 => right,
            _ => 0.0,
        };
        let center = placed.iter().find(|p| p.kind == Island::Pill).map_or(0.0, |p| (ctx.w - p.w) * 0.5 - p.x);
        let count = placed.len().saturating_sub(1).max(1) as f32;
        let mut after = false;
        for (ix, p) in placed.iter_mut().enumerate() {
            p.x += match mode {
                BarLayout::Split if p.kind == Island::Pill => {
                    after = true;
                    center.round().clamp(left.min(right), right.max(left))
                }
                BarLayout::Split => {
                    if after {
                        right
                    } else {
                        left
                    }
                }
                BarLayout::Tiles => left + ((right - left) * ix as f32 / count).round(),
                _ => dx,
            };
        }
    }
    if let Some((i, s)) = grown {
        // A panel stays over its island, and one from the side opens away from the pill.
        let at = order.iter().position(|o| *o == i).unwrap_or(mid);
        let hold = match at.cmp(&mid) {
            Ordering::Less => 1.0,
            Ordering::Equal => 0.5,
            Ordering::Greater => 0.0,
        };
        placed = grow(&placed, i, s.0, hold, ctx.w, gap, MARGIN);
    }
    // Like everything next to a panel, it leaves when there is no room for both.
    placed.extend(corner.filter(|c| placed.last().is_none_or(|p| p.x + p.w + gap <= c.x)));
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let line = if bottom { ctx.h - MARGIN - bar::PILL_H / 2.0 } else { MARGIN + bar::PILL_H / 2.0 };
    let place = |p: Placed<Island>| {
        let rest = if p.kind == Island::Pill { bar::idle_height(st) } else { bar::H };
        let h = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill => bar::pill_height(st),
            _ => bar::H,
        };
        // A taller pill, with a notification, keeps to the edge of its neighbours.
        let rest = if p.kind == Island::Pill && h > rest && grown.is_none_or(|g| g.0 != p.kind) { bar::H } else { rest };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line + rest / 2.0 - h } else { line - rest / 2.0 }, p.w, h))
    };
    placed.into_iter().map(place).collect()
}

/// Keep the whole row clear, even when a notification makes the pill taller.
pub fn popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32)) -> Rect {
    let gap = if st.cfg.bar.magnify { 16.0 } else { 10.0 };
    let inset = MARGIN + bar::pill_height(st) + gap;
    let w = size.0.min((ctx.w - 2.0 * MARGIN).max(1.0));
    let h = size.1.min((ctx.h - inset - MARGIN).max(1.0));
    let x = (from.cx() - w / 2.0).clamp(MARGIN, (ctx.w - w - MARGIN).max(MARGIN));
    let y = if st.cfg.bar.edge == Edge::Bottom { ctx.h - inset - h } else { inset };
    rect(x, y, w, h)
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let bottom = ctx.h - MARGIN - bar::PILL_H;
    let y = if st.cfg.bar.edge == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(MARGIN + bar::PILL_H - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    if if bottom { y > ctx.h - STRIP } else { y < STRIP } {
        return above(st, ctx, rect(x, if bottom { ctx.h - STRIP } else { STRIP }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

/// The quick search: its line stays where it is while the list under it grows.
pub fn upper(ctx: Ctx, s: (f32, f32)) -> Rect {
    let y = (ctx.h * 0.2).min(ctx.h - s.1 - MARGIN).max(MARGIN);
    rect(((ctx.w - s.0) / 2.0).round(), y.round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskflex_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = taskflex_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn greeting_follows_the_row_except_in_split() {
        use crate::state::What;
        let sh = shared();
        let (mut ctx, mut st) = screen(1920., 1080.);
        for layout in [BarLayout::Split, BarLayout::Dock, BarLayout::Tiles, BarLayout::Stack, BarLayout::Matte] {
            st.cfg.bar.layout = layout;
            for spacing in 0..=2 {
                st.cfg.bar.spacing = spacing;
                let row = islands(&st, &sh, &mut ctx, None);
                let get = |i| row.iter().find(|(item,_)| *item == i).unwrap().1;
                let greeting = get(Island::Pill);
                let apps = get(Island::Apps);
                let radius = |i,r| crate::views::radius(&st, &What::Island(i), r);
                if layout == BarLayout::Split {
                    assert_eq!(greeting.h, bar::PILL_H);
                    assert_eq!(radius(Island::Pill, greeting), greeting.h/2.);
                } else {
                    assert_eq!((greeting.y, greeting.h), (apps.y, apps.h));
                    let mut expanded = greeting;
                    expanded.h = 62.;
                    for r in [greeting, expanded] {
                        assert_eq!(radius(Island::Pill, r), radius(Island::Apps, apps));
                    }
                }
            }
        }
    }
    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        let mut icon = taskflex_platform::tray::Icon::default();
        icon.pin_key = "app:chat:1".into();
        icon.image = Some(taskflex_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
        let shown = islands(&st, &sh, &mut ctx, None);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx, None), shown);
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
    }

    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn popovers_clear_the_bar_on_both_edges() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for edge in [Edge::Bottom, Edge::Top] {
                st.cfg.bar.edge = edge;
                let row = islands(&st, &sh, &mut ctx, None);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        let r = popover(&st, ctx, *from, size);
                        assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= MARGIN && r.bottom() <= h - MARGIN, "{r:?} on {w}x{h}");
                        for (_, island) in &row {
                            match edge {
                                Edge::Bottom => assert!(r.bottom() + 10.0 <= island.y),
                                Edge::Top => assert!(r.y >= island.bottom() + 10.0),
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn start_and_search_share_an_anchor() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.magnify = false;
        let button = rect(902.0, 1033.0, 36.0, 32.0);
        for size in [(640.0, 615.0), (800.0, 478.0)] {
            let r = popover(&st, ctx, button, size);
            assert_eq!((r.w, r.h), size);
            assert_eq!(r.cx(), button.cx());
            assert_eq!(r.bottom(), ctx.h - MARGIN - bar::PILL_H - 10.0);
        }
    }
    #[test]
    fn centered_greeting_reserves_space_for_running_apps_and_overflow() {
        let sh = shared();
        for w in [1024., 1280., 1366., 1920.] {
            let (mut ctx, mut st) = screen(w, 768.);
            st.user = "Alex Morgan".into();
            st.tasks = (0..24).map(|i| taskflex_core::tasks::Task {
                id: format!("app{i}"), pinned: true, windows: if i%3 == 0 {vec![i+1]} else {vec![]}
            }).collect();
            let row = islands(&st, &sh, &mut ctx, None);
            let pill = row.iter().find(|(i, _)| *i == Island::Pill).unwrap().1;
            assert!((pill.cx() - w/2.0).abs() <= 1.0, "{w}: {row:?}");
            assert!(row.windows(2).all(|pair| pair[0].1.right()+3.0 <= pair[1].1.x));
            assert!((1..=8).contains(&ctx.apps));
            let apps = row.iter().find(|(i, _)| *i == Island::Apps).unwrap().1;
            assert_eq!(apps.w, 10.0 + (ctx.apps+2) as f32 * bar::SLOT);
        }
    }
    #[test]
    fn the_button_for_the_desktop_goes_to_the_corner() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1536.4, 864.0);
        // In a centered dock the corner button does not displace other items.
        st.cfg.bar.layout = BarLayout::Dock;
        st.cfg.bar.order.retain(|i| *i != Island::ShowDesktop);
        let before = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.order.push(Island::ShowDesktop);
        let mut after = islands(&st, &sh, &mut ctx, None);
        let (i, r) = after.pop().unwrap();
        assert_eq!((i, r.w, r.h), (Island::ShowDesktop, bar::H, bar::H));
        assert!((ctx.w - MARGIN - 1.0..=ctx.w - MARGIN).contains(&r.right()));
        assert_eq!(after, before, "the others do not make room for it");
        // It gives way to a panel that needs its place.
        for (w, stays) in [(300.0, true), (1500.0, false)] {
            let v = islands(&st, &sh, &mut ctx, Some((Island::Pill, (w, 500.0))));
            assert_eq!(v.iter().any(|(i, _)| *i == Island::ShowDesktop), stays);
        }
        // Anywhere else, and without room to stand apart, it is one of the row.
        st.cfg.bar.order.rotate_right(1);
        let v = islands(&st, &sh, &mut ctx, None);
        assert_eq!((v[0].0, v[0].1.right() + GAP), (Island::ShowDesktop, v[1].1.x));
        st.cfg.bar.order.rotate_left(1);
        let w = before.last().unwrap().1.right() - before[0].1.x + 2.0 * MARGIN + GAP + bar::H;
        let v = islands(&st, &sh, &mut screen(w, 864.0).0, None);
        assert_eq!(v[v.len() - 2].1.right() + GAP, v[v.len() - 1].1.x);
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        // One that may stand apart from the row has a test of its own.
        st.cfg.bar.order = Island::ALL.iter().copied().filter(|i| *i != Island::ShowDesktop).collect();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn the_quick_search_keeps_its_line_in_place() {
        let ctx = screen(1920.0, 1080.0).0;
        let (line, list) = (upper(ctx, (680.0, 60.0)), upper(ctx, (680.0, 520.0)));
        assert_eq!((line.x, line.y), (list.x, list.y));
        let r = upper(screen(1024.0, 560.0).0, (680.0, 520.0));
        assert!(r.y >= MARGIN && r.bottom() <= 560.0);
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
