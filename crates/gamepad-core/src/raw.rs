//! Raw controls of unrecognised devices (FR-002-14 to FR-002-16): every axis and
//! button as the hardware declares it, without a gamepad meaning.

use crate::input::{Button, Edge, sanitize};

/// One axis or button.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawControl {
    /// Platform event code, unique among the axes or buttons of a device.
    pub code: u32,
    /// Axis position in `-1..=1`, or button value in `0..=1`.
    pub value: f32,
}

/// Every control of a device. A control is shown by its number: its position in
/// the list, from 1 (FR-002-15).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RawControls {
    axes: Vec<RawControl>,
    buttons: Vec<RawControl>,
}

impl RawControls {
    /// Controls declared by the device, in numbering order.
    pub fn new(axes: Vec<RawControl>, buttons: Vec<RawControl>) -> Self {
        Self { axes, buttons }
    }

    /// Axes, in numbering order.
    pub fn axes(&self) -> &[RawControl] {
        &self.axes
    }

    /// Buttons, in numbering order.
    pub fn buttons(&self) -> &[RawControl] {
        &self.buttons
    }

    /// Sets an axis position (clamped to `-1..=1`).
    pub fn set_axis(&mut self, code: u32, value: f32) {
        let index = position_or_insert(&mut self.axes, code);
        self.axes[index].value = sanitize(value).clamp(-1.0, 1.0);
    }

    /// Sets a button value (clamped to `0..=1`). Returns the button number and the
    /// press/release edge, if any.
    pub fn set_button(&mut self, code: u32, value: f32) -> Option<(usize, Edge)> {
        let index = position_or_insert(&mut self.buttons, code);
        let slot = &mut self.buttons[index];
        let was = slot.pressed();
        slot.value = sanitize(value).clamp(0.0, 1.0);
        Edge::between(was, slot.pressed()).map(|edge| (index + 1, edge))
    }
}

impl RawControl {
    /// Whether a button counts as pressed (FR-002-08).
    pub fn pressed(&self) -> bool {
        self.value >= Button::PRESS_THRESHOLD
    }
}

/// Index of `code`; an undeclared control is added in code order (FR-002-15).
fn position_or_insert(controls: &mut Vec<RawControl>, code: u32) -> usize {
    if let Some(index) = controls.iter().position(|c| c.code == code) {
        return index;
    }
    let index = controls
        .iter()
        .position(|c| c.code > code)
        .unwrap_or(controls.len());
    controls.insert(index, RawControl { code, value: 0.0 });
    index
}

#[cfg(test)]
mod tests {
    use super::*;

    fn controls(codes: &[u32]) -> Vec<RawControl> {
        codes
            .iter()
            .map(|&code| RawControl { code, value: 0.0 })
            .collect()
    }

    #[test]
    fn buttons_are_numbered_from_one_in_declared_order() {
        // FR-002-15, FR-003-17
        let mut raw = RawControls::new(vec![], controls(&[304, 305, 704, 256]));
        assert_eq!(raw.set_button(304, 1.0), Some((1, Edge::Pressed)));
        assert_eq!(raw.set_button(704, 1.0), Some((3, Edge::Pressed)));
        assert_eq!(raw.set_button(256, 1.0), Some((4, Edge::Pressed)));
        assert_eq!(raw.set_button(704, 1.0), None);
        assert_eq!(raw.set_button(704, 0.0), Some((3, Edge::Released)));
        assert_eq!(raw.buttons().len(), 4);
    }

    #[test]
    fn undeclared_controls_are_added_in_code_order() {
        // FR-002-15
        let mut raw = RawControls::default();
        for code in [5, 1, 3] {
            raw.set_axis(code, 0.5);
        }
        let codes: Vec<u32> = raw.axes().iter().map(|a| a.code).collect();
        assert_eq!(codes, [1, 3, 5]);
    }

    #[test]
    fn values_are_clamped_and_sanitized() {
        // FR-002-14
        let mut raw = RawControls::new(controls(&[0, 1]), vec![]);
        raw.set_axis(0, -3.0);
        raw.set_axis(1, f32::NAN);
        assert_eq!(raw.axes()[0].value, -1.0);
        assert_eq!(raw.axes()[1].value, 0.0);
    }
}
