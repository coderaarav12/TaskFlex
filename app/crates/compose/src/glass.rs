//! A piece of glass: backdrop, tint, rim, shadow and content that all follow one shape.
//!
//! The shape is five numbers in one property set. Springs run on those numbers inside the
//! compositor, and everything else is an expression of them, so no part can lag behind another.
use crate::gfx::Gfx;
use taskflex_motion::{Animated, Spring};
use taskflex_shapes::color::{Color, Palette};
use taskflex_shapes::{rect, Rect};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Foundation::{IReference, PropertyValue, TimeSpan};
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

pub fn ui_color(c: Color) -> windows::UI::Color {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    windows::UI::Color { A: q(c.a), R: q(c.r), G: q(c.g), B: q(c.b) }
}
pub fn single(v: f32) -> Result<IReference<f32>> {
    PropertyValue::CreateSingle(v)?.cast()
}
pub fn span(d: Duration) -> TimeSpan {
    TimeSpan { Duration: (d.as_nanos() / 100) as i64 }
}

/// How the glass is made; shared by all pieces on one screen.
#[derive(Clone)]
pub enum Backdrop {
    /// What is behind the window, blurred live by the compositor.
    Live,
    /// The wallpaper, blurred once. Placed at the origin of the overlay.
    Wallpaper(CompositionBrush),
    Solid,
}

pub struct GlassStyle {
    pub backdrop: Backdrop,
    /// The blurred wallpaper, for live glass that has nothing else behind it. See `Glass::calm`.
    pub still: Option<CompositionBrush>,
    /// How far the blur under glass that lies on other glass goes.
    blur: f32,
    /// One for each `Cast`: the picture, how far it reaches and how much is around its middle.
    shadows: [(CompositionBrush, f32, f32); 5],
}

/// The shadow of a piece of glass. Each is made for the corners of what casts it: where the two differ, it gets heavy.
#[derive(Clone, Copy, PartialEq)]
pub enum Cast {
    Bar,
    Panel,
    Menu,
    Tip,
    /// Hardly there: for the search, which stands alone in the middle of the screen.
    Find,
}
/// How far below the glass its shadow hangs, as a share of its reach.
const DROP: f32 = 0.08;

impl GlassStyle {
    pub fn new(gfx: &Rc<Gfx>, backdrop: Backdrop, scale: f32, strength: f32) -> Result<GlassStyle> {
        // Everything is measured in units times the scale of the screen, so it looks the same on every one.
        let nine = |reach: f32, corner: f32, strength: f32| -> Result<(CompositionBrush, f32, f32)> {
            let (reach, corner) = ((reach * scale).round(), (corner * scale).round());
            let inset = reach + corner;
            let n = (inset * 2.0) as u32 + 2;
            let px = shadow_pixels(n, reach, corner, strength);
            let layer = gfx.layer()?;
            layer.paint(n as f32, n as f32, 1.0, |p| p.raw(n, n, &px))?;
            layer.stretch()?;
            Ok((layer.brush().cast()?, reach, inset))
        };
        // In the order of `Cast`.
        let shadows = [nine(20.0, 20.0, strength)?, nine(26.0, 27.0, strength)?, nine(16.0, 18.0, strength * 0.9)?, nine(8.0, 11.0, strength * 0.7)?, nine(26.0, 26.0, strength * 0.5)?];
        let blur = (20.0 * scale).round();
        if let Backdrop::Live = backdrop {
            // Ready before the first menu.
            gfx.effect(true, blur, h!("below"))?;
        }
        Ok(GlassStyle { backdrop, still: None, blur, shadows })
    }
}

fn shadow_pixels(n: u32, reach: f32, corner: f32, strength: f32) -> Vec<u8> {
    let half = n as f32 / 2.0;
    let edge = half - reach;
    let mut out = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let (px, py) = ((x as f32 + 0.5 - half).abs(), (y as f32 + 0.5 - half).abs());
            let (qx, qy) = (px - edge + corner, py - edge + corner);
            let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - corner;
            // It only ever gets lighter, slower and slower, so there is no place where it is seen to end.
            let soft = (1.0 - (d / reach).clamp(0.0, 1.0)).powi(3) * 0.44;
            // Less light is missing around a corner than along an edge.
            let (cx, cy) = (qx.max(0.0), qy.max(0.0));
            let round = 1.0 - 0.3 * (2.0 * cx * cy / (cx * cx + cy * cy).max(1.0)).powi(2);
            // Nothing in the middle: while the glass fades, it would show through as a dark plate. The
            // shadow hangs a little lower than the glass, and so far in it is still needed.
            let inside = (reach * DROP).round() + 1.0;
            let hollow = (d + inside + 1.0).clamp(0.0, 1.0);
            let a = (soft * round * strength * hollow).clamp(0.0, 1.0);
            out.extend_from_slice(&[0, 0, 0, (a * 255.0).round() as u8]);
        }
    }
    out
}

