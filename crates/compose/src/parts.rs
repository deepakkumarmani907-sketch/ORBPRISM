//! Small things that move on top of painted content. The compositor runs all of them; once
//! started they cost the program nothing. Sizes are physical pixels.
use crate::gfx::{Gfx, Layer};
use crate::glass::{fade, go, put, span, ui_color};
use crate::painter::TextStyle;
use smooth_motion::Spring;
use smooth_shapes::color::Color;
use smooth_shapes::{rect, Rect};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

fn v2(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}
fn v3(x: f32, y: f32) -> Vector3 {
    Vector3 { X: x, Y: y, Z: 0.0 }
}

/// Move a visual to a place, on a spring or at once.
pub fn glide(v: &impl Interface, x: f32, y: f32, on: Option<Spring>) -> Result<()> {
    let v: Visual = v.cast()?;
    match on {
        Some(s) => {
            go(&v, h!("Offset.X"), None, x, Some(s), Duration::ZERO)?;
            go(&v, h!("Offset.Y"), None, y, Some(s), Duration::ZERO)
        }
        None => {
            v.SetOffset(v3(x, y))?;
            put(&v, h!("Offset.X"), x)?;
            put(&v, h!("Offset.Y"), y)
        }
    }
}

/// A rounded outline or highlight that glides from place to place.
pub struct Frame {
    pub visual: ShapeVisual,
    geo: CompositionRoundedRectangleGeometry,
    shape: CompositionSpriteShape,
    line: f32,
    at: Cell<Option<Rect>>,
}

