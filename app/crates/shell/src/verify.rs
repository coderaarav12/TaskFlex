//! Text-only checks for an isolated --try shell, omitted from normal builds.
use super::*;
use serde_json::{json, Value};

impl App {
    pub fn verification_data(&self, mut data: Value) -> Value {
        if !self.run.trial || !self.run.hands_off { return data; }
        let Some(s) = self.screens.first() else { return data };
        let scroll = self.front().and_then(|(n, slot)| self.screens[n].surface(slot))
            .map_or(0., |f| f.page.test_scroll());
        data["test"] = json!({
            "side":format!("{:?}",s.side), "quiet":self.quiet(), "timer":self.st.timer.is_some(),
            "scroll":scroll, "cpu":self.panel()==Some(&What::Widget(Island::Cpu)),
            "notes":self.panel()==Some(&What::Home)&&self.st.tab==Tab::Notes,
            "pinned":self.st.tasks_on(s.m.id).first().is_some_and(|t| t.id=="fixture" && t.pinned),
            "stacking":self.st.flex.stacking.is_some(),
            "guide":matches!(self.panel(),Some(What::Welcome(_))),
            "changes":self.panel()==Some(&What::Welcome(crate::views::welcome::CHANGES)),
        });
        data
    }

    pub fn exercise(&mut self, key: &str) {
        let Some(s) = self.screens.first() else { return };
        let h = s.input;
        let point = |r: Rect| (s.m.x + (r.cx()*s.scale).round() as i32, s.m.y + (r.cy()*s.scale).round() as i32);
        let inside = (s.m.x+s.m.w/2,s.m.y+s.m.h/2);
        let act = match key {
            "resume" => { self.open_preferences(Page::General); return; }
            "startup" | "new" => {
                let mut g = self.st.cfg.general.clone();
                if key == "new" { g.welcomed = false; g.seen_version.clear(); }
                let Some(panel) = crate::views::welcome::startup(&g, key != "new") else {return};
                Act::Open(panel)
            }
            "edge" => {
                let y = if self.st.cfg.bar.edge == taskflex_core::config::Edge::Top {s.m.y} else {s.m.y+s.m.h-1};
                self.moved(h,inside.0,y);
                return;
            }
            "away" => {
                self.moved(h,inside.0,inside.1);
                self.look_around();
                return;
            }
            "drag" | "click" => {
                let (Some(a), Some(b)) = (s.island(Island::Cpu),s.island(Island::Memory)) else {return};
                let ((x,y),(dx,dy)) = (point(a),point(b));
                self.press(h,Button::Left,x,y);
                if key=="drag" { self.moved(h,dx,dy); } else { self.release(h,Button::Left,x,y); }
                return;
            }
            "drop" => {
                let Some(b) = s.island(Island::Memory) else {return};
                let (x,y) = point(b);
                self.release(h,Button::Left,x,y);
                return;
            }
            "wheel" => {
                let Some((n,slot)) = self.front() else { return };
                let Some(surface) = self.screens[n].surface(slot) else { return };
                if !matches!(surface.what, What::Widget(_)) || surface.page.out.body.is_none() { return; }
                let (x,y) = point(surface.rect);
                if self.screens[n].hit(&self.st, surface.rect.cx(), surface.rect.cy()).is_some_and(|(actual,_)| actual==slot) {
                    self.wheel(h,-240,x,y);
                }
                return;
            }
            "plans" => {
                self.st.flex.profiles = (1..=5).map(|i|format!("test{i}")).collect();
                self.st.flex.show_limits = true;
                Act::Open(What::Widget(Island::Tokens))
            }
            "notifications" => {
                // Show the tab with an empty fixture, without starting the system listener.
                self.st.cfg.home.notifications = true;
                self.key(keys::Key::Notifications);
                return;
            }
            "focus" => Act::Focus,
            "pause" => Act::TimerPause,
            "stop" => Act::TimerStop,
            "pin" => Act::Pin("fixture".into()),
            "unpin" => Act::Unpin("fixture".into()),
            "close" => {
                self.st.cfg.home.notifications = false;
                Act::Close
            },
            _ => return,
        };
        self.act(act,self.keyboard());
    }
}