/// Where a piece of glass is, in physical pixels of its overlay. `ax`/`ay` say which point of it
/// stays put while it grows: `(0.5, 1.0)` is the middle of the bottom edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub rect: Rect,
    pub radius: f32,
}

pub struct Glass {
    gfx: Rc<Gfx>,
    pub root: ContainerVisual,
    props: CompositionPropertySet,
    material: ContainerVisual,
    backdrop: SpriteVisual,
    tint: SpriteVisual,
    shadow: SpriteVisual,
    rim: ShapeVisual,
    /// Clipped to the shape; its origin is the overlay's origin.
    pub content: ContainerVisual,
    /// Not clipped; its origin is the overlay's origin too.
    pub above: ContainerVisual,
    anchor: Cell<(f32, f32)>,
    values: RefCell<[Animated; 5]>,
    visible: Cell<bool>,
    pressed: Cell<bool>,
    lifted: Cell<f32>,
    /// Which shadow, and how much larger than usual.
    cast: Cell<(Cast, f32)>,
    fade_until: Cell<Option<Instant>>,
    /// Blurs what other glass of the same window shows underneath.
    frost: RefCell<Option<SpriteVisual>>,
    /// Lies over the live backdrop while the glass is calm.
    still: SpriteVisual,
    shine: SpriteVisual,
    calm: Cell<bool>,
    /// Around open live glass: see `wake`.
    halo: SpriteVisual,
    awake: Cell<bool>,
    live: Cell<bool>,
    /// Until when it is fading in.
    coming: Cell<Option<Instant>>,
    /// Of the glass and its rim, as last told: top to bottom, twice.
    colours: Cell<Option<[Color; 5]>>,
}

/// How long glass that has just come is still painted as a whole.
const AFTER: Duration = Duration::from_millis(400);

/// Windows needs a few frames before the blur of `over` works; until then the colour is another one.
const READY: Duration = Duration::from_millis(60);

const NAMES: [&HSTRING; 5] = [h!("px"), h!("py"), h!("w"), h!("h"), h!("r")];

