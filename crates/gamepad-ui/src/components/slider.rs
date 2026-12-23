//! Horizontal slider with mouse drag and keyboard arrows (FR-010-03, FR-010-06).

use super::persistent_focus;
use crate::theme::ActiveTheme;
use gpui::{
    App, Bounds, DispatchPhase, ElementId, InteractiveElement, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce,
    Styled, Window, canvas, div, px, relative,
};
use std::rc::Rc;
use std::sync::Arc;

/// Fraction `0..=1` of `value` within `[min, max]`.
pub fn value_fraction(value: f32, min: f32, max: f32) -> f32 {
    if max <= min {
        0.0
    } else {
        ((value - min) / (max - min)).clamp(0.0, 1.0)
    }
}

/// Fraction `0..=1` of horizontal position `x` over a track starting at `left` with `width`.
pub fn fraction_at(x: f32, left: f32, width: f32) -> f32 {
    if width <= 0.0 {
        0.0
    } else {
        ((x - left) / width).clamp(0.0, 1.0)
    }
}

/// Snaps `value` to the nearest multiple of `step` from `min`, clamped to the range.
pub fn snap(value: f32, step: f32, min: f32, max: f32) -> f32 {
    let v = if step > 0.0 {
        min + ((value - min) / step).round() * step
    } else {
        value
    };
    // Round away floating noise so 0.1 + 0.2 shows as 0.3.
    ((v * 1e4).round() / 1e4).clamp(min, max)
}

type ChangeHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

#[derive(Default)]
struct SliderState {
    dragging: bool,
    bounds: Option<Bounds<Pixels>>,
}

/// A value slider.
///
/// ```ignore
/// Slider::new("inner", 0.05, 0.0, 0.5).step(0.01).on_change(|v, window, cx| { /* … */ })
/// ```
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    on_change: Option<ChangeHandler>,
}

impl Slider {
    /// New slider.
    pub fn new(id: impl Into<ElementId>, value: f32, min: f32, max: f32) -> Self {
        Self {
            id: id.into(),
            value,
            min,
            max,
            step: 0.01,
            on_change: None,
        }
    }

    /// Step for snapping and arrow keys.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// Called with the new value while dragging or on arrow keys.
    pub fn on_change(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = persistent_focus(&self.id, window, cx);
        let state = window.use_keyed_state(
            ElementId::NamedChild(Arc::new(self.id.clone()), "state".into()),
            cx,
            |_, _| SliderState::default(),
        );
        let theme = cx.theme().clone();
        let c = theme.colors;
        let fraction = value_fraction(self.value, self.min, self.max);
        let (min, max, step) = (self.min, self.max, self.step);
        let on_change = self.on_change.clone();
        let value = self.value;

        let emit = move |x: Pixels,
                         bounds: Bounds<Pixels>,
                         handler: &Option<ChangeHandler>,
                         window: &mut Window,
                         cx: &mut App| {
            let f = fraction_at(
                f32::from(x),
                f32::from(bounds.origin.x),
                f32::from(bounds.size.width),
            );
            let v = snap(min + f * (max - min), step, min, max);
            if let Some(handler) = handler {
                handler(v, window, cx);
            }
        };

        let down_state = state.clone();
        let down_handler = on_change.clone();
        let key_handler = on_change.clone();
        let paint_state = state.clone();
        let paint_handler = on_change;
        let ring = c.focus_ring;

        div()
            .id(self.id)
            .track_focus(&focus)
            .relative()
            .h(px(24.))
            .w_full()
            .min_w(px(80.))
            .flex()
            .items_center()
            .cursor_pointer()
            .rounded(px(theme.metrics.radius_sm))
            .border_1()
            .border_color(gpui::transparent_black())
            .focus_visible(move |s| s.border_color(ring))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let delta = match event.keystroke.key.as_str() {
                    "left" | "down" => -step,
                    "right" | "up" => step,
                    _ => return,
                };
                if let Some(handler) = &key_handler {
                    handler(snap(value + delta, step, min, max), window, cx);
                }
                cx.stop_propagation();
            })
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    let bounds = down_state.update(cx, |s, _| {
                        s.dragging = true;
                        s.bounds
                    });
                    if let Some(bounds) = bounds {
                        emit(event.position.x, bounds, &down_handler, window, cx);
                    }
                },
            )
            .child(
                // Track
                div()
                    .absolute()
                    .left(px(8.))
                    .right(px(8.))
                    .h(px(4.))
                    .rounded_full()
                    .bg(c.surface_raised)
                    .child(
                        div()
                            .h_full()
                            .w(relative(fraction))
                            .rounded_full()
                            .bg(c.accent),
                    )
                    .child(
                        // Thumb
                        div()
                            .absolute()
                            .top(px(-6.))
                            .left(relative(fraction))
                            .ml(px(-8.))
                            .size(px(16.))
                            .rounded_full()
                            .bg(c.surface)
                            .border_2()
                            .border_color(c.accent)
                            .shadow_sm(),
                    )
                    .child(
                        canvas(
                            move |bounds, _, cx| {
                                paint_state.update(cx, |s, _| s.bounds = Some(bounds));
                                (paint_state.clone(), paint_handler.clone())
                            },
                            move |_, (state, handler), window, _| {
                                let move_state = state.clone();
                                window.on_mouse_event(
                                    move |event: &MouseMoveEvent, phase, window, cx| {
                                        if phase != DispatchPhase::Bubble {
                                            return;
                                        }
                                        let (dragging, bounds) = {
                                            let s = move_state.read(cx);
                                            (s.dragging, s.bounds)
                                        };
                                        if let (true, Some(bounds)) = (dragging, bounds)
                                            && event.pressed_button == Some(MouseButton::Left)
                                        {
                                            emit(event.position.x, bounds, &handler, window, cx);
                                        }
                                    },
                                );
                                window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                                    state.update(cx, |s, _| s.dragging = false);
                                });
                            },
                        )
                        .absolute()
                        .size_full(),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fraction_maths() {
        // FR-010-06
        assert!((value_fraction(0.25, 0.0, 0.5) - 0.5).abs() < 1e-6);
        assert_eq!(value_fraction(2.0, 0.0, 1.0), 1.0);
        assert_eq!(value_fraction(1.0, 1.0, 1.0), 0.0);
        assert!((fraction_at(150.0, 100.0, 200.0) - 0.25).abs() < 1e-6);
        assert_eq!(fraction_at(0.0, 100.0, 200.0), 0.0);
        assert_eq!(fraction_at(5.0, 0.0, 0.0), 0.0);
    }

    #[test]
    fn snapping() {
        // FR-010-06
        assert!((snap(0.123, 0.01, 0.0, 1.0) - 0.12).abs() < 1e-6);
        assert!((snap(0.1 + 0.2, 0.1, 0.0, 1.0) - 0.3).abs() < 1e-6);
        assert_eq!(snap(5.0, 0.5, 0.0, 1.0), 1.0);
        assert_eq!(snap(0.37, 0.0, 0.0, 1.0), 0.37);
    }
}
