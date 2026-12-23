//! Paints a [`Geometry`] with live input on a gpui canvas (spec 003).
//! Circles and rounded rectangles are GPU quads; only the body outline is a path.

use super::geometry::{
    Cmd, Control, Fit, Geometry, Pt, STICK_CAP_RATIO, Shape, geometry, illustration, stick_cap,
    trigger_opacity,
};
use gamepad_core::layout::{ButtonLabel, Direction, FaceShape, FaceTint, LayoutKind};
use gamepad_core::{Button, InputState, Side, Vec2};
use gamepad_ui::theme::Theme;
use gpui::{
    App, BorderStyle, Bounds, FontWeight, Hsla, IntoElement, PathBuilder, Pixels, SharedString,
    Styled, TextAlign, TextRun, Window, canvas, point, px, quad, size,
};

/// Everything the painter needs, copied out of the app state so the canvas
/// closure is `'static` and cheap (no locks, no allocation besides this struct).
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// Layout family.
    pub layout: LayoutKind,
    /// Button values `0..=1`.
    pub buttons: [f32; Button::COUNT],
    /// Raw stick positions.
    pub sticks: [Vec2; 2],
}

impl Snapshot {
    /// Captures the drawable part of an input state.
    pub fn capture(layout: LayoutKind, input: &InputState) -> Self {
        let mut buttons = [0.0; Button::COUNT];
        for &b in Button::ALL {
            buttons[b.index()] = input.button(b);
        }
        Self {
            layout,
            buttons,
            sticks: [input.stick(Side::Left), input.stick(Side::Right)],
        }
    }

    fn value(&self, b: Button) -> f32 {
        self.buttons[b.index()]
    }

    fn pressed(&self, b: Button) -> bool {
        self.value(b) >= Button::PRESS_THRESHOLD
    }
}

#[derive(Clone, Copy)]
struct Colors {
    line: Hsla,
    fill: Hsla,
    accent: Hsla,
    accent_soft: Hsla,
    muted: Hsla,
    surface: Hsla,
    green: Hsla,
    red: Hsla,
    blue: Hsla,
    yellow: Hsla,
    pink: Hsla,
}

impl Colors {
    fn from_theme(theme: &Theme) -> Self {
        let c = &theme.colors;
        Self {
            line: c.controller_line,
            fill: c.controller_fill,
            accent: c.accent,
            accent_soft: c.accent_soft,
            muted: c.text_muted,
            surface: c.surface,
            green: c.face_green,
            red: c.face_red,
            blue: c.face_blue,
            yellow: c.face_yellow,
            pink: c.face_pink,
        }
    }

    fn tint(&self, tint: FaceTint) -> Hsla {
        match tint {
            FaceTint::Green => self.green,
            FaceTint::Red => self.red,
            FaceTint::Blue => self.blue,
            FaceTint::Yellow => self.yellow,
            FaceTint::Pink => self.pink,
        }
    }
}

/// A canvas element drawing the controller for `snapshot`.
pub fn controller(snapshot: Snapshot, theme: &Theme) -> impl IntoElement {
    let colors = Colors::from_theme(theme);
    let stroke = theme.metrics.controller_stroke;
    canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| paint(&snapshot, colors, stroke, bounds, window, cx),
    )
    .size_full()
}

/// A canvas element with the "no controller" illustration: one line colour, no
/// labels (FR-001-12).
pub fn empty_illustration(theme: &Theme) -> impl IntoElement {
    let colors = Colors::from_theme(theme);
    let stroke = theme.metrics.controller_stroke;
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| paint_illustration(colors, stroke, bounds, window),
    )
    .size_full()
}

struct Painter<'a> {
    fit: Fit,
    stroke: Pixels,
    window: &'a mut Window,
}