impl Glass {
    pub fn new(gfx: &Rc<Gfx>, overlay: (f32, f32)) -> Result<Glass> {
        let c = &gfx.compositor;
        let props = c.CreatePropertySet()?;
        for n in NAMES.iter().chain(&[h!("ax"), h!("ay")]) {
            props.InsertScalar(n, 0.0)?;
        }
        let expr = |e: &HSTRING| -> Result<ExpressionAnimation> {
            let x = c.CreateExpressionAnimationWithExpression(e)?;
            x.SetReferenceParameter(h!("g"), &props)?;
            Ok(x)
        };
        const POS: &str = "Vector2(g.px - g.w * g.ax, g.py - g.h * g.ay)";
        let pos2 = expr(&HSTRING::from(POS))?;
        let pos3 = expr(&HSTRING::from("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay, 0)"))?;
        let size = expr(h!("Vector2(g.w, g.h)"))?;
        let radius = expr(h!("Vector2(Min(g.r, g.h / 2), Min(g.r, g.h / 2))"))?;

        let geo = c.CreateRoundedRectangleGeometry()?;
        geo.StartAnimation(h!("Offset"), &pos2)?;
        geo.StartAnimation(h!("Size"), &size)?;
        geo.StartAnimation(h!("CornerRadius"), &radius)?;

        let root = c.CreateContainerVisual()?;
        let shadow = c.CreateSpriteVisual()?;
        let body = c.CreateContainerVisual()?;
        body.SetSize(Vector2 { X: overlay.0, Y: overlay.1 })?;
        body.SetClip(&c.CreateGeometricClipWithGeometry(&geo)?)?;
        // Keep backdrop, frozen wallpaper, and tint separate from text and hit targets.
        let material = c.CreateContainerVisual()?;
        material.SetSize(body.Size()?)?;
        body.Children()?.InsertAtTop(&material)?;
        let (backdrop, tint) = (c.CreateSpriteVisual()?, c.CreateSpriteVisual()?);
        for v in [&backdrop, &tint] {
            v.StartAnimation(h!("Offset"), &pos3)?;
            v.StartAnimation(h!("Size"), &size)?;
            material.Children()?.InsertAtTop(v)?;
        }
        let still = c.CreateSpriteVisual()?;
        still.SetOpacity(0.0)?;
        material.Children()?.InsertAbove(&still, &backdrop)?;
        let shine = c.CreateSpriteVisual()?;
        shine.StartAnimation(h!("Offset"), &pos3)?;
        shine.StartAnimation(h!("Size"), &size)?;
        shine.SetOpacity(0.0)?;
        material.Children()?.InsertAtTop(&shine)?;
        let content = c.CreateContainerVisual()?;
        body.Children()?.InsertAtTop(&content)?;
        let above = c.CreateContainerVisual()?;

        let rim = c.CreateShapeVisual()?;
        rim.SetSize(Vector2 { X: overlay.0, Y: overlay.1 })?;
        let line = c.CreateRoundedRectangleGeometry()?;
        line.StartAnimation(h!("Offset"), &expr(h!("Vector2(g.px - g.w * g.ax + 0.5, g.py - g.h * g.ay + 0.5)"))?)?;
        line.StartAnimation(h!("Size"), &expr(h!("Vector2(Max(g.w - 1, 0), Max(g.h - 1, 0))"))?)?;
        line.StartAnimation(h!("CornerRadius"), &expr(h!("Vector2(Min(g.r, g.h / 2) - 0.5, Min(g.r, g.h / 2) - 0.5)"))?)?;
        let shape = c.CreateSpriteShapeWithGeometry(&line)?;
        shape.SetStrokeThickness(1.0)?;
        rim.Shapes()?.Append(&shape)?;

        let kids = root.Children()?;
        let halo = c.CreateSpriteVisual()?;
        halo.SetBrush(&c.CreateColorBrushWithColor(windows::UI::Color { A: 1, R: 0, G: 0, B: 0 })?)?;
        halo.SetIsVisible(false)?;
        kids.InsertAtTop(&halo)?;
        kids.InsertAtTop(&shadow)?;
        kids.InsertAtTop(&body)?;
        kids.InsertAtTop(&rim)?;
        kids.InsertAtTop(&above)?;
        root.SetIsVisible(false)?;
        Ok(Glass {
            gfx: gfx.clone(),
            root,
            props,
            material,
            backdrop,
            tint,
            shadow,
            rim,
            content,
            above,
            anchor: Cell::new((0.0, 0.0)),
            values: RefCell::new([Animated::new(0.0); 5]),
            visible: Cell::new(false),
            pressed: Cell::new(false),
            lifted: Cell::new(0.0),
            cast: Cell::new((Cast::Panel, 1.0)),
            fade_until: Cell::new(None),
            frost: RefCell::new(None),
            still,
            shine,
            calm: Cell::new(false),
            halo,
            awake: Cell::new(false),
            live: Cell::new(false),
            coming: Cell::new(None),
            colours: Cell::new(None),
        })
    }

    /// For glass that lies on other glass. The live backdrop only knows what is behind the window, so
    /// without this the text underneath would shine through. Call it before `style`.
    pub fn over(&self) -> Result<()> {
        let v = self.gfx.compositor.CreateSpriteVisual()?;
        v.StartAnimation(h!("Offset"), &self.expr(h!("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay, 0)"))?)?;
        v.StartAnimation(h!("Size"), &self.expr(h!("Vector2(g.w, g.h)"))?)?;
        self.backdrop.Parent()?.Children()?.InsertAbove(&v, &self.backdrop)?;
        self.frost.replace(Some(v));
        Ok(())
    }
    /// A formula in which `g` is the shape.
    fn expr(&self, e: &HSTRING) -> Result<ExpressionAnimation> {
        let x = self.gfx.compositor.CreateExpressionAnimationWithExpression(e)?;
        x.SetReferenceParameter(h!("g"), &self.props)?;
        Ok(x)
    }

