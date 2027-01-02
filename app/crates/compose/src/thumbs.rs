//! Live pictures of other windows, drawn by the window manager on top of everything else in ours.
use taskflex_shapes::{rect, Rect};
use std::ffi::c_void;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::LibraryLoader::*;
use windows_numerics::Matrix3x2;

type Shared = unsafe extern "system" fn(HWND, HWND, u32, *const DWM_THUMBNAIL_PROPERTIES, *mut c_void, *mut *mut c_void, *mut isize) -> HRESULT;

/// Not in the documentation, but what the system's own window switcher is made of. Without it
/// the pictures still work, only their corners are square.
fn shared() -> Option<Shared> {
    unsafe {
        let f = GetProcAddress(GetModuleHandleW(w!("dwmapi.dll")).ok()?, PCSTR(147 as _))?;
        Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, Shared>(f))
    }
}

struct Tree {
    dev: IDCompositionDesktopDevice,
    host: IDCompositionVisual2,
    _target: IDCompositionTarget,
}
impl Tree {
    /// The device is lost when the display or the graphics driver starts over.
    fn valid(&self) -> bool {
        unsafe { self.dev.cast::<IDCompositionDevice>().map_or(true, |d| d.CheckDeviceState().is_ok_and(|ok| ok.as_bool())) }
    }
}

pub struct Thumbs {
    win: HWND,
    tree: Option<Tree>,
    shown: Vec<Pic>,
    /// Fading, and until when.
    going: Vec<(Pic, Instant)>,
    /// Where the glass is heading, and the point it opened out of.
    to: (f32, f32),
    from: (f32, f32),
}

/// How new pictures come and old ones go: together with the glass they are on.
#[derive(Clone, Copy, Default)]
pub struct Coming {
    pub wait: Duration,
    pub time: Duration,
    /// They open out of this point, from this part of their size, in this time.
    pub zoom: Option<((f32, f32), f32, Duration)>,
    /// How long the ones before them take to fade.
    pub out: Duration,
}
/// The way of the glass: the point it holds on to at its goal, and where that point is until then,
/// as `(seconds, x, y)` with position and speed.
#[derive(Clone, Default)]
pub struct Path {
    pub to: (f32, f32),
    pub steps: Vec<(f32, (f32, f32), (f32, f32))>,
}

/// The same curve as `glass::ease`: how far it is, by a number that runs from 0 to 1 but is not the time.
fn bend(s: f64) -> (f64, f64) {
    let (a, b, c) = (3.0 * (1.0 - s) * (1.0 - s) * s, 3.0 * (1.0 - s) * s * s, s * s * s);
    (a * 0.16 + b * 0.3 + c, a + b + c)
}
/// How far it is at a part of its time.
fn eased(t: f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..20 {
        let m = (lo + hi) / 2.0;
        if bend(m).0 < t { lo = m } else { hi = m }
    }
    bend(lo).1
}
fn curve(t: &Tree, from: f32, to: f32, wait: Duration, time: Duration) -> Result<IDCompositionAnimation> {
    let (wait, time) = (wait.as_secs_f64(), time.as_secs_f64());
    let at = |s: f64| {
        let (x, y) = bend(s);
        (wait + time * x, from + (to - from) * y as f32)
    };
    unsafe {
        let a = t.dev.CreateAnimation()?;
        if wait > 0.0 {
            a.AddCubic(0.0, from, 0.0, 0.0, 0.0)?;
        }
        const N: usize = 12;
        for i in 0..N {
            let (p, q) = (at(i as f64 / N as f64), at((i + 1) as f64 / N as f64));
            a.AddCubic(p.0, p.1, (q.1 - p.1) / (q.0 - p.0) as f32, 0.0, 0.0)?;
        }
        a.End(wait + time, to)?;
        Ok(a)
    }
}
/// Through points with a speed each, ending at 0.
fn along(t: &Tree, steps: impl Iterator<Item = (f32, f32, f32)>) -> Result<IDCompositionAnimation> {
    unsafe {
        let a = t.dev.CreateAnimation()?;
        let mut last: Option<(f32, f32, f32)> = None;
        for q in steps {
            if let Some(p) = last {
                let h = q.0 - p.0;
                let d = (q.1 - p.1) / h;
                a.AddCubic(p.0 as f64, p.1, p.2, (3.0 * d - 2.0 * p.2 - q.2) / h, (p.2 + q.2 - 2.0 * d) / (h * h))?;
            }
            last = Some(q);
        }
        a.End(last.map_or(0.0, |l| l.0 as f64), 0.0)?;
        Ok(a)
    }
}
fn fade(t: &Tree, v: &IDCompositionVisual2, from: f32, to: f32, wait: Duration, time: Duration) -> Result<()> {
    let v: IDCompositionVisual3 = v.cast()?;
    unsafe { v.SetOpacity(&curve(t, from, to, wait, time)?) }
}
fn zoom(t: &Tree, v: &IDCompositionVisual2, at: (f32, f32), from: f32, to: f32, time: Duration) -> Result<()> {
    unsafe {
        let s = t.dev.CreateScaleTransform()?;
        s.SetCenterX2(at.0)?;
        s.SetCenterY2(at.1)?;
        let a = curve(t, from, to, Duration::ZERO, time)?;
        s.SetScaleX(&a)?;
        s.SetScaleY(&a)?;
        v.SetTransform(&s)
    }
}