impl Painter<'_> {
    fn pt(&self, p: Pt) -> gpui::Point<Pixels> {
        let (x, y) = self.fit.apply(p);
        point(px(x), px(y))
    }

    fn len(&self, v: f32) -> Pixels {
        px(v * self.fit.scale)
    }

    fn rrect(
        &mut self,
        (x, y, w, h, r): (f32, f32, f32, f32, f32),
        fill: Hsla,
        border: Hsla,
        border_w: Pixels,
    ) {
        let bounds = Bounds::new(self.pt((x, y)), size(self.len(w), self.len(h)));
        self.window.paint_quad(quad(
            bounds,
            self.len(r),
            fill,
            border_w,
            border,
            BorderStyle::Solid,
        ));
    }

    fn circle(&mut self, c: Pt, r: f32, fill: Hsla, border: Hsla, border_w: Pixels) {
        self.rrect(
            (c.0 - r, c.1 - r, 2.0 * r, 2.0 * r, r),
            fill,
            border,
            border_w,
        );
    }

    fn path(&mut self, cmds: &[Cmd], fill: Option<Hsla>, stroke: Option<(Hsla, Pixels)>) {
        let build = |mut b: PathBuilder, me: &Self| {
            for cmd in cmds {
                match *cmd {
                    Cmd::Move(p) => b.move_to(me.pt(p)),
                    Cmd::Line(p) => b.line_to(me.pt(p)),
                    Cmd::Cubic(a, c, e) => b.cubic_bezier_to(me.pt(e), me.pt(a), me.pt(c)),
                    Cmd::Close => b.close(),
                }
            }
            b.build().ok()
        };
        if let Some(color) = fill
            && let Some(path) = build(PathBuilder::fill(), self)
        {
            self.window.paint_path(path, color);
        }
        if let Some((color, width)) = stroke
            && let Some(path) = build(PathBuilder::stroke(width), self)
        {
            self.window.paint_path(path, color);
        }
    }

    fn polyline(&mut self, pts: &[Pt], closed: bool, color: Hsla, width: Pixels, filled: bool) {
        let mut cmds: Vec<Cmd> = Vec::with_capacity(pts.len() + 2);
        for (i, p) in pts.iter().enumerate() {
            cmds.push(if i == 0 { Cmd::Move(*p) } else { Cmd::Line(*p) });
        }
        if closed {
            cmds.push(Cmd::Close);
        }
        if filled {
            self.path(&cmds, Some(color), None);
        } else {
            self.path(&cmds, None, Some((color, width)));
        }
    }

    fn text(&mut self, text: &'static str, center: Pt, size_units: f32, color: Hsla, cx: &mut App) {
        let font_size = self.len(size_units).max(px(7.));
        let mut font = self.window.text_style().font();
        font.weight = FontWeight::SEMIBOLD;
        let run = TextRun {
            len: text.len(),
            font,
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = self.window.text_system().shape_line(
            SharedString::new_static(text),
            font_size,
            &[run],
            None,
        );
        let line_height = font_size * 1.2;
        let (cx_, cy_) = self.fit.apply(center);
        let origin = point(px(cx_) - line.width / 2.0, px(cy_) - line_height / 2.0);
        if let Err(e) = line.paint(origin, line_height, TextAlign::Left, None, self.window, cx) {
            log::debug!("label paint failed: {e}");
        }
    }
}

/// Fit and stroke width for `bounds`, `None` when there is no room.
fn fit_stroke(bounds: Bounds<Pixels>, stroke: f32) -> Option<(Fit, Pixels)> {
    let fit = Fit::new(
        f32::from(bounds.origin.x),
        f32::from(bounds.origin.y),
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
        0.04,
    );
    (fit.scale > 0.0).then(|| (fit, px(stroke * fit.scale.sqrt().clamp(0.75, 1.5))))
}