    fn colours_of(p: &Palette) -> [Color; 5] {
        p.glass_stops()
    }
    /// Would it have other colours with these?
    pub fn recolours(&self, p: &Palette) -> bool {
        self.colours.get().is_some_and(|c| c != Self::colours_of(p))
    }
    /// It takes `time` to get from the colours it has to the new ones.
    pub fn style(&self, s: &GlassStyle, p: &Palette, time: Duration) -> Result<()> {
        let to = Self::colours_of(p);
        let from = self.colours.replace(Some(to)).filter(|f| !time.is_zero() && *f != to);
        let stop = |i: usize| -> Result<CompositionColorGradientStop> {
            let c = &self.gfx.compositor;
            let x = c.CreateColorGradientStopWithOffsetAndColor([0., 0.23, 1., 0., 1.][i], ui_color(to[i]))?;
            if let Some(f) = from {
                let a = c.CreateColorKeyFrameAnimation()?;
                a.InsertKeyFrame(0.0, ui_color(f[i]))?;
                a.InsertKeyFrame(1.0, ui_color(to[i]))?;
                a.SetDuration(span(time))?;
                x.StartAnimation(h!("Color"), &a)?;
            }
            Ok(x)
        };
        let c = &self.gfx.compositor;
        match &s.backdrop {
            Backdrop::Live => {
                if let Ok(behind) = c.CreateHostBackdropBrush() {
                    // Raw blur washes colours out; put some life back.
                    let brush = self.gfx.effect(false, if p.dark { 1.55 } else { 1.35 }, h!("behind"))?;
                    brush.SetSourceParameter(h!("behind"), &behind)?;
                    self.backdrop.SetBrush(&brush)?;
                } else {
                    self.backdrop.SetBrush(&c.CreateColorBrushWithColor(ui_color(p.solid))?)?;
                }
            }
            Backdrop::Wallpaper(b) => self.backdrop.SetBrush(b)?,
            Backdrop::Solid => self.backdrop.SetBrush(&c.CreateColorBrushWithColor(ui_color(p.solid))?)?,
        }
        if let Some(f) = &*self.frost.borrow() {
            let live = matches!(s.backdrop, Backdrop::Live);
            if live {
                let brush = self.gfx.effect(true, s.blur, h!("below"))?;
                brush.SetSourceParameter(h!("below"), &c.CreateBackdropBrush()?)?;
                f.SetBrush(&brush)?;
            }
            f.SetIsVisible(live)?;
        }
        self.live.set(matches!(s.backdrop, Backdrop::Live));
        match s.still.as_ref().filter(|_| self.live.get()) {
            Some(wall) => {
                let brush = self.gfx.effect(false, if p.dark { 1.55 } else { 1.35 }, h!("wall"))?;
                brush.SetSourceParameter(h!("wall"), wall)?;
                self.still.SetBrush(&brush)?;
                self.still.SetSize(self.rim.Size()?)?;
                self.still.SetIsVisible(true)?;
            }
            None => self.still.SetIsVisible(false)?,
        }
        // The wallpaper is drawn as if the sprite were the whole screen.
        let expr = |e: &HSTRING| self.expr(e);
        if let Backdrop::Wallpaper(_) = s.backdrop {
            self.backdrop.StopAnimation(h!("Offset"))?;
            self.backdrop.StopAnimation(h!("Size"))?;
            self.backdrop.SetOffset(Vector3::default())?;
            self.backdrop.SetSize(self.rim.Size()?)?;
        } else {
            self.backdrop.StartAnimation(h!("Offset"), &expr(h!("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay, 0)"))?)?;
            self.backdrop.StartAnimation(h!("Size"), &expr(h!("Vector2(g.w, g.h)"))?)?;
        }
        let tint = c.CreateLinearGradientBrush()?;
        tint.SetStartPoint(Vector2 { X: 0.0, Y: 0.0 })?;
        tint.SetEndPoint(Vector2 { X: 0.0, Y: 1.0 })?;
        tint.ColorStops()?.Append(&stop(0)?)?;
        tint.ColorStops()?.Append(&stop(1)?)?;
        tint.ColorStops()?.Append(&stop(2)?)?;
        self.tint.SetBrush(&tint)?;

        let rim = c.CreateLinearGradientBrush()?;
        rim.SetStartPoint(Vector2 { X: 0.0, Y: 0.0 })?;
        rim.SetEndPoint(Vector2 { X: 0.0, Y: 1.0 })?;
        rim.ColorStops()?.Append(&stop(3)?)?;
        rim.ColorStops()?.Append(&stop(4)?)?;
        self.rim.Shapes()?.GetAt(0)?.cast::<CompositionSpriteShape>()?.SetStrokeBrush(&rim)?;

        let (cast, size) = self.cast.get();
        let (picture, reach, inset) = &s.shadows[cast as usize];
        let shadow = c.CreateNineGridBrush()?;
        shadow.SetInsets(*inset)?;
        shadow.SetInsetScales(size)?;
        shadow.SetSource(picture)?;
        let r = (reach * size).round();
        let far = s.blur * 5.0;
        self.halo.StartAnimation(h!("Offset"), &expr(&HSTRING::from(format!("Vector3(g.px - g.w * g.ax - {far}, g.py - g.h * g.ay - {far}, 0)")))?)?;
        self.halo.StartAnimation(h!("Size"), &expr(&HSTRING::from(format!("Vector2(g.w + {0}, g.h + {0})", far * 2.0)))?)?;
        if !self.live.get() {
            self.wake(false)?;
        }
        self.shadow.SetBrush(&shadow)?;
        self.shadow.StartAnimation(h!("Offset"), &expr(&HSTRING::from(format!("Vector3(g.px - g.w * g.ax - {r}, g.py - g.h * g.ay - {r} + {}, 0)", (r * DROP).round())))?)?;
        self.shadow.StartAnimation(h!("Size"), &expr(&HSTRING::from(format!("Vector2(g.w + {}, g.h + {})", r * 2.0, r * 2.0)))?)
    }

