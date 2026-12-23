//! What a layout is made of. Each layout file fills one [`LayoutDef`] (ADR-0010).

use super::shapes::Geometry;
use crate::{Button, Side};

/// Direction of a d-pad arrow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Up.
    Up,
    /// Down.
    Down,
    /// Left.
    Left,
    /// Right.
    Right,
}

/// PlayStation face-button symbols, drawn as vector shapes (FR-003-08).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FaceShape {
    /// ✕
    Cross,
    /// ○
    Circle,
    /// □
    Square,
    /// △
    Triangle,
}

/// Identity colour of a face button, mapped to a theme token by the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FaceTint {
    /// Green.
    Green,
    /// Red.
    Red,
    /// Blue.
    Blue,
    /// Yellow.
    Yellow,
    /// Pink.
    Pink,
}

/// How a button is labelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ButtonLabel {
    /// Plain ASCII text (product nomenclature, not translated).
    Text(&'static str),
    /// A vector shape.
    Face(FaceShape),
    /// A d-pad arrow (icon).
    Arrow(Direction),
}

/// Everything the app knows about one controller family.
pub(super) struct LayoutDef {
    /// Product name, never translated. `None` for the generic layout.
    pub name: Option<&'static str>,
    /// A / B / X / Y or their equivalents.
    pub face: FaceButtons,
    /// Names of the other buttons.
    pub labels: Labels,
    /// The only side a single Joy-Con has, `None` for complete controllers.
    pub single_side: Option<Side>,
    /// Buttons the controller does not have.
    pub missing: &'static [Button],
    /// Builds the drawing; called once, then cached.
    pub geometry: fn() -> Geometry,
}

/// Names of the buttons that are neither face buttons nor d-pad directions.
pub(super) struct Labels {
    /// Left and right bumper.
    pub bumpers: [&'static str; 2],
    /// Left and right trigger.
    pub triggers: [&'static str; 2],
    /// Left and right stick click.
    pub sticks: [&'static str; 2],
    /// Select / Back / −.
    pub select: &'static str,
    /// Start / Menu / +.
    pub start: &'static str,
    /// Guide / Home / PS.
    pub mode: &'static str,
}

/// Label and identity tint of the four face buttons.
pub(super) struct FaceButtons {
    /// Lower button.
    pub south: Face,
    /// Right button.
    pub east: Face,
    /// Left button.
    pub west: Face,
    /// Upper button.
    pub north: Face,
}

/// Label and identity tint of one face button.
pub(super) type Face = (ButtonLabel, Option<FaceTint>);

impl FaceButtons {
    /// Xbox order and colours.
    pub const XBOX: Self = Self {
        south: (ButtonLabel::Text("A"), Some(FaceTint::Green)),
        east: (ButtonLabel::Text("B"), Some(FaceTint::Red)),
        west: (ButtonLabel::Text("X"), Some(FaceTint::Blue)),
        north: (ButtonLabel::Text("Y"), Some(FaceTint::Yellow)),
    };

    /// PlayStation symbols and colours.
    pub const PLAYSTATION: Self = Self {
        south: (ButtonLabel::Face(FaceShape::Cross), Some(FaceTint::Blue)),
        east: (ButtonLabel::Face(FaceShape::Circle), Some(FaceTint::Red)),
        west: (ButtonLabel::Face(FaceShape::Square), Some(FaceTint::Pink)),
        north: (
            ButtonLabel::Face(FaceShape::Triangle),
            Some(FaceTint::Green),
        ),
    };

    /// Nintendo order, without colours like the real pads (FR-003-20, FR-003-21).
    pub const NINTENDO: Self = Self {
        south: (ButtonLabel::Text("B"), None),
        east: (ButtonLabel::Text("A"), None),
        west: (ButtonLabel::Text("Y"), None),
        north: (ButtonLabel::Text("X"), None),
    };
}

impl LayoutDef {
    /// How `button` is labelled (FR-003-07).
    pub fn label(&self, button: Button) -> ButtonLabel {
        use ButtonLabel::{Arrow, Text};
        let l = &self.labels;
        match button {
            Button::South => self.face.south.0,
            Button::East => self.face.east.0,
            Button::West => self.face.west.0,
            Button::North => self.face.north.0,
            Button::DPadUp => Arrow(Direction::Up),
            Button::DPadDown => Arrow(Direction::Down),
            Button::DPadLeft => Arrow(Direction::Left),
            Button::DPadRight => Arrow(Direction::Right),
            Button::LeftBumper => Text(l.bumpers[0]),
            Button::RightBumper => Text(l.bumpers[1]),
            Button::LeftTrigger => Text(l.triggers[0]),
            Button::RightTrigger => Text(l.triggers[1]),
            Button::LeftStick => Text(l.sticks[0]),
            Button::RightStick => Text(l.sticks[1]),
            Button::Select => Text(l.select),
            Button::Start => Text(l.start),
            Button::Mode => Text(l.mode),
            Button::Capture => Text("Capture"),
        }
    }

    /// Identity tint of a face button, if it has one (FR-005-08).
    pub fn face_tint(&self, button: Button) -> Option<FaceTint> {
        match button {
            Button::South => self.face.south.1,
            Button::East => self.face.east.1,
            Button::West => self.face.west.1,
            Button::North => self.face.north.1,
            _ => None,
        }
    }
}