struct Pic {
    source: isize,
    /// The place it was given, and the part of it that it fills.
    at: Rect,
    fills: Rect,
    id: isize,
    /// Only with rounded corners. It fades, opens up and moves as one.
    page: Option<IDCompositionVisual2>,
    /// How far it has moved since it was made.
    off: (f32, f32),
    born: Instant,
    how: Coming,
}

impl Thumbs {
    pub fn new(win: isize) -> Thumbs {
        Thumbs { win: HWND(win as _), tree: None, shown: vec![], going: vec![], to: (0.0, 0.0), from: (0.0, 0.0) }
    }
    pub fn healthy(&self) -> bool {
        self.tree.as_ref().is_none_or(Tree::valid)
    }
    /// The next picture gets a new device.
    pub fn recover(&mut self) {
        self.clear();
        self.tree = None;
    }
    fn tree(&mut self) -> Option<&Tree> {
        if self.tree.is_none() {
            self.tree = unsafe {
                (|| -> Result<Tree> {
                    let dev: IDCompositionDesktopDevice = DCompositionCreateDevice2(None)?;
                    let _target = dev.CreateTargetForHwnd(self.win, true)?;
                    let host = dev.CreateVisual()?;
                    _target.SetRoot(&host)?;
                    Ok(Tree { dev, host, _target })
                })()
                .ok()
            };
        }
        self.tree.as_ref()
    }
    fn commit(&self) {
        if let Some(t) = &self.tree {
            unsafe {
                let _ = t.dev.Commit();
            }
        }
    }
    /// Show exactly these windows at these places, in pixels of our window. Each is fitted inside its place.
    /// All of them, also those on their way out, travel along with the glass.
    pub fn show(&mut self, list: &[(isize, Rect)], radius: f32, how: Coming, path: &Path) {
        if !self.healthy() {
            self.recover();
        }
        if self.shown.len() == list.len() && self.shown.iter().zip(list).all(|(a, b)| a.source == b.0 && a.at == b.1) {
            return;
        }
        let by = (path.to.0 - self.to.0, path.to.1 - self.to.1);
        let mut old = std::mem::take(&mut self.shown);
        for (source, at) in list {
            // Starting over makes it blink, so one that has only moved is moved. Rounding to whole
            // pixels may have changed its size by one.
            let same = |p: &Pic| p.source == *source && (p.at.w - at.w).abs() < 1.5 && (p.at.h - at.h).abs() < 1.5;
            let pic = match old.iter().position(same) {
                Some(i) => {
                    let p = old.remove(i);
                    let d = (at.x - p.at.x, at.y - p.at.y);
                    Some(Pic { at: *at, ..p.moved(d) })
                }
                None => {
                    let p = self.add(*source, *at, radius, how);
                    if let (Some(Pic { page: Some(v), .. }), Some(t)) = (&p, &self.tree) {
                        if !how.time.is_zero() {
                            let _ = fade(t, v, 0.0, 1.0, how.wait, how.time);
                        }
                        if let Some((c, from, time)) = how.zoom.filter(|z| !z.2.is_zero()) {
                            let _ = zoom(t, v, c, from, 1.0, time);
                        }
                    }
                    p
                }
            };
            self.shown.extend(pic);
        }
        self.going = std::mem::take(&mut self.going).into_iter().map(|(p, t)| (p.moved(by), t)).collect();
        for p in old {
            self.let_go(p.moved(by), how.out, None);
        }
        self.to = path.to;
        if let Some((c, ..)) = how.zoom {
            self.from = c;
        }
        if let Some(t) = &self.tree {
            unsafe {
                let _ = if path.steps.len() < 2 {
                    t.host.SetOffsetX2(0.0).and_then(|_| t.host.SetOffsetY2(0.0))
                } else {
                    let x = along(t, path.steps.iter().map(|s| (s.0, s.1 .0 - path.to.0, s.2 .0)));
                    let y = along(t, path.steps.iter().map(|s| (s.0, s.1 .1 - path.to.1, s.2 .1)));
                    x.and_then(|x| t.host.SetOffsetX(&x)).and_then(|_| y).and_then(|y| t.host.SetOffsetY(&y))
                };
            }
        }
        self.commit();
    }
    /// Fade out, together with the glass if that leaves too and shrinks to this part of its size.
    pub fn leave(&mut self, time: Duration, size: Option<f32>) {
        if self.shown.is_empty() {
            return;
        }
        for p in std::mem::take(&mut self.shown) {
            self.let_go(p, time, size);
        }
        self.commit();
    }
    fn let_go(&mut self, p: Pic, time: Duration, size: Option<f32>) {
        let (Some(v), Some(t), false) = (&p.page, &self.tree, time.is_zero()) else { return self.drop_pic(p) };
        // It may not have come all the way yet.
        let since = p.born.elapsed().saturating_sub(p.how.wait).as_secs_f64();
        let now = if p.how.time.is_zero() { 1.0 } else { eased((since / p.how.time.as_secs_f64()).min(1.0)) as f32 };
        let _ = fade(t, v, now, 0.0, Duration::ZERO, time);
        if let Some(k) = size {
            let _ = zoom(t, v, (self.from.0 - p.off.0, self.from.1 - p.off.1), 1.0, k, time);
        }
        self.going.push((p, Instant::now() + time));
    }
    /// Take away what has faded. Returns when to look again.
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        if self.going.iter().any(|g| now >= g.1) {
            let (gone, still): (Vec<_>, Vec<_>) = std::mem::take(&mut self.going).into_iter().partition(|g| now >= g.1);
            self.going = still;
            for (p, _) in gone {
                self.drop_pic(p);
            }
            self.commit();
        }
        self.going.iter().map(|g| g.1).min()
    }
    /// Take all away at once.
    pub fn clear(&mut self) {
        if self.shown.is_empty() && self.going.is_empty() {
            return;
        }
        for p in std::mem::take(&mut self.shown).into_iter().chain(std::mem::take(&mut self.going).into_iter().map(|g| g.0)) {
            self.drop_pic(p);
        }
        self.commit();
    }
    fn drop_pic(&self, p: Pic) {
        unsafe {
            let _ = DwmUnregisterThumbnail(p.id);
            if let (Some(v), Some(t)) = (p.page, &self.tree) {
                let _ = t.host.RemoveVisual(&v);
            }
        }
    }
    fn add(&mut self, src: isize, at: Rect, radius: f32, how: Coming) -> Option<Pic> {
        let win = self.win;
        let source = HWND(src as _);
        unsafe {
            let plain = DwmRegisterThumbnail(win, source).ok()?;
            let size = DwmQueryThumbnailSourceSize(plain).unwrap_or_default();
            if size.cx <= 0 || size.cy <= 0 {
                let _ = DwmUnregisterThumbnail(plain);
                return None;
            }
            let (w, h) = (size.cx as f32, size.cy as f32);
            let k = (at.w / w).min(at.h / h).min(1.0);
            let q = at.center((w * k).round(), (h * k).round());
            let q = rect(q.x.round(), q.y.round(), q.w, q.h);
            let whole = RECT { left: 0, top: 0, right: size.cx, bottom: size.cy };
            if let (Some(f), Some(t)) = (shared(), self.tree()) {
                const ENABLE_3D: u32 = 0x400_0000;
                let p = DWM_THUMBNAIL_PROPERTIES {
                    dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_OPACITY | ENABLE_3D,
                    rcDestination: whole,
                    rcSource: whole,
                    opacity: 255,
                    fVisible: true.into(),
                    ..Default::default()
                };
                let (mut v, mut id) = (std::ptr::null_mut(), 0isize);
                if f(win, source, 2, &p, t.dev.as_raw(), &mut v, &mut id).is_ok() && !v.is_null() {
                    let v = IUnknown::from_raw(v);
                    let k = scale((w, h), at);
                    let all = at.center(w * k, h * k);
                    let (x, y) = (all.x.max(at.x).round(), all.y.max(at.y).round());
                    let seen = rect(x, y, all.right().min(at.right()).round() - x, all.bottom().min(at.bottom()).round() - y);
                    if let Ok(page) = place(t, &v, all, seen, k, radius) {
                        let _ = DwmUnregisterThumbnail(plain);
                        return Some(Pic { source: src, at, fills: all, id, page: Some(page), off: (0.0, 0.0), born: Instant::now(), how });
                    }
                    let _ = DwmUnregisterThumbnail(id);
                }
            }
            let p = Pic { source: src, at, fills: q, id: plain, page: None, off: (0.0, 0.0), born: Instant::now(), how };
            p.put();
            Some(p)
        }
    }
}