    pub fn material_opacity(&self, opacity: f32) -> Result<()> {
        self.material.SetOpacity(opacity)?;
        self.shadow.SetOpacity(opacity)?;
        self.rim.SetOpacity(opacity)
    }

    /// Pulse the material under the content, leaving text and icons untouched.
    pub fn gleam(&self, color: Color, time: Duration, after: Duration) -> Result<()> {
        let c = &self.gfx.compositor;
        self.shine.SetBrush(&c.CreateColorBrushWithColor(ui_color(color))?)?;
        let a = c.CreateScalarKeyFrameAnimation()?;
        a.InsertKeyFrame(0.0, 0.0)?;
        a.InsertKeyFrame(0.31, 0.22)?;
        a.InsertKeyFrame(1.0, 0.0)?;
        a.SetDuration(span(time))?;
        a.SetDelayTime(span(after))?;
        self.shine.StartAnimation(h!("Opacity"), &a)
    }

    pub fn resize_overlay(&self, w: f32, h: f32) -> Result<()> {
        let s = Vector2 { X: w, Y: h };
        self.rim.SetSize(s)?;
        self.still.SetSize(s)?;
        self.material.SetSize(s)?;
        self.content.Parent()?.cast::<Visual>()?.SetSize(s)
    }

    /// Tie content of size `w`×`h` to the resting point: while the glass grows from its bottom
    /// edge the content stays on that edge and is only uncovered.
    pub fn pin(&self, v: &ContainerVisual, w: f32, h: f32) -> Result<()> {
        v.SetSize(Vector2 { X: w, Y: h })?;
        let x = self.gfx.compositor.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("Vector3(g.px - {w} * g.ax, g.py - {h} * g.ay, 0)")))?;
        x.SetReferenceParameter(h!("g"), &self.props)?;
        v.StartAnimation(h!("Offset"), &x)
    }

    fn numbers(&self, s: Shape) -> [f32; 5] {
        let (ax, ay) = self.anchor.get();
        [s.rect.x + s.rect.w * ax, s.rect.y + s.rect.h * ay, s.rect.w, s.rect.h, s.radius]
    }

    /// Change the resting point without moving anything.
    pub fn set_anchor(&self, ax: f32, ay: f32) -> Result<()> {
        if self.anchor.get() == (ax, ay) {
            return Ok(());
        }
        let now = Instant::now();
        let shape = self.shape(now);
        self.anchor.set((ax, ay));
        self.props.InsertScalar(h!("ax"), ax)?;
        self.props.InsertScalar(h!("ay"), ay)?;
        self.move_to(shape, None)
    }

    /// Head for a shape. `None` jumps there.
    pub fn move_to(&self, s: Shape, spring: Option<Spring>) -> Result<()> {
        let now = Instant::now();
        let target = self.numbers(s);
        let mut vals = self.values.borrow_mut();
        for (i, a) in vals.iter_mut().enumerate() {
            if a.target() == target[i] && (spring.is_some() || a.settled(now)) {
                continue;
            }
            drive(&self.gfx.compositor, &self.props, NAMES[i], a, target[i], spring, now)?;
        }
        Ok(())
    }
    /// The way still ahead of the point that `pin` ties content to.
    pub fn path(&self, now: Instant) -> crate::thumbs::Path {
        let v = self.values.borrow();
        let mut steps = vec![];
        for i in 0..60u32 {
            // Close enough that the curve between two of them is that of the spring.
            let t = Duration::from_millis(25) * i;
            let ((x, vx), (y, vy)) = (v[0].at(now + t), v[1].at(now + t));
            steps.push((t.as_secs_f32(), (x, y), (vx, vy)));
            if v[0].settled(now + t) && v[1].settled(now + t) {
                break;
            }
        }
        crate::thumbs::Path { to: (v[0].target(), v[1].target()), steps }
    }
    /// Where it is on screen right now.
    pub fn shape(&self, now: Instant) -> Shape {
        let v = self.values.borrow();
        let [px, py, w, h, r] = [0, 1, 2, 3, 4].map(|i| v[i].value(now));
        let (ax, ay) = self.anchor.get();
        Shape { rect: rect(px - w * ax, py - h * ay, w, h), radius: r }
    }
    pub fn target(&self) -> Shape {
        let v = self.values.borrow();
        let [px, py, w, h, r] = [0, 1, 2, 3, 4].map(|i| v[i].target());
        let (ax, ay) = self.anchor.get();
        Shape { rect: rect(px - w * ax, py - h * ay, w, h), radius: r }
    }
    /// How long until nothing of it is more than a pixel from where it belongs.
    pub fn left(&self, now: Instant) -> Duration {
        self.values.borrow().iter().map(|v| v.left(now, 1.0)).max().unwrap_or_default()
    }
    pub fn settled(&self, now: Instant) -> bool {
        self.values.borrow().iter().all(|v| v.settled(now))
    }
    pub fn visible(&self) -> bool {
        self.visible.get()
    }
    pub fn show(&self) -> Result<()> {
        self.visible.set(true);
        self.fade_until.set(None);
        self.root.SetIsVisible(true)?;
        self.dim(None, 1.0, Duration::ZERO, Duration::ZERO)?;
        scale(&self.root, None, 1.0, None, Duration::ZERO)
    }
    pub fn hide(&self) -> Result<()> {
        self.wake(false)?;
        self.visible.set(false);
        self.fade_until.set(None);
        self.root.SetIsVisible(false)
    }
    /// Which shadow it casts, `size` times as large as usual. Call it before `style`.
    pub fn cast(&self, cast: Cast, size: f32) {
        self.cast.set((cast, size));
    }
    /// Show the still picture of the wallpaper instead of the live backdrop. Windows repaints only
    /// the part of a window that changed, and blurs that part anew: next to the rest, which it left
    /// alone, it shows as a box of another shade. A still picture has no such seams.
    pub fn calm(&self, on: bool, time: Duration, delay: Duration) -> Result<()> {
        if self.calm.replace(on) == on {
            return Ok(());
        }
        fade(&self.still, None, if on { 1.0 } else { 0.0 }, time, delay)
    }
    /// Have all of a live glass repainted for as long as a part of it changes, for the same reason.
    pub fn renew(&self, time: Duration) -> Result<()> {
        let now = Instant::now();
        // While it fades, all of it is repainted anyway.
        if !self.live.get() || self.calm.get() || self.leaving() || self.coming.get().is_some_and(|t| now < t) {
            return Ok(());
        }
        // Too little to see, enough to count as a change.
        fade(&self.tint, Some(0.985), 1.0, time, Duration::ZERO)
    }
    /// Live glass takes its colour from a wide surrounding, but Windows blurs with only as much of that
    /// as it happens to be repainting, so the colour jumps with whatever changes nearby. While this
    /// is on, the whole surrounding is always repainted. Only for glass that is open for a moment.
    pub fn wake(&self, on: bool) -> Result<()> {
        let on = on && self.live.get();
        if self.awake.replace(on) == on {
            return Ok(());
        }
        self.halo.SetIsVisible(on)?;
        if !on {
            return self.halo.StopAnimation(h!("Opacity"));
        }
        let c = &self.gfx.compositor;
        let (a, line) = (c.CreateScalarKeyFrameAnimation()?, c.CreateLinearEasingFunction()?);
        for (t, v) in [(0.0, 0.5), (0.5, 1.0), (1.0, 0.5)] {
            a.InsertKeyFrameWithEasingFunction(t, v, &line)?;
        }
        a.SetDuration(span(Duration::from_secs(1)))?;
        a.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
        self.halo.StartAnimation(h!("Opacity"), &a)
    }
    /// Cast no shadow.
    pub fn flat(&self) -> Result<()> {
        self.shadow.SetIsVisible(false)
    }
    /// Give way a little under the finger.
    pub fn press(&self, down: bool, on: Option<Spring>) -> Result<()> {
        if self.pressed.replace(down) == down {
            return Ok(());
        }
        let r = self.target().rect;
        self.root.SetCenterPoint(Vector3 { X: r.cx(), Y: r.cy(), Z: 0.0 })?;
        scale(&self.root, None, if down { 0.955 } else { 1.0 }, on, Duration::ZERO)
    }
    /// Rise towards the pointer by `dy` pixels; 0 to lie down again.
    pub fn lift(&self, dy: f32, on: Option<Spring>) -> Result<()> {
        if self.lifted.replace(dy) == dy {
            return Ok(());
        }
        go(&self.root, h!("Offset.Y"), None, dy, on, Duration::ZERO)
    }
    /// The point that stays while the glass grows, for expressions about it.
    pub(crate) fn rest(&self, v: &Visual) -> Result<()> {
        let x = self.gfx.compositor.CreateExpressionAnimationWithExpression(h!("Vector3(g.px, g.py, 0)"))?;
        x.SetReferenceParameter(h!("g"), &self.props)?;
        v.StartAnimation(h!("CenterPoint"), &x)
    }
    pub fn anchor(&self) -> (f32, f32) {
        self.anchor.get()
    }
    /// Fade and scale in from the point nearest its owner.
    pub fn pop_in(&self, from: (f32, f32), time: Duration) -> Result<()> {
        self.show()?;
        if time.is_zero() {
            return Ok(());
        }
        self.root.SetCenterPoint(Vector3 { X: from.0, Y: from.1, Z: 0.0 })?;
        let wait = if self.frost.borrow().is_some() && self.live.get() { READY } else { Duration::ZERO };
        self.coming.set(Some(Instant::now() + wait + time + AFTER));
        // Not quite invisible while it waits, or nothing would be made ready.
        self.dim(Some(if wait.is_zero() { 0.0 } else { 0.01 }), 1.0, time, wait)?;
        if self.live.get() {
            // What it replaces may still be fading under it: stay fresh until that is gone.
            let c = &self.gfx.compositor;
            let a = c.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrame(0.0, 0.0)?;
            a.InsertKeyFrameWithEasingFunction(time.as_secs_f32() / (time + AFTER).as_secs_f32(), 0.985, &ease(c)?)?;
            a.InsertKeyFrame(1.0, 1.0)?;
            a.SetDuration(span(time + AFTER))?;
            if !wait.is_zero() {
                a.SetDelayTime(span(wait))?;
                a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
            }
            self.tint.StartAnimation(h!("Opacity"), &a)?;
        }
        zoom(&self.root, Some(0.93), 1.0, time + wait)
    }
    /// Fade all of it. A half transparent group is drawn on its own first, and in there live glass does
    /// not see what is behind it: it would have another colour until the fade is over. So its layers
    /// fade one by one.
    fn dim(&self, from: Option<f32>, to: f32, time: Duration, wait: Duration) -> Result<()> {
        if !self.live.get() {
            return fade(&self.root, from, to, time, wait);
        }
        let f = |v: Visual| fade(&v, from, to, time, wait);
        for v in [self.shadow.cast()?, self.backdrop.cast()?, self.tint.cast()?, self.content.cast()?, self.rim.cast()?, self.above.cast()?] {
            f(v)?;
        }
        self.frost.borrow().as_ref().map_or(Ok(()), |v| f(v.cast()?))?;
        // The picture of the wallpaper has an opacity of its own.
        if self.calm.get() {
            fade(&self.still, from, to, time, wait)?;
        }
        Ok(())
    }
    pub fn pop_out(&self, time: Duration) -> Result<()> {
        if time.is_zero() || !self.visible() {
            return self.hide();
        }
        self.visible.set(false);
        self.fade_until.set(Some(Instant::now() + time));
        self.dim(None, 0.0, time, Duration::ZERO)?;
        zoom(&self.root, None, 0.96, time)
    }
    /// On its way out, but still to be seen.
    pub fn leaving(&self) -> bool {
        self.fade_until.get().is_some()
    }
    /// Finish a `pop_out`. Returns when to call again.
    pub fn tick(&self, now: Instant) -> Result<Option<Instant>> {
        match self.fade_until.get() {
            Some(t) if now >= t => self.hide().map(|_| None),
            other => Ok(other),
        }
    }
}