impl Frame {
    /// `line`: thickness of the outline; 0 for a filled highlight.
    pub fn new(gfx: &Gfx, area: (f32, f32), line: f32, col: Color) -> Result<Frame> {
        let c = &gfx.compositor;
        let visual = c.CreateShapeVisual()?;
        visual.SetSize(v2(area.0, area.1))?;
        visual.SetOpacity(0.0)?;
        let geo = c.CreateRoundedRectangleGeometry()?;
        let shape = c.CreateSpriteShapeWithGeometry(&geo)?;
        if line > 0.0 {
            shape.SetStrokeThickness(line)?;
        }
        visual.Shapes()?.Append(&shape)?;
        let f = Frame { visual, geo, shape, line, at: Cell::new(None) };
        f.color(gfx, col)?;
        Ok(f)
    }
    pub fn color(&self, gfx: &Gfx, col: Color) -> Result<()> {
        let b = gfx.compositor.CreateColorBrushWithColor(ui_color(col))?;
        if self.line > 0.0 {
            self.shape.SetStrokeBrush(&b)
        } else {
            self.shape.SetFillBrush(&b)
        }
    }
    pub fn at(&self) -> Option<Rect> {
        self.at.get()
    }
    /// Glides when it is already showing, otherwise appears in place.
    pub fn go(&self, r: Rect, radius: f32, on: Option<Spring>, time: Duration) -> Result<()> {
        let was = self.at.replace(Some(r));
        if was == Some(r) {
            return Ok(());
        }
        let i = self.line / 2.0;
        let a = r.inset(i, i);
        let q = (radius - i).max(0.0).min(a.w / 2.0).min(a.h / 2.0);
        self.geo.SetCornerRadius(v2(q, q))?;
        match on.filter(|_| was.is_some()) {
            Some(k) => self.shape_to(a, k)?,
            None => {
                self.geo.SetOffset(v2(a.x, a.y))?;
                self.geo.SetSize(v2(a.w, a.h))?;
                Self::parts(a).into_iter().try_for_each(|(n, v)| put(&self.geo, n, v))?;
            }
        }
        if was.is_none() {
            fade(&self.visual, None, 1.0, time, Duration::ZERO)?;
        }
        Ok(())
    }
    fn shape_to(&self, a: Rect, on: Spring) -> Result<()> {
        Self::parts(a).into_iter().try_for_each(|(n, v)| go(&self.geo, n, None, v, Some(on), Duration::ZERO))
    }
    fn parts(a: Rect) -> [(&'static HSTRING, f32); 4] {
        [(h!("Offset.X"), a.x), (h!("Offset.Y"), a.y), (h!("Size.X"), a.w), (h!("Size.Y"), a.h)]
    }
    /// Draw in by `by` under a finger, and out again with 0.
    pub fn squeeze(&self, by: f32, on: Option<Spring>) -> Result<()> {
        let i = self.line / 2.0 + by;
        match (self.at.get(), on) {
            (Some(r), Some(s)) => self.shape_to(r.inset(i, i), s),
            _ => Ok(()),
        }
    }
    pub fn hide(&self, time: Duration) -> Result<()> {
        if self.at.take().is_some() {
            fade(&self.visual, None, 0.0, time, Duration::ZERO)?;
        }
        Ok(())
    }
}

/// Bars that dance to the music.
pub struct Wave {
    pub visual: ShapeVisual,
    props: CompositionPropertySet,
    shapes: Vec<CompositionSpriteShape>,
}
const BAR: [&HSTRING; 5] = [h!("a"), h!("b"), h!("c"), h!("d"), h!("e")];

impl Wave {
    pub fn new(gfx: &Gfx, r: Rect, col: Color) -> Result<Wave> {
        let c = &gfx.compositor;
        let visual = c.CreateShapeVisual()?;
        visual.SetSize(v2(r.w, r.h))?;
        visual.SetOffset(v3(r.x, r.y))?;
        let props = c.CreatePropertySet()?;
        let step = r.w / BAR.len() as f32;
        let w = (step * 0.62).round().max(2.0);
        let mut shapes = vec![];
        for (i, n) in BAR.iter().enumerate() {
            props.InsertScalar(n, 0.0)?;
            let geo = c.CreateRoundedRectangleGeometry()?;
            geo.SetCornerRadius(v2(w / 2.0, w / 2.0))?;
            let x = (i as f32 * step + (step - w) / 2.0).round();
            let tall = format!("({w} + ({} - {w}) * p.{n})", r.h);
            for (name, e) in [(h!("Size"), format!("Vector2({w}, {tall})")), (h!("Offset"), format!("Vector2({x}, ({} - {tall}) / 2)", r.h))] {
                let e = c.CreateExpressionAnimationWithExpression(&HSTRING::from(e))?;
                e.SetReferenceParameter(h!("p"), &props)?;
                geo.StartAnimation(name, &e)?;
            }
            let s = c.CreateSpriteShapeWithGeometry(&geo)?;
            visual.Shapes()?.Append(&s)?;
            shapes.push(s);
        }
        let w = Wave { visual, props, shapes };
        w.color(gfx, col)?;
        Ok(w)
    }
    pub fn color(&self, gfx: &Gfx, col: Color) -> Result<()> {
        let b = gfx.compositor.CreateColorBrushWithColor(ui_color(col))?;
        self.shapes.iter().try_for_each(|s| s.SetFillBrush(&b))
    }
    /// Loudness of each bar, 0–1; it is reached in `time`.
    pub fn set(&self, levels: &[f32; 5], time: Duration) -> Result<()> {
        let c = self.props.Compositor()?;
        for (n, v) in BAR.iter().zip(levels) {
            let a = c.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrameWithEasingFunction(1.0, v.clamp(0.0, 1.0), &c.CreateLinearEasingFunction()?)?;
            a.SetDuration(span(time))?;
            self.props.StartAnimation(n, &a)?;
        }
        Ok(())
    }
}

/// A line of text too long for its place, passing by with soft edges.
pub struct Marquee {
    pub visual: SpriteVisual,
    _text: Layer,
    _mask: Layer,
}
impl Marquee {
    pub fn new(gfx: &Rc<Gfx>, r: Rect, scale: f32, text: &str, style: TextStyle) -> Result<Marquee> {
        let c = &gfx.compositor;
        // The edge on the left lies before the text, so its first letter is whole at rest.
        const SOFT: f32 = 8.0;
        let r = rect(r.x - SOFT * scale, r.y, r.w + SOFT * scale, r.h);
        let one = gfx.shared.measure(text, style.size, style.weight, None).0.ceil() + 36.0;
        let (w, h) = (r.w / scale, r.h / scale);
        let line = gfx.layer()?;
        line.paint(one + w, h, scale, |p| {
            p.text(text, rect(SOFT, 0.0, one, h), style);
            p.text(text, rect(SOFT + one, 0.0, one, h), style);
        })?;
        let mask = gfx.layer()?;
        mask.paint(w, h, scale, |p| {
            let white = Color::WHITE;
            p.fill_gradient(p.area(), 0.0, &[(0.0, white.alpha(0.0)), (SOFT / w, white), (0.9, white), (1.0, white.alpha(0.0))], true)
        })?;
        let b = c.CreateMaskBrush()?;
        b.SetSource(line.brush())?;
        b.SetMask(mask.brush())?;
        let visual = c.CreateSpriteVisual()?;
        visual.SetSize(v2(r.w, r.h))?;
        visual.SetOffset(v3(r.x, r.y))?;
        visual.SetBrush(&b)?;
        // Rest, pass by, rest again.
        let a = c.CreateScalarKeyFrameAnimation()?;
        let linear = c.CreateLinearEasingFunction()?;
        let (rest, go) = (3.0, one / 32.0);
        a.InsertKeyFrame(0.0, 0.0)?;
        a.InsertKeyFrame(rest / (rest + go), 0.0)?;
        a.InsertKeyFrameWithEasingFunction(1.0, -(one * scale).round(), &linear)?;
        a.SetDuration(span(Duration::from_secs_f32(rest + go)))?;
        a.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
        line.brush().StartAnimation(h!("Offset.X"), &a)?;
        Ok(Marquee { visual, _text: line, _mask: mask })
    }
}

/// Let a strip of scrolled content fade out at the edges of its view instead of being cut off.
/// `scroller` moves the strips, `y` is the strip's place on it, `view` and `total` are heights.
pub fn soft_edges(gfx: &Gfx, strip: &Layer, scroller: &Visual, y: f32, view: f32, total: f32, soft: f32) -> Result<()> {
    let c = &gfx.compositor;
    let g = c.CreateLinearGradientBrush()?;
    g.SetMappingMode(CompositionMappingMode::Absolute)?;
    g.SetStartPoint(v2(0.0, 0.0))?;
    g.SetEndPoint(v2(0.0, view))?;
    let expr = |e: String| -> Result<ExpressionAnimation> {
        let e = c.CreateExpressionAnimationWithExpression(&HSTRING::from(e))?;
        e.SetReferenceParameter(h!("s"), scroller)?;
        Ok(e)
    };
    // Nothing fades at an end that has been reached.
    let top = format!("Clamp(-s.Offset.Y, 0, {soft}) / {view}");
    let bottom = format!("1 - Clamp({total} - {view} + s.Offset.Y, 0, {soft}) / {view}");
    for (a, at) in [(0.0, None), (1.0, Some(top)), (1.0, Some(bottom)), (0.0, None)] {
        let last = g.ColorStops()?.Size()? == 3;
        let s = c.CreateColorGradientStopWithOffsetAndColor(last as u8 as f32, ui_color(Color::WHITE.alpha(a)))?;
        if let Some(e) = at {
            s.StartAnimation(h!("Offset"), &expr(e)?)?;
        }
        g.ColorStops()?.Append(&s)?;
    }
    g.StartAnimation(h!("Offset"), &expr(format!("Vector2(0, -s.Offset.Y - {y})"))?)?;
    let b = c.CreateMaskBrush()?;
    b.SetSource(strip.brush())?;
    b.SetMask(&g)?;
    strip.visual.SetBrush(&b)
}

/// The blinking line in a text field.
pub struct Caret {
    pub visual: SpriteVisual,
}
impl Caret {
    pub fn new(gfx: &Gfx, col: Color) -> Result<Caret> {
        let visual = gfx.compositor.CreateSpriteVisual()?;
        visual.SetBrush(&gfx.compositor.CreateColorBrushWithColor(ui_color(col))?)?;
        Ok(Caret { visual })
    }
    /// Every move starts the blink over, so it is always visible while typing.
    pub fn place(&self, r: Rect) -> Result<()> {
        self.visual.SetOffset(v3(r.x.round(), r.y.round()))?;
        self.visual.SetSize(v2(r.w.max(1.0).round(), r.h.round()))?;
        let c = self.visual.Compositor()?;
        let a = c.CreateScalarKeyFrameAnimation()?;
        let step = c.CreateStepEasingFunctionWithStepCount(1)?;
        a.InsertKeyFrame(0.0, 1.0)?;
        a.InsertKeyFrameWithEasingFunction(0.5, 0.0, &step)?;
        a.InsertKeyFrameWithEasingFunction(1.0, 1.0, &step)?;
        a.SetDuration(span(Duration::from_millis(1060)))?;
        a.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
        self.visual.StartAnimation(h!("Opacity"), &a)
    }
}

/// A smooth compositor-animated progress bar (used for sound volume/mute and brightness pills).
/// The fill springs smoothly on the GPU compositor from its exact current width to the new target.
pub struct Meter {
    pub visual: ShapeVisual,
    track: CompositionSpriteShape,
    fill_geo: CompositionRoundedRectangleGeometry,
    fill: CompositionSpriteShape,
    width: f32,
    height: f32,
    value: Cell<f32>,
}
impl Meter {
    pub fn new(gfx: &Gfx, r: Rect, value: f32, track_col: Color, fill_col: Color) -> Result<Meter> {
        let c = &gfx.compositor;
        let visual = c.CreateShapeVisual()?;
        visual.SetSize(v2(r.w, r.h))?;
        visual.SetOffset(v3(r.x, r.y))?;
        let rad = r.h * 0.5;
        let tgeo = c.CreateRoundedRectangleGeometry()?;
        tgeo.SetSize(v2(r.w, r.h))?;
        tgeo.SetCornerRadius(v2(rad, rad))?;
        let track = c.CreateSpriteShapeWithGeometry(&tgeo)?;
        let fgeo = c.CreateRoundedRectangleGeometry()?;
        fgeo.SetCornerRadius(v2(rad, rad))?;
        let init_v = value.clamp(0.0, 1.0);
        fgeo.SetSize(v2(Self::fill_w(r.w, r.h, init_v), r.h))?;
        let fill = c.CreateSpriteShapeWithGeometry(&fgeo)?;
        visual.Shapes()?.Append(&track)?;
        visual.Shapes()?.Append(&fill)?;
        let m = Meter { visual, track, fill_geo: fgeo, fill, width: r.w, height: r.h, value: Cell::new(init_v) };
        m.color(gfx, track_col, fill_col)?;
        Ok(m)
    }
    fn fill_w(w: f32, h: f32, v: f32) -> f32 {
        if v <= 0.001 {
            0.0
        } else {
            (w * v).clamp(h.min(w), w)
        }
    }
    pub fn color(&self, gfx: &Gfx, track_col: Color, fill_col: Color) -> Result<()> {
        let c = &gfx.compositor;
        self.track.SetFillBrush(&c.CreateColorBrushWithColor(ui_color(track_col))?)?;
        self.fill.SetFillBrush(&c.CreateColorBrushWithColor(ui_color(fill_col))?)
    }
    pub fn set(&self, value: f32, on: Option<Spring>) -> Result<()> {
        let v = value.clamp(0.0, 1.0);
        if (self.value.replace(v) - v).abs() < 0.0005 {
            return Ok(());
        }
        let target = Self::fill_w(self.width, self.height, v);
        go(&self.fill_geo, h!("Size.X"), None, target, on, Duration::ZERO)
    }
}

/// A smooth compositor-animated on/off toggle switch whose thumb glides smoothly
/// strictly inside its rounded track borders (zero overshoot, zero jumping).
pub struct Switch {
    pub visual: ShapeVisual,
    track: CompositionSpriteShape,
    thumb: CompositionSpriteShape,
    thumb_geo: CompositionRoundedRectangleGeometry,
    width: f32,
    height: f32,
    on: Cell<bool>,
    base: Cell<(f32, f32)>,
}
impl Switch {
    pub fn new(gfx: &Gfx, r: Rect, on: bool, track_off: Color, track_on: Color, thumb_off: Color, thumb_on: Color) -> Result<Switch> {
        let c = &gfx.compositor;
        let visual = c.CreateShapeVisual()?;
        visual.SetSize(v2(r.w, r.h))?;
        visual.SetOffset(v3(r.x, r.y))?;
        let rad = r.h * 0.5;
        let tgeo = c.CreateRoundedRectangleGeometry()?;
        tgeo.SetSize(v2(r.w, r.h))?;
        tgeo.SetCornerRadius(v2(rad, rad))?;
        let track = c.CreateSpriteShapeWithGeometry(&tgeo)?;
        let d = (r.h * 0.72).round().max(4.0);
        let pad = (r.h - d) * 0.5;
        let kgeo = c.CreateRoundedRectangleGeometry()?;
        kgeo.SetSize(v2(d, d))?;
        kgeo.SetCornerRadius(v2(d * 0.5, d * 0.5))?;
        kgeo.SetOffset(v2(if on { r.w - pad - d } else { pad }, pad))?;
        let thumb = c.CreateSpriteShapeWithGeometry(&kgeo)?;
        visual.Shapes()?.Append(&track)?;
        visual.Shapes()?.Append(&thumb)?;
        let s = Switch { visual, track, thumb, thumb_geo: kgeo, width: r.w, height: r.h, on: Cell::new(on), base: Cell::new((r.x, r.y)) };
        s.paint(gfx, on, track_off, track_on, thumb_off, thumb_on)?;
        Ok(s)
    }
    fn paint(&self, gfx: &Gfx, on: bool, track_off: Color, track_on: Color, thumb_off: Color, thumb_on: Color) -> Result<()> {
        let c = &gfx.compositor;
        self.track.SetFillBrush(&c.CreateColorBrushWithColor(ui_color(if on { track_on } else { track_off }))?)?;
        self.thumb.SetFillBrush(&c.CreateColorBrushWithColor(ui_color(if on { thumb_on } else { thumb_off }))?)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn set(&self, gfx: &Gfx, on: bool, track_off: Color, track_on: Color, thumb_off: Color, thumb_on: Color, spring: Option<Spring>) -> Result<()> {
        if self.on.replace(on) == on {
            return Ok(());
        }
        self.paint(gfx, on, track_off, track_on, thumb_off, thumb_on)?;
        let d = (self.height * 0.72).round().max(4.0);
        let pad = (self.height - d) * 0.5;
        let x = if on { self.width - pad - d } else { pad };
        // Keep the thumb strictly inside the rounded borders: smooth damped glide, zero fly-out.
        let glide = spring.map(|s| Spring::new(s.omega, s.zeta.max(0.92)));
        go(&self.thumb_geo, h!("Offset.X"), None, x, glide, Duration::ZERO)
    }
    /// Reposition cleanly only when layout coordinates actually changed (e.g. a row expanded above).
    pub fn move_to(&self, r: Rect) -> Result<()> {
        let (bx, by) = self.base.get();
        if (bx - r.x).abs() > 0.5 || (by - r.y).abs() > 0.5 {
            self.base.set((r.x, r.y));
            self.visual.SetOffset(v3(r.x, r.y))?;
        }
        Ok(())
    }
}

/// How far the pointer reaches: icons near it grow. One per bar.
pub struct Lens {
    pub props: CompositionPropertySet,
}
impl Lens {
    pub fn new(gfx: &Gfx) -> Result<Lens> {
        let props = gfx.compositor.CreatePropertySet()?;
        props.InsertScalar(h!("x"), 0.0)?;
        props.InsertScalar(h!("k"), 0.0)?;
        Ok(Lens { props })
    }
    /// Smooth dock magnification: a C1 quartic bell curve `(1 - u^2)^2` (zero trig,
    /// fast on low-end GPUs). Evaluates the curve once for `Scale.X` and mirrors it to `Scale.Y`.
    pub fn attach(&self, v: &Visual, reach: f32, max: f32) -> Result<()> {
        let c = v.Compositor()?;
        let u = "Clamp((this.Target.Offset.X + this.Target.Size.X * 0.5 - l.x) / r, -1, 1)";
        let bell = format!("(1 - ({u}) * ({u}))");
        let sx = c.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("1 + l.k * m * {bell} * {bell}")))?;
        sx.SetReferenceParameter(h!("l"), &self.props)?;
        sx.SetScalarParameter(h!("r"), reach.max(1.0))?;
        sx.SetScalarParameter(h!("m"), (max - 1.0).max(0.0))?;
        v.StartAnimation(h!("Scale.X"), &sx)?;
        let sy = c.CreateExpressionAnimationWithExpression(h!("this.Target.Scale.X"))?;
        v.StartAnimation(h!("Scale.Y"), &sy)
    }
    /// Smoothly push neighboring icons sideways as the focused icon grows (dock spacing).
    /// Runs on the inner visual's `Offset.X` so it never collides with `glide` or `hop`/`dip`.
    pub fn attach_push(&self, holder: &Visual, inner: &Visual, reach: f32, push: f32) -> Result<()> {
        if push.abs() < 0.01 {
            return Ok(());
        }
        let c = inner.Compositor()?;
        let u = "Clamp((h.Offset.X + h.Size.X * 0.5 - l.x) / r, -1, 1)";
        let e = c.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("l.k * p * ({u}) * (1 - ({u}) * ({u}))")))?;
        e.SetReferenceParameter(h!("l"), &self.props)?;
        e.SetReferenceParameter(h!("h"), holder)?;
        e.SetScalarParameter(h!("r"), reach.max(1.0))?;
        e.SetScalarParameter(h!("p"), push)?;
        inner.StartAnimation(h!("Offset.X"), &e)
    }
    pub fn follow(&self, x: f32) -> Result<()> {
        self.props.InsertScalar(h!("x"), x)
    }
    /// 1 while the pointer is over the bar, 0 otherwise, with a soft easing curve.
    pub fn strength(&self, k: f32, time: Duration) -> Result<()> {
        let c = self.props.Compositor()?;
        let a = c.CreateScalarKeyFrameAnimation()?;
        a.InsertKeyFrameWithEasingFunction(1.0, k, &crate::glass::ease(&c)?)?;
        a.SetDuration(span(time.max(Duration::from_millis(1))))?;
        self.props.StartAnimation(h!("k"), &a)
    }
}
