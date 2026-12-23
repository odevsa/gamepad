//! Window chrome drawn by the app: title bar and client-side frame (spec 012).

use super::IconButton;
use crate::icon::IconName;
use crate::theme::ActiveTheme;
use gpui::{
    AnyElement, App, Bounds, BoxShadow, Corners, CursorStyle, Decorations, FontWeight,
    HitboxBehavior, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Point,
    RenderOnce, ResizeEdge, SharedString, Size, StatefulInteractiveElement, Styled, Tiling, Window,
    WindowControlArea, canvas, div, point, prelude::FluentBuilder, px,
};

/// Title bar height.
const TITLE_BAR_HEIGHT: f32 = 40.0;
/// Room for the native macOS window buttons.
const MACOS_BUTTONS_WIDTH: f32 = 80.0;
/// Invisible margin around a client-decorated window: shadow and resize handles.
const FRAME_INSET: f32 = 10.0;

const MACOS: bool = cfg!(target_os = "macos");
const WINDOWS: bool = cfg!(target_os = "windows");

/// Tiling state when the app draws the window frame, `None` when the OS does.
fn client_tiling(window: &Window) -> Option<Tiling> {
    match window.window_decorations() {
        Decorations::Client { tiling } if !MACOS && !WINDOWS => Some(tiling),
        _ => None,
    }
}

/// Corner radii of the window content. gpui clips to rectangles, so an element that
/// paints its background into a window corner must round that corner itself.
pub fn window_corners(window: &Window, cx: &App) -> Corners<Pixels> {
    client_tiling(window).map_or_else(Corners::default, |tiling| {
        corner_radii(tiling, px(cx.theme().metrics.radius_lg))
    })
}

fn corner_radii(tiling: Tiling, radius: Pixels) -> Corners<Pixels> {
    let corner = |a: bool, b: bool| if a || b { px(0.) } else { radius };
    Corners {
        top_left: corner(tiling.top, tiling.left),
        top_right: corner(tiling.top, tiling.right),
        bottom_right: corner(tiling.bottom, tiling.right),
        bottom_left: corner(tiling.bottom, tiling.left),
    }
}

/// Window edge under `pos`, if it is on the resize margin (FR-012-05). Corners reach
/// twice the margin along each side so they are easy to grab.
fn resize_edge(
    pos: Point<Pixels>,
    size: Size<Pixels>,
    margin: Pixels,
    tiling: Tiling,
) -> Option<ResizeEdge> {
    let near = |m: Pixels| {
        (
            pos.y < m && !tiling.top,
            pos.y > size.height - m && !tiling.bottom,
            pos.x < m && !tiling.left,
            pos.x > size.width - m && !tiling.right,
        )
    };
    let (top, bottom, left, right) = near(margin);
    if !(top || bottom || left || right) {
        return None;
    }
    let (near_top, near_bottom, near_left, near_right) = near(margin * 2.0);
    Some(match (near_top, near_bottom, near_left, near_right) {
        (true, _, true, _) => ResizeEdge::TopLeft,
        (true, _, _, true) => ResizeEdge::TopRight,
        (_, true, true, _) => ResizeEdge::BottomLeft,
        (_, true, _, true) => ResizeEdge::BottomRight,
        _ if top => ResizeEdge::Top,
        _ if bottom => ResizeEdge::Bottom,
        _ if left => ResizeEdge::Left,
        _ => ResizeEdge::Right,
    })
}

fn resize_cursor(edge: ResizeEdge) -> CursorStyle {
    match edge {
        ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
        ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
        ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}

/// Root element of a window without a system title bar. Under client-side
/// decorations it adds border, rounded corners, shadow and resize handles; otherwise
/// it only fills the window.
///
/// ```ignore
/// WindowFrame::new().child(TitleBar::new("Gamepad", "Close")).child(content)
/// ```
#[derive(IntoElement, Default)]
pub struct WindowFrame {
    children: Vec<AnyElement>,
}

impl WindowFrame {
    /// New frame; children stack vertically.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for WindowFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for WindowFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = cx.theme().colors;
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .bg(c.background)
            .children(self.children);
        let Some(tiling) = client_tiling(window) else {
            return content.into_any_element();
        };
        let corners = window_corners(window, cx);
        let margin = px(FRAME_INSET);
        window.set_client_inset(margin);

        let handles = canvas(
            |_, window, _| {
                let bounds = Bounds::new(point(px(0.), px(0.)), window.viewport_size());
                window.insert_hitbox(bounds, HitboxBehavior::Normal)
            },
            move |_, hitbox, window, _| {
                let (pos, size) = (window.mouse_position(), window.viewport_size());
                if let Some(edge) = resize_edge(pos, size, margin, tiling) {
                    window.set_cursor_style(resize_cursor(edge), &hitbox);
                }
            },
        )
        .size_full()
        .absolute();

        div()
            .id("window-frame")
            .size_full()
            .when(!tiling.top, |d| d.pt(margin))
            .when(!tiling.bottom, |d| d.pb(margin))
            .when(!tiling.left, |d| d.pl(margin))
            .when(!tiling.right, |d| d.pr(margin))
            .on_mouse_move(|_, window, _| window.refresh())
            .on_mouse_down(MouseButton::Left, move |e, window, _| {
                if let Some(edge) = resize_edge(e.position, window.viewport_size(), margin, tiling)
                {
                    window.start_window_resize(edge);
                }
            })
            .child(handles)
            .child(
                content
                    .cursor(CursorStyle::Arrow)
                    .border_color(c.border_strong)
                    .when(!tiling.top, |d| d.border_t_1())
                    .when(!tiling.bottom, |d| d.border_b_1())
                    .when(!tiling.left, |d| d.border_l_1())
                    .when(!tiling.right, |d| d.border_r_1())
                    .rounded_tl(corners.top_left)
                    .rounded_tr(corners.top_right)
                    .rounded_bl(corners.bottom_left)
                    .rounded_br(corners.bottom_right)
                    .when(!tiling.is_tiled(), |d| {
                        d.shadow(vec![
                            BoxShadow::new(px(0.), px(0.), c.overlay).blur_radius(margin / 2.0),
                        ])
                    })
                    // Moves inside the content must not repaint for the resize cursor.
                    .on_mouse_move(|_, _, cx| cx.stop_propagation()),
            )
            .into_any_element()
    }
}