/// Run one number on a spring in the compositor, starting from where it is and how fast it moves.
pub fn drive(c: &Compositor, props: &CompositionPropertySet, name: &HSTRING, a: &mut Animated, target: f32, spring: Option<Spring>, now: Instant) -> Result<()> {
    let from = a.value(now);
    let v = a.go(now, target, spring);
    match spring {
        Some(s) if !a.settled(now) => {
            let x = c.CreateSpringScalarAnimation()?;
            x.SetDampingRatio(s.zeta)?;
            x.SetPeriod(span(s.period()))?;
            x.SetInitialValue(&single(from)?)?;
            x.SetInitialVelocity(v)?;
            x.SetFinalValue(&single(target)?)?;
            props.StartAnimation(name, &x)
        }
        _ => {
            props.InsertScalar(name, target)?;
            put(props, name, target)
        }
    }
}

pub fn fade(v: &impl Interface, from: Option<f32>, to: f32, time: Duration, delay: Duration) -> Result<()> {
    let v: Visual = v.cast()?;
    if time.is_zero() {
        v.SetOpacity(to)?;
        return put(&v, h!("Opacity"), to);
    }
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    if let Some(f) = from {
        a.InsertKeyFrame(0.0, f)?;
    }
    a.InsertKeyFrameWithEasingFunction(1.0, to, &ease(&c)?)?;
    a.SetDuration(span(time))?;
    if !delay.is_zero() {
        a.SetDelayTime(span(delay))?;
        a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    }
    v.StartAnimation(h!("Opacity"), &a)
}