fn paint_illustration(colors: Colors, stroke: f32, bounds: Bounds<Pixels>, window: &mut Window) {
    let Some((fit, stroke)) = fit_stroke(bounds, stroke) else {
        return;
    };
    let mut p = Painter {
        fit,
        stroke,
        window,
    };
    let art = illustration();
    for shoulder in &art.shoulders {
        p.path(shoulder, Some(colors.fill), Some((colors.line, stroke)));
    }
    p.path(&art.body, Some(colors.fill), Some((colors.line, stroke)));
    for shape in &art.outlines {
        match shape {
            Shape::Circle(c, r) => p.circle(*c, *r, colors.fill, colors.line, stroke),
            Shape::RoundRect(x, y, w, h, r) => {
                p.rrect((*x, *y, *w, *h, *r), colors.fill, colors.line, stroke)
            }
            Shape::Polygon(pts) => p.polyline(pts, true, colors.line, stroke, false),
        }
    }
}

fn paint(
    snapshot: &Snapshot,
    colors: Colors,
    stroke: f32,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some((fit, stroke)) = fit_stroke(bounds, stroke) else {
        return;
    };
    let g: &Geometry = geometry(snapshot.layout);
    let mut p = Painter {
        fit,
        stroke,
        window,
    };
    let clear = gpui::transparent_black();

    // Body.
    p.path(&g.body, Some(colors.fill), Some((colors.line, stroke)));
    for deco in &g.decorations {
        match deco {
            Shape::RoundRect(x, y, w, h, r) => p.rrect(
                (*x, *y, *w, *h, *r),
                clear,
                colors.line.opacity(0.55),
                stroke,
            ),
            Shape::Circle(c, r) => p.circle(*c, *r, clear, colors.line.opacity(0.55), stroke),
            Shape::Polygon(pts) => p.polyline(pts, true, colors.line, stroke, false),
        }
    }

    for element in &g.elements {
        match (element.control, &element.shape) {
            (Control::Trigger(side), Shape::RoundRect(x, y, w, h, r)) => {
                let button = Button::trigger(side);
                let value = snapshot.value(button);
                p.rrect((*x, *y, *w, *h, *r), colors.fill, colors.line, stroke);
                // The whole shape lights up; its opacity is the analog value (FR-003-12).
                let accent = colors.accent.opacity(trigger_opacity(value));
                p.rrect((*x, *y, *w, *h, *r), accent, clear, px(0.));
                if let ButtonLabel::Text(label) = snapshot.layout.label(button) {
                    let color = if value > 0.55 {
                        colors.surface
                    } else {
                        colors.muted
                    };
                    p.text(label, (x + w / 2.0, y + h / 2.0), 12.0, color, cx);
                }
            }
            (Control::Stick(side), Shape::Circle(center, r)) => {
                let clicked = snapshot.pressed(Button::stick_click(side));
                let v = snapshot.sticks[side.index()];
                let ring = if clicked { colors.accent } else { colors.line };
                p.circle(
                    *center,
                    *r,
                    if clicked {
                        colors.accent_soft
                    } else {
                        colors.fill
                    },
                    ring,
                    stroke,
                );
                // Crosshair hints.
                let faint = colors.line.opacity(0.25);
                p.polyline(
                    &[
                        (center.0 - r * 0.8, center.1),
                        (center.0 + r * 0.8, center.1),
                    ],
                    false,
                    faint,
                    px(1.),
                    false,
                );
                p.polyline(
                    &[
                        (center.0, center.1 - r * 0.8),
                        (center.0, center.1 + r * 0.8),
                    ],
                    false,
                    faint,
                    px(1.),
                    false,
                );
                let cap = stick_cap(*center, *r, v.x, v.y);
                let moved = v.length() > 0.08;
                let cap_fill = if moved || clicked {
                    colors.accent
                } else {
                    colors.fill
                };
                let cap_border = if moved || clicked {
                    colors.accent
                } else {
                    colors.line
                };
                p.circle(cap, r * STICK_CAP_RATIO, cap_fill, cap_border, stroke);
            }
            (Control::Button(button), shape) => {
                paint_button(&mut p, snapshot, colors, button, shape, cx)
            }
            _ => {}
        }
    }
}

