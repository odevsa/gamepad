//! Diagnostics stick plot (FR-004-04): unit circle, deadzone rings, circularity
//! trace, raw dot and processed dot.

use gamepad_core::Vec2;
use gamepad_core::diagnostics::{CircularityTracker, Deadzone};
use gamepad_ui::theme::Theme;
use gpui::{
    App, BorderStyle, Bounds, Hsla, IntoElement, PathBuilder, Pixels, Styled, Window, canvas,
    point, px, quad, size,
};

/// Data for one plot.
#[derive(Debug, Clone)]
pub struct PlotData {
    /// Raw stick position.
    pub raw: Vec2,
    /// Processed stick position.
    pub processed: Vec2,
    /// Deadzone.
    pub deadzone: Deadzone,
    /// Max radius per sector.
    pub radii: [f32; CircularityTracker::SECTORS],
}

/// Points of the circularity trace in unit coordinates (Y up), skipping
/// unvisited sectors (radius 0). Sector centres are used as angles.
pub fn trace_points(radii: &[f32]) -> Vec<(f32, f32)> {
    let n = radii.len() as f32;
    radii
        .iter()
        .enumerate()
        .filter(|(_, r)| **r > 0.0)
        .map(|(i, r)| {
            let a = (i as f32 + 0.5) / n * std::f32::consts::TAU;
            (a.cos() * r, a.sin() * r)
        })
        .collect()
}

/// Square canvas plotting `data`.
pub fn stick_plot(data: PlotData, theme: &Theme) -> impl IntoElement {
    let c = theme.colors;
    let colors = (
        c.border_strong,
        c.warning,
        c.accent,
        c.text_muted,
        c.surface_raised,
        c.border,
    );
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _: &mut App| paint(&data, colors, bounds, window),
    )
    .size_full()
}

fn paint(
    data: &PlotData,
    (ring, warn, accent, muted, bg, grid): (Hsla, Hsla, Hsla, Hsla, Hsla, Hsla),
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let side = f32::from(bounds.size.width.min(bounds.size.height));
    let radius = side / 2.0 - 8.0;
    if radius <= 4.0 {
        return;
    }
    let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) / 2.0;
    let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) / 2.0;
    let to_px = |x: f32, y: f32| point(px(cx + x * radius), px(cy - y * radius));
    let clear = gpui::transparent_black();
    let mut circle = |r: f32, fill: Hsla, border: Hsla, w: f32| {
        let r = r * radius;
        let b = Bounds::new(
            point(px(cx - r), px(cy - r)),
            size(px(2.0 * r), px(2.0 * r)),
        );
        window.paint_quad(quad(b, px(r), fill, px(w), border, BorderStyle::Solid));
    };

    circle(1.0, bg, ring, 1.5);
    circle(data.deadzone.outer, clear, grid, 1.0);
    circle(
        data.deadzone.inner.max(0.001),
        warn.opacity(0.18),
        warn.opacity(0.7),
        1.0,
    );

    // Axes.
    for (a, b) in [((-1.0, 0.0), (1.0, 0.0)), ((0.0, -1.0), (0.0, 1.0))] {
        let mut path = PathBuilder::stroke(px(1.));
        path.move_to(to_px(a.0, a.1));
        path.line_to(to_px(b.0, b.1));
        if let Ok(path) = path.build() {
            window.paint_path(path, grid);
        }
    }

    // Circularity trace.
    let pts = trace_points(&data.radii);
    if pts.len() >= 2 {
        let mut path = PathBuilder::stroke(px(1.5));
        for (i, (x, y)) in pts.iter().enumerate() {
            if i == 0 {
                path.move_to(to_px(*x, *y))
            } else {
                path.line_to(to_px(*x, *y))
            }
        }
        if pts.len() == data.radii.len() {
            path.close();
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, accent.opacity(0.7));
        }
    }

    let mut dot = |v: Vec2, r: f32, fill: Hsla| {
        let p = to_px(v.x.clamp(-1.0, 1.0), v.y.clamp(-1.0, 1.0));
        let b = Bounds::new(
            point(p.x - px(r), p.y - px(r)),
            size(px(2.0 * r), px(2.0 * r)),
        );
        window.paint_quad(quad(b, px(r), fill, px(0.), clear, BorderStyle::Solid));
    };
    dot(data.raw, 4.0, muted);
    dot(data.processed, 5.5, accent);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trace_skips_unvisited_sectors() {
        // FR-004-04
        let mut radii = [0.0; 8];
        radii[0] = 1.0;
        radii[2] = 0.5;
        let pts = trace_points(&radii);
        assert_eq!(pts.len(), 2);
        let (x, y) = pts[0];
        assert!((x.hypot(y) - 1.0).abs() < 1e-5);
        assert!(
            x > 0.0 && y > 0.0,
            "first sector centre is in the first quadrant"
        );
    }
}