/// Title bar drawn inside the app: drag to move, double-click to maximise or restore,
/// and a close button where the OS does not provide one.
#[derive(IntoElement)]
pub struct TitleBar {
    title: SharedString,
    close_label: SharedString,
    icon: Option<AnyElement>,
}

impl TitleBar {
    /// New title bar; `close_label` is the tooltip of the close button.
    pub fn new(title: impl Into<SharedString>, close_label: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            close_label: close_label.into(),
            icon: None,
        }
    }

    /// Product icon before the title.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The move starts on the first drag, not on press: the compositor swallows the
        // events that follow, which would make a double-click impossible.
        let pressed = window.use_keyed_state("title-bar-pressed", cx, |_, _| false);
        let (press, release, release_out, drag) =
            (pressed.clone(), pressed.clone(), pressed.clone(), pressed);
        let corners = window_corners(window, cx);
        let shows_close = WINDOWS || client_tiling(window).is_some();
        let c = cx.theme().colors;
        div()
            .id("title-bar")
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .w_full()
            .h(px(TITLE_BAR_HEIGHT))
            .pl(px(if MACOS { MACOS_BUTTONS_WIDTH } else { 16.0 }))
            .pr_1()
            .bg(c.surface)
            .border_b_1()
            .border_color(c.border)
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                press.update(cx, |pressed, _| *pressed = true)
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                release.update(cx, |pressed, _| *pressed = false)
            })
            .on_mouse_down_out(move |_, _, cx| {
                release_out.update(cx, |pressed, _| *pressed = false)
            })
            .on_mouse_move(move |e, window, cx| {
                let was_pressed = drag.update(cx, |pressed, _| std::mem::take(pressed));
                if was_pressed && e.dragging() {
                    window.start_window_move();
                }
            })
            .on_mouse_down(MouseButton::Right, |e, window, _| {
                window.show_window_menu(e.position)
            })
            // Windows handles dragging and double-click natively in this area.
            .when(WINDOWS, |d| d.window_control_area(WindowControlArea::Drag))
            .when(!WINDOWS, |d| {
                d.on_click(|e, window, _| {
                    if e.click_count() == 2 {
                        if MACOS {
                            window.titlebar_double_click();
                        } else {
                            window.zoom_window();
                        }
                    }
                })
            })
            .children(self.icon)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title),
            )
            .when(shows_close, |d| {
                // `occlude` keeps presses on the button from dragging the window.
                d.child(
                    div().flex_none().occlude().child(
                        IconButton::new("window-close", IconName::Close, self.close_label)
                            .on_click(|_, window, _| window.remove_window()),
                    ),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::size;

    fn edge(x: f32, y: f32, tiling: Tiling) -> Option<ResizeEdge> {
        resize_edge(
            point(px(x), px(y)),
            size(px(800.), px(600.)),
            px(10.),
            tiling,
        )
    }

    #[test]
    fn resize_edges_cover_the_margin_only() {
        // FR-012-05
        let free = Tiling::default();
        assert_eq!(edge(400., 300., free), None);
        assert_eq!(edge(400., 11., free), None);
        assert_eq!(edge(400., 5., free), Some(ResizeEdge::Top));
        assert_eq!(edge(400., 595., free), Some(ResizeEdge::Bottom));
        assert_eq!(edge(5., 300., free), Some(ResizeEdge::Left));
        assert_eq!(edge(795., 300., free), Some(ResizeEdge::Right));
        assert_eq!(edge(5., 15., free), Some(ResizeEdge::TopLeft));
        assert_eq!(edge(785., 5., free), Some(ResizeEdge::TopRight));
        assert_eq!(edge(15., 595., free), Some(ResizeEdge::BottomLeft));
        assert_eq!(edge(795., 595., free), Some(ResizeEdge::BottomRight));
    }

    #[test]
    fn tiled_sides_neither_resize_nor_round() {
        // FR-012-05
        assert_eq!(edge(5., 5., Tiling::tiled()), None);
        let left = Tiling {
            left: true,
            ..Tiling::default()
        };
        assert_eq!(edge(5., 300., left), None);
        assert_eq!(edge(5., 5., left), Some(ResizeEdge::Top));
        let radii = corner_radii(left, px(12.));
        assert_eq!((radii.top_left, radii.bottom_left), (px(0.), px(0.)));
        assert_eq!((radii.top_right, radii.bottom_right), (px(12.), px(12.)));
    }
}
