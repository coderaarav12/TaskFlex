//! Notifications that other apps show.
use crate::sqlite::Db;
use crate::Post;
use taskflex_core::looks::Looks;
use taskflex_core::toast::{face, lines, link, Face};
use std::collections::HashSet;
use std::ffi::CStr;
use std::fs::File;
use std::path::PathBuf;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::{Duration, SystemTime};
use windows::core::*;
use windows::UI::Notifications::Management::*;
use windows::UI::Notifications::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub id: u32,
    pub app: String,
    pub aumid: String,
    pub title: String,
    pub body: String,
    /// Seconds since 1970, UTC.
    pub at: i64,
    pub face: Option<Face>,
    /// Where a click leads, when the notification says so itself.
    pub link: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Windows does not let us read them.
    Denied,
    /// Everything there is, and which of it is new.
    All(Vec<Note>, Vec<u32>),
}
#[derive(Clone, Copy, Debug)]
pub enum Cmd {
    Look,
    Banner,
    Suppress(u32),
    Remove(u32),
    Clear,
}

/// The list that Windows itself keeps.
fn database() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Microsoft\Windows\Notifications\wpndatabase.db"))
}
type Stamp = (u64, SystemTime);
/// Changes whenever a notification comes or goes, and costs next to nothing to ask for. The time in the
/// folder lags behind, only an open file tells the real one.
fn stamp() -> Option<(Stamp, Option<Stamp>)> {
    let of = |p: PathBuf| {
        let m = File::open(p).ok()?.metadata().ok()?;
        Some((m.len(), m.modified().ok()?))
    };
    let db = database()?;
    // New entries go to a second file first, which is not always there.
    Some((of(db.clone())?, of(db.with_extension("db-wal"))))
}

/// Read them from the list that Windows itself keeps. The official way to the words of a notification brings
/// some builds of Windows 11 down, along with whoever asked, as soon as there are three of them. It also leaves
/// out the pictures. `None` when the list cannot be read or looks different than expected. `known` are those
/// from the last time.
fn read(ids: &[u32], known: &[Note]) -> Option<Vec<Note>> {
    const ONE: &CStr = c"SELECT n.Payload, h.PrimaryId, n.ArrivalTime FROM Notification n JOIN NotificationHandler h ON h.RecordId = n.HandlerId WHERE n.Id = ?1 ORDER BY n.ArrivalTime DESC LIMIT 1";
    let db = Db::open(&database()?)?;
    let mut out = vec![];
    for id in ids {
        let Some([xml, sender, at]) = db.rows(ONE, *id as i64)?.pop().and_then(|r| <[String; 3]>::try_from(r).ok()) else { continue };
        let mut lines = lines(&xml);
        let title = if lines.is_empty() { String::new() } else { lines.remove(0) };
        out.push(Note {
            id: *id,
            app: known.iter().find(|n| n.aumid == sender).map_or_else(|| crate::apps::sender_name(&sender), |n| n.app.clone()),
            aumid: sender,
            title,
            body: lines.join("\n"),
            at: at.parse::<i64>().unwrap_or(0) / 10_000_000 - 11_644_473_600,
            face: face(&xml),
            link: link(&xml),
        });
    }
    Some(out)
}
/// The official way, in case the other one stops working.
fn ask(n: &UserNotification) -> Result<Note> {
    // Windows does not say who sent it when the program was not installed as a package.
    let info = n.AppInfo().ok();
    let mut lines = vec![];
    for b in n.Notification()?.Visual()?.Bindings()? {
        for t in b.GetTextElements()? {
            let t = t.Text()?.to_string();
            if !t.trim().is_empty() {
                lines.push(t.trim().to_string());
            }
        }
    }
    let title = if lines.is_empty() { String::new() } else { lines.remove(0) };
    Ok(Note {
        id: n.Id()?,
        app: info.as_ref().and_then(|i| i.DisplayInfo().ok()?.DisplayName().ok()).map(|s| s.to_string()).unwrap_or_default(),
        aumid: info.and_then(|i| i.AppUserModelId().ok()).map(|s| s.to_string()).unwrap_or_default(),
        title,
        body: lines.join("\n"),
        at: n.CreationTime()?.UniversalTime / 10_000_000 - 11_644_473_600,
        face: None,
        link: None,
    })
}

/// Windows does not let every program take a notification off its list, so we remember what was dismissed.
struct Dismissed {
    file: PathBuf,
    all: HashSet<(u32, i64)>,
}
impl Dismissed {
    fn load(file: PathBuf) -> Dismissed {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let all = text.lines().filter_map(|l| l.split_once(' ')).filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).collect();
        Dismissed { file, all }
    }
    fn save(&self) {
        let text: String = self.all.iter().map(|(id, at)| format!("{id} {at}\n")).collect();
        let _ = taskflex_core::store::write_atomic(&self.file, text.as_bytes());
    }
    fn add(&mut self, notes: impl Iterator<Item = (u32, i64)>) {
        self.all.extend(notes);
        self.save();
    }
    /// Take out what was dismissed. Windows itself keeps none for as long as a month, but right after signing in
    /// its list can be empty for a while, so that says nothing.
    fn sift(&mut self, now: &mut Vec<Note>, time: i64) {
        let n = self.all.len();
        self.all.retain(|(_, at)| time - at < 30 * 86_400);
        if n != self.all.len() {
            self.save();
        }
        now.retain(|n| !self.all.contains(&(n.id, n.at)));
    }
}