impl Pic {
    fn moved(mut self, by: (f32, f32)) -> Pic {
        self.fills = self.fills.offset(by.0, by.1);
        self.off = (self.off.0 + by.0, self.off.1 + by.1);
        self.put();
        self
    }
    fn put(&self) {
        let q = self.fills;
        unsafe {
            let _ = match &self.page {
                Some(v) => v.SetOffsetX2(self.off.0).and_then(|_| v.SetOffsetY2(self.off.1)),
                None => {
                    let to = RECT { left: q.x as i32, top: q.y as i32, right: q.right() as i32, bottom: q.bottom() as i32 };
                    let p = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION, rcDestination: to, fVisible: true.into(), ..Default::default() };
                    DwmUpdateThumbnailProperties(self.id, &p)
                }
            };
        }
    }
}

/// How large a window is shown. One with nearly the shape of its place fills it and loses a little at
/// the edges, so that no strips stay empty beside it. Any other is shown whole.
fn scale((w, h): (f32, f32), at: Rect) -> f32 {
    let (x, y) = (at.w / w, at.h / h);
    let (fit, fill) = (x.min(y), x.max(y));
    if fill <= 1.0 && fill <= fit * 1.3 {
        fill
    } else {
        fit.min(1.0)
    }
}

/// `at` is where all of the window would be, `seen` the part of that which is shown.
fn place(t: &Tree, v: &IUnknown, at: Rect, seen: Rect, k: f32, radius: f32) -> Result<IDCompositionVisual2> {
    unsafe {
        let v: IDCompositionVisual2 = v.cast()?;
        let clip = t.dev.CreateRectangleClip()?;
        clip.SetLeft2((seen.x - at.x) / k)?;
        clip.SetTop2((seen.y - at.y) / k)?;
        clip.SetRight2((seen.right() - at.x) / k)?;
        clip.SetBottom2((seen.bottom() - at.y) / k)?;
        let q = radius / k;
        clip.SetTopLeftRadiusX2(q)?;
        clip.SetTopLeftRadiusY2(q)?;
        clip.SetTopRightRadiusX2(q)?;
        clip.SetTopRightRadiusY2(q)?;
        clip.SetBottomLeftRadiusX2(q)?;
        clip.SetBottomLeftRadiusY2(q)?;
        clip.SetBottomRightRadiusX2(q)?;
        clip.SetBottomRightRadiusY2(q)?;
        let page = t.dev.CreateVisual()?;
        page.SetTransform2(&Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: at.x, M32: at.y })?;
        page.SetClip(&clip)?;
        page.AddVisual(&v, false, None)?;
        // Its size stays; what moves is the visual around it.
        let all = t.dev.CreateVisual()?;
        all.AddVisual(&page, false, None)?;
        t.host.AddVisual(&all, false, None)?;
        Ok(all)
    }
}