/// Both sides of a visual's size, each animated on its own: other movements touch only one of them.
const SIDES: [&HSTRING; 2] = [h!("Scale.X"), h!("Scale.Y")];

pub fn zoom(v: &impl Interface, from: Option<f32>, to: f32, time: Duration) -> Result<()> {
    let v: Visual = v.cast()?;
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    if let Some(f) = from {
        a.InsertKeyFrame(0.0, f)?;
    }
    a.InsertKeyFrameWithEasingFunction(1.0, to, &ease(&c)?)?;
    a.SetDuration(span(time.max(Duration::from_millis(1))))?;
    SIDES.iter().try_for_each(|n| v.StartAnimation(n, &a))
}

/// Set one number of something that may be moving, at once. An animation surely takes the place of
/// the one before. A value set after stopping that one can get lost, because the compositor skips
/// what it believes to be there already and does not know where the animation has got to.
pub fn put(o: &impl Interface, name: &HSTRING, v: f32) -> Result<()> {
    let o: CompositionObject = o.cast()?;
    let a = o.Compositor()?.CreateScalarKeyFrameAnimation()?;
    a.InsertKeyFrame(0.0, v)?;
    a.InsertKeyFrame(1.0, v)?;
    a.SetDuration(span(Duration::from_millis(1)))?;
    o.StartAnimation(name, &a)
}