/// `dismissed` is the file for what the user has cleared.
pub fn start(post: Post<Event>, dismissed: PathBuf) -> Sender<Cmd> {
    let (tx, rx) = channel();
    crate::util::thread("notifications", move || {
        let Ok(l) = UserNotificationListener::Current() else { return post(Event::Denied) };
        let allowed = |s: Result<UserNotificationListenerAccessStatus>| s.is_ok_and(|s| s == UserNotificationListenerAccessStatus::Allowed);
        if !allowed(l.GetAccessStatus()) && !allowed(l.RequestAccessAsync().and_then(|a| a.join())) {
            post(Event::Denied);
        }
        let mut gone = Dismissed::load(dismissed);
        let mut last: Vec<Note> = vec![];
        // What there was at the last look, words or not.
        let (mut looked, mut late): (Vec<u32>, u32) = (vec![], 0);
        let mut seen: Option<HashSet<u32>> = None;
        let mut looks = Looks::default();
        let mut retries = 0;
        // WinEvent and the listener can report the same banner in either order.
        let mut pending: Vec<(u32, std::time::Instant)> = Vec::new();
        loop {
            // The change event only works for packaged apps, so look every now and then. Every notification
            // there is costs several calls into another process, so ask first whether anything was written.
            let wait = if retries > 0 { 110 } else { 1500 };
            match rx.recv_timeout(Duration::from_millis(wait)) {
                Ok(Cmd::Banner) => {
                    retries = 3;
                    looks.again();
                }
                Ok(Cmd::Suppress(id)) => {
                    pending.retain(|(old, at)| *old != id && at.elapsed() < Duration::from_secs(1));
                    if let Some(n) = last.iter().find(|n| n.id == id) {
                        if !crate::wins::hide_matching_banner(n) {
                            pending.push((id, std::time::Instant::now()));
                        }
                    }
                    continue;
                }
                Ok(Cmd::Remove(id)) => {
                    let _ = l.RemoveNotification(id);
                    gone.add(last.iter().filter(|n| n.id == id).map(|n| (n.id, n.at)));
                    last.retain(|n| n.id != id);
                }
                Ok(Cmd::Clear) => {
                    let _ = l.ClearNotifications();
                    gone.add(last.iter().map(|n| (n.id, n.at)));
                    last.clear();
                }
                Ok(Cmd::Look) => looks.again(),
                Err(RecvTimeoutError::Timeout) if retries > 0 => {
                    retries -= 1;
                    looks.again();
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(_) => break,
            }
            pending.retain(|(id, at)| {
                at.elapsed() < Duration::from_secs(1)
                    && last.iter().find(|n| n.id == *id).is_some_and(|n| !crate::wins::hide_matching_banner(n))
            });
            // Before the look: what is written during it counts for the next one.
            if !looks.due(stamp()) {
                continue;
            }
            if !allowed(l.GetAccessStatus()) {
                looks.again();
                continue;
            }
            let Ok(list) = l.GetNotificationsAsync(NotificationKinds::Toast).and_then(|a| a.join()) else {
                looks.again();
                continue;
            };
            let ids: Vec<u32> = (&list).into_iter().filter_map(|n| n.Id().ok()).collect();
            if seen.is_some() && ids.len() == looked.len() && ids.iter().all(|i| looked.contains(i)) {
                continue;
            }
            let mut now = match read(&ids, &last) {
                Some(v) => v,
                None if late < 5 => {
                    late += 1;
                    looks.again();
                    continue;
                }
                None => list.into_iter().filter_map(|n| ask(&n).ok()).collect(),
            };
            // One that is not written down yet is there the next time. If it never is, that is that.
            late = if now.len() < ids.len() && late < 5 { late + 1 } else { 0 };
            gone.sift(&mut now, crate::util::now());
            looked = if late == 0 {
                ids
            } else {
                looks.again();
                vec![]
            };
            now.retain(|n| !n.title.is_empty() || !n.body.is_empty());
            now.sort_by_key(|n| std::cmp::Reverse(n.at));
            let ids: HashSet<u32> = now.iter().map(|n| n.id).collect();
            // What was there before we started is not news.
            let new = seen.as_ref().map_or(vec![], |s| ids.difference(s).copied().collect());
            seen = Some(ids);
            if now != last {
                last = now.clone();
                post(Event::All(now, new));
            }
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dismissed_ones_stay_away() {
        let file = std::env::temp_dir().join(format!("taskflex-dismissed-{}.txt", std::process::id()));
        let note = |id, at| Note { id, app: String::new(), aumid: String::new(), title: "a".into(), body: String::new(), at, face: None, link: None };
        Dismissed::load(file.clone()).add([(1, 10), (2, 20)].into_iter());
        // After a restart.
        let mut d = Dismissed::load(file.clone());
        let mut now = vec![note(1, 10), note(2, 99), note(3, 30)];
        d.sift(&mut now, 100);
        // A number that is used again belongs to another one.
        assert_eq!(now.iter().map(|n| n.id).collect::<Vec<_>>(), [2, 3]);
        d.sift(&mut vec![], 40 * 86_400);
        assert!(Dismissed::load(file.clone()).all.is_empty());
        let _ = std::fs::remove_file(file);
    }
}