fn paint_button(
    p: &mut Painter<'_>,
    s: &Snapshot,
    colors: Colors,
    button: Button,
    shape: &Shape,
    cx: &mut App,
) {
    let pressed = s.pressed(button);
    let stroke = p.stroke;
    let tint = s.layout.face_tint(button).map(|t| colors.tint(t));
    let (fill, border, label_color) = match (tint, pressed) {
        (Some(t), true) => (t, t, colors.surface),
        (Some(t), false) => (colors.fill, t.opacity(0.9), t),
        (None, true) => (colors.accent, colors.accent, colors.surface),
        (None, false) => (colors.fill, colors.line, colors.muted),
    };
    match shape {
        // D-pad arms live inside the stroked cross: fill only, and only when pressed.
        Shape::RoundRect(x, y, w, h, r) if button.is_dpad() => {
            if pressed {
                p.rrect(
                    (*x, *y, *w, *h, *r),
                    colors.accent,
                    gpui::transparent_black(),
                    px(0.),
                );
            }
        }
        Shape::Circle(c, r) => p.circle(*c, *r, fill, border, stroke),
        Shape::RoundRect(x, y, w, h, r) => p.rrect((*x, *y, *w, *h, *r), fill, border, stroke),
        Shape::Polygon(pts) => {
            p.polyline(pts, true, fill, stroke, true);
            p.polyline(pts, true, border, stroke, false);
        }
    }
    let center = shape.center();
    match s.layout.label(button) {
        ButtonLabel::Face(face) => paint_face_shape(p, face, center, label_color),
        ButtonLabel::Arrow(dir) => {
            let (x, y) = center;
            let label_color = if pressed {
                colors.surface
            } else {
                colors.muted
            };
            let k = 4.5;
            let tri = match dir {
                Direction::Up => [(x, y - k), (x - k, y + k * 0.6), (x + k, y + k * 0.6)],
                Direction::Down => [(x, y + k), (x - k, y - k * 0.6), (x + k, y - k * 0.6)],
                Direction::Left => [(x - k, y), (x + k * 0.6, y - k), (x + k * 0.6, y + k)],
                Direction::Right => [(x + k, y), (x - k * 0.6, y - k), (x - k * 0.6, y + k)],
            };
            p.polyline(&tri, true, label_color, px(1.), true);
        }
        ButtonLabel::Text(text) => {
            let size = match button {
                Button::South | Button::East | Button::West | Button::North => 12.0,
                Button::LeftBumper | Button::RightBumper => 9.5,
                // SR of a Joy-Con: a plain button in a trigger slot (FR-003-18).
                Button::LeftTrigger | Button::RightTrigger => 9.5,
                _ => 0.0, // menu/mode labels are listed in the side panel
            };
            if size > 0.0 {
                p.text(text, center, size, label_color, cx);
            }
        }
    }
}

fn paint_face_shape(p: &mut Painter<'_>, face: FaceShape, (x, y): Pt, color: Hsla) {
    let k = 5.5;
    let w = px((1.8 * p.fit.scale.sqrt()).max(1.2));
    match face {
        FaceShape::Cross => {
            p.polyline(&[(x - k, y - k), (x + k, y + k)], false, color, w, false);
            p.polyline(&[(x + k, y - k), (x - k, y + k)], false, color, w, false);
        }
        FaceShape::Circle => p.circle((x, y), k, gpui::transparent_black(), color, w),
        FaceShape::Square => p.rrect(
            (x - k, y - k, 2.0 * k, 2.0 * k, 1.0),
            gpui::transparent_black(),
            color,
            w,
        ),
        FaceShape::Triangle => p.polyline(
            &[
                (x, y - k * 1.1),
                (x + k * 1.1, y + k * 0.8),
                (x - k * 1.1, y + k * 0.8),
            ],
            true,
            color,
            w,
            false,
        ),
    }
}