/// Send one number of something to a value: on a spring that starts from where it is, as fast as it
/// moves, or from `from`; without a spring at once. It sets out `after` a while.
pub fn go(o: &impl Interface, name: &HSTRING, from: Option<f32>, to: f32, on: Option<Spring>, after: Duration) -> Result<()> {
    let o: CompositionObject = o.cast()?;
    let c = o.Compositor()?;
    // A spring without a way to go would not even start, and leave everything as it is.
    let Some(s) = on.filter(|_| from != Some(to)) else {
        return put(&o, name, to);
    };
    let a = c.CreateSpringScalarAnimation()?;
    a.SetDampingRatio(s.zeta)?;
    a.SetPeriod(span(s.period()))?;
    a.SetFinalValue(&single(to)?)?;
    if let Some(f) = from {
        a.SetInitialValue(&single(f)?)?;
    }
    if !after.is_zero() {
        a.SetDelayTime(span(after))?;
        a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    }
    o.StartAnimation(name, &a)
}
pub fn scale(v: &impl Interface, from: Option<f32>, to: f32, on: Option<Spring>, after: Duration) -> Result<()> {
    SIDES.iter().try_for_each(|n| go(v, n, from, to, on, after))
}

/// Quick start, long soft landing.
pub fn ease(c: &Compositor) -> Result<CubicBezierEasingFunction> {
    c.CreateCubicBezierEasingFunction(Vector2 { X: 0.16, Y: 1.0 }, Vector2 { X: 0.3, Y: 1.0 })
}