impl Drop for Thumbs {
    fn drop(&mut self) {
        self.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::*;

    #[test]
    fn a_picture_leaves_no_strips_unless_it_would_lose_much() {
        let at = rect(0.0, 0.0, 214.0, 128.0);
        for w in [(1920.0, 1032.0), (1920.0, 1080.0), (1280.0, 800.0)] {
            let k = scale(w, at);
            assert!(w.0 * k >= 213.9 && w.1 * k >= 127.9, "{w:?}");
        }
        let k = scale((400.0, 900.0), at);
        assert!((900.0 * k - 128.0).abs() < 0.1);
        assert_eq!(scale((100.0, 60.0), at), 1.0);
    }

    #[test]
    fn the_curve_starts_fast_and_arrives() {
        assert!(eased(0.0) < 0.001 && eased(1.0) > 0.999);
        assert!(eased(0.3) > 0.7);
    }

    #[test]
    fn pictures_can_fade_and_open_up() {
        unsafe {
            let w = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP, w!("STATIC"), w!(""), WS_POPUP, 0, 0, 10, 10, None, None, None, None).unwrap();
            let mut all = Thumbs::new(w.0 as _);
            let t = all.tree().unwrap();
            let v = t.dev.CreateVisual().unwrap();
            fade(t, &v, 0.0, 1.0, Duration::from_millis(40), Duration::from_millis(140)).unwrap();
            zoom(t, &v, (5.0, 5.0), 0.93, 1.0, Duration::from_millis(140)).unwrap();
            let x = along(t, [(0.0, -50.0, 0.0), (0.03, -30.0, 900.0), (0.06, 0.0, 0.0)].into_iter()).unwrap();
            t.host.SetOffsetX(&x).unwrap();
            t.dev.Commit().unwrap();
            drop(all);
            let _ = DestroyWindow(w);
        }
    }
}
