//! Controller layout families, their labels and detection rules (spec 008, FR-003-07).

use crate::input::{Button, Side};
use serde::{Deserialize, Serialize};

/// Visual family of a controller. `Generic` is the fallback (FR-008-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LayoutKind {
    /// Microsoft Xbox One / Series.
    Xbox,
    /// Microsoft Xbox 360.
    Xbox360,
    /// Sony PlayStation 4 / 5.
    #[serde(rename = "playstation")]
    PlayStation,
    /// Sony PlayStation 3.
    #[serde(rename = "playstation3")]
    PlayStation3,
    /// Nintendo (Switch Pro, Joy-Con pair).
    Nintendo,
    /// A single left Joy-Con, held upright.
    JoyConLeft,
    /// A single right Joy-Con, held upright.
    JoyConRight,
    /// Anything else.
    #[default]
    Generic,
}

impl LayoutKind {
    /// Every family.
    pub const ALL: [LayoutKind; 8] = [
        LayoutKind::Xbox,
        LayoutKind::Xbox360,
        LayoutKind::PlayStation,
        LayoutKind::PlayStation3,
        LayoutKind::Nintendo,
        LayoutKind::JoyConLeft,
        LayoutKind::JoyConRight,
        LayoutKind::Generic,
    ];

    /// The only side a single Joy-Con has, `None` for complete controllers.
    pub const fn single_side(self) -> Option<Side> {
        match self {
            LayoutKind::JoyConLeft => Some(Side::Left),
            LayoutKind::JoyConRight => Some(Side::Right),
            _ => None,
        }
    }

    /// Whether this family has the stick and the trigger of `side` (FR-003-19).
    pub fn has_side(self, side: Side) -> bool {
        self.single_side().is_none_or(|only| only == side)
    }

    /// Whether this family has `button` (FR-003-19). A Joy-Con reports SL and SR in
    /// the shoulder slots of its missing half (FR-008-14).
    pub const fn has_button(self, button: Button) -> bool {
        use Button::*;
        match self {
            LayoutKind::JoyConLeft => {
                !matches!(button, South | East | West | North | Start | RightStick)
            }
            LayoutKind::JoyConRight => !matches!(
                button,
                DPadUp | DPadDown | DPadLeft | DPadRight | Select | LeftStick
            ),
            _ => true,
        }
    }

    /// How `button` is labelled on this family (FR-003-07).
    pub const fn label(self, button: Button) -> ButtonLabel {
        use Button::*;
        use ButtonLabel::{Arrow, Face, Text};
        use LayoutKind::*;
        match (self, button) {
            (_, DPadUp) => Arrow(Direction::Up),
            (_, DPadDown) => Arrow(Direction::Down),
            (_, DPadLeft) => Arrow(Direction::Left),
            (_, DPadRight) => Arrow(Direction::Right),

            (JoyConLeft, RightBumper) | (JoyConRight, LeftBumper) => Text("SL"),
            (JoyConLeft, RightTrigger) | (JoyConRight, LeftTrigger) => Text("SR"),
            (JoyConLeft, Mode) => Text("Capture"),

            (PlayStation | PlayStation3, South) => Face(FaceShape::Cross),
            (PlayStation | PlayStation3, East) => Face(FaceShape::Circle),
            (PlayStation | PlayStation3, West) => Face(FaceShape::Square),
            (PlayStation | PlayStation3, North) => Face(FaceShape::Triangle),
            (Nintendo | JoyConLeft | JoyConRight, South) => Text("B"),
            (Nintendo | JoyConLeft | JoyConRight, East) => Text("A"),
            (Nintendo | JoyConLeft | JoyConRight, West) => Text("Y"),
            (Nintendo | JoyConLeft | JoyConRight, North) => Text("X"),
            (Xbox | Xbox360 | Generic, South) => Text("A"),
            (Xbox | Xbox360 | Generic, East) => Text("B"),
            (Xbox | Xbox360 | Generic, West) => Text("X"),
            (Xbox | Xbox360 | Generic, North) => Text("Y"),

            (Xbox | Xbox360, LeftBumper) => Text("LB"),
            (Xbox | Xbox360, RightBumper) => Text("RB"),
            (Xbox | Xbox360, LeftTrigger) => Text("LT"),
            (Xbox | Xbox360, RightTrigger) => Text("RT"),
            (Xbox | Xbox360, LeftStick) => Text("LS"),
            (Xbox | Xbox360, RightStick) => Text("RS"),
            (Xbox, Select) => Text("View"),
            (Xbox, Start) => Text("Menu"),
            (Xbox360, Select) => Text("Back"),
            (Xbox360, Start) => Text("Start"),
            (Xbox | Xbox360, Mode) => Text("Guide"),

            (Nintendo | JoyConLeft, LeftBumper) => Text("L"),
            (Nintendo | JoyConRight, RightBumper) => Text("R"),
            (Nintendo | JoyConLeft, LeftTrigger) => Text("ZL"),
            (Nintendo | JoyConRight, RightTrigger) => Text("ZR"),
            (Nintendo | JoyConLeft | JoyConRight, LeftStick) => Text("LS"),
            (Nintendo | JoyConLeft | JoyConRight, RightStick) => Text("RS"),
            (Nintendo | JoyConLeft | JoyConRight, Select) => Text("-"),
            (Nintendo | JoyConLeft | JoyConRight, Start) => Text("+"),
            (Nintendo | JoyConRight, Mode) => Text("Home"),

            (PlayStation | PlayStation3 | Generic, LeftBumper) => Text("L1"),
            (PlayStation | PlayStation3 | Generic, RightBumper) => Text("R1"),
            (PlayStation | PlayStation3 | Generic, LeftTrigger) => Text("L2"),
            (PlayStation | PlayStation3 | Generic, RightTrigger) => Text("R2"),
            (PlayStation | PlayStation3 | Generic, LeftStick) => Text("L3"),
            (PlayStation | PlayStation3 | Generic, RightStick) => Text("R3"),
            (PlayStation, Select) => Text("Create"),
            (PlayStation, Start) => Text("Options"),
            (PlayStation | PlayStation3, Mode) => Text("PS"),
            (PlayStation3 | Generic, Select) => Text("Select"),
            (PlayStation3 | Generic, Start) => Text("Start"),
            (Generic, Mode) => Text("Mode"),
        }
    }

    /// Identity tint of a face button on this family, if it has one (FR-005-08).
    /// Nintendo Switch pads have none, like the real ones (FR-003-20).
    pub const fn face_tint(self, button: Button) -> Option<FaceTint> {
        use Button::*;
        use FaceTint::*;
        use LayoutKind::*;
        Some(match (self, button) {
            (Xbox | Xbox360 | Generic, South) => Green,
            (Xbox | Xbox360 | Generic, East) => Red,
            (Xbox | Xbox360 | Generic, West) => Blue,
            (Xbox | Xbox360 | Generic, North) => Yellow,
            (PlayStation | PlayStation3, South) => Blue,
            (PlayStation | PlayStation3, East) => Red,
            (PlayStation | PlayStation3, West) => Pink,
            (PlayStation | PlayStation3, North) => Green,
            _ => return None,
        })
    }
}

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

/// What is known about a device when choosing its layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceIdentity<'a> {
    /// USB vendor id.
    pub vendor_id: Option<u16>,
    /// USB product id.
    pub product_id: Option<u16>,
    /// Device name.
    pub name: &'a str,
}

/// One detection rule of `layouts.json` (FR-008-03).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutRule {
    /// Family to use when the rule matches.
    pub layout: LayoutKind,
    /// Vendor id as 4 hex digits, or `null` for any.
    #[serde(default)]
    pub vendor: Option<String>,
    /// Product id as 4 hex digits, or `null` for any.
    #[serde(default)]
    pub product: Option<String>,
    /// Case-insensitive name substring, or `null` for any.
    #[serde(default)]
    pub name_contains: Option<String>,
}

impl LayoutRule {
    /// Whether every non-null field matches (FR-008-04). A rule with no criteria never matches.
    pub fn matches(&self, id: &DeviceIdentity<'_>) -> bool {
        if self.vendor.is_none() && self.product.is_none() && self.name_contains.is_none() {
            return false;
        }
        hex_matches(self.vendor.as_deref(), id.vendor_id)
            && hex_matches(self.product.as_deref(), id.product_id)
            && self
                .name_contains
                .as_deref()
                .is_none_or(|needle| id.name.to_lowercase().contains(&needle.to_lowercase()))
    }
}

fn hex_matches(rule: Option<&str>, actual: Option<u16>) -> bool {
    match rule {
        None => true,
        Some(hex) => match (
            u16::from_str_radix(hex.trim_start_matches("0x"), 16),
            actual,
        ) {
            (Ok(want), Some(got)) => want == got,
            _ => false,
        },
    }
}

/// The `layouts.json` document.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LayoutRules {
    /// Schema version, currently 1.
    pub version: u32,
    /// Rules in priority order.
    pub rules: Vec<LayoutRule>,
}

/// Error parsing a layouts document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutRulesError(pub String);

impl std::fmt::Display for LayoutRulesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid layouts.json: {}", self.0)
    }
}

impl std::error::Error for LayoutRulesError {}

impl LayoutRules {
    /// Supported schema version.
    pub const VERSION: u32 = 1;

    /// Parses and validates a document (FR-008-03, FR-008-06).
    pub fn from_json(json: &str) -> Result<Self, LayoutRulesError> {
        let rules: LayoutRules =
            serde_json::from_str(json).map_err(|e| LayoutRulesError(e.to_string()))?;
        if rules.version != Self::VERSION {
            return Err(LayoutRulesError(format!(
                "unsupported version {} (expected {})",
                rules.version,
                Self::VERSION
            )));
        }
        Ok(rules)
    }

    /// Rules shipped in the binary (`data/layouts.json`).
    pub fn embedded() -> Self {
        // The embedded file is validated by a unit test; fall back to no rules
        // (Generic for everything) rather than panicking.
        Self::from_json(include_str!("../../../data/layouts.json")).unwrap_or_default()
    }

    /// First matching layout of `user` rules then `self`, else `Generic` (FR-008-04, FR-008-05).
    pub fn resolve(&self, user: Option<&LayoutRules>, id: &DeviceIdentity<'_>) -> LayoutKind {
        user.into_iter()
            .chain(std::iter::once(self))
            .flat_map(|r| r.rules.iter())
            .find(|rule| rule.matches(id))
            .map_or(LayoutKind::Generic, |rule| rule.layout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ident(vendor: Option<u16>, product: Option<u16>, name: &str) -> DeviceIdentity<'_> {
        DeviceIdentity {
            vendor_id: vendor,
            product_id: product,
            name,
        }
    }

    #[test]
    fn embedded_rules_parse() {
        // FR-008-03
        let rules = LayoutRules::from_json(include_str!("../../../data/layouts.json")).unwrap();
        assert!(!rules.rules.is_empty());
    }

    #[test]
    fn embedded_rules_cover_major_vendors_and_names() {
        // FR-008-07
        let rules = LayoutRules::embedded();
        let cases = [
            (
                ident(Some(0x045e), Some(0x0b13), "Xbox Wireless Controller"),
                LayoutKind::Xbox,
            ),
            (
                ident(Some(0x054c), Some(0x0ce6), "DualSense Wireless Controller"),
                LayoutKind::PlayStation,
            ),
            (
                ident(Some(0x054c), Some(0x09cc), "Wireless Controller"),
                LayoutKind::PlayStation,
            ),
            (
                ident(Some(0x057e), Some(0x2009), "Pro Controller"),
                LayoutKind::Nintendo,
            ),
            (
                ident(None, None, "Microsoft X-Box 360 pad"),
                LayoutKind::Xbox360,
            ),
            // FR-008-11
            (
                ident(Some(0x045e), Some(0x028e), "Controller"),
                LayoutKind::Xbox360,
            ),
            (
                ident(Some(0x045e), Some(0x02a1), "Wireless Receiver"),
                LayoutKind::Xbox360,
            ),
            (
                ident(
                    Some(0x054c),
                    Some(0x0268),
                    "Sony PLAYSTATION(R)3 Controller",
                ),
                LayoutKind::PlayStation3,
            ),
            (
                ident(None, None, "PLAYSTATION(R)3 Controller"),
                LayoutKind::PlayStation3,
            ),
            (
                ident(None, None, "PS3 Controller"),
                LayoutKind::PlayStation3,
            ),
            (
                ident(None, None, "Sony DualShock 4"),
                LayoutKind::PlayStation,
            ),
            (ident(None, None, "PS5 DualSense"), LayoutKind::PlayStation),
            (
                ident(None, None, "Nintendo Switch Pro Controller"),
                LayoutKind::Nintendo,
            ),
            (ident(None, None, "Joy-Con (L/R)"), LayoutKind::Nintendo),
            // FR-008-13
            (
                ident(Some(0x057e), Some(0x2006), "Nintendo Switch Left Joy-Con"),
                LayoutKind::JoyConLeft,
            ),
            (
                ident(Some(0x057e), Some(0x2007), "Nintendo Switch Right Joy-Con"),
                LayoutKind::JoyConRight,
            ),
            (ident(None, None, "Joy-Con (L)"), LayoutKind::JoyConLeft),
            (ident(None, None, "Joy-Con (R)"), LayoutKind::JoyConRight),
            (
                ident(
                    Some(0x057e),
                    Some(0x2006),
                    "Nintendo Switch Combined Joy-Cons",
                ),
                LayoutKind::Nintendo,
            ),
            (
                ident(Some(0x2dc8), Some(0x6001), "8BitDo SN30 Pro"),
                LayoutKind::Generic,
            ),
        ];
        for (id, expected) in cases {
            assert_eq!(rules.resolve(None, &id), expected, "{id:?}");
        }
    }

    #[test]
    fn unknown_device_is_generic() {
        // FR-008-05
        let rules = LayoutRules::embedded();
        assert_eq!(
            rules.resolve(None, &ident(None, None, "Foo Stick")),
            LayoutKind::Generic
        );
    }

    #[test]
    fn user_rules_win_over_embedded() {
        // FR-008-04
        let embedded = LayoutRules::embedded();
        let user = LayoutRules {
            version: 1,
            rules: vec![LayoutRule {
                layout: LayoutKind::Nintendo,
                vendor: Some("045E".into()),
                product: None,
                name_contains: None,
            }],
        };
        let id = ident(Some(0x045e), Some(1), "Xbox");
        assert_eq!(embedded.resolve(Some(&user), &id), LayoutKind::Nintendo);
    }

    #[test]
    fn all_non_null_fields_must_match() {
        // FR-008-04
        let rule = LayoutRule {
            layout: LayoutKind::Xbox,
            vendor: Some("045e".into()),
            product: Some("0b13".into()),
            name_contains: Some("ELITE".into()),
        };
        assert!(rule.matches(&ident(Some(0x045e), Some(0x0b13), "Xbox Elite pad")));
        assert!(!rule.matches(&ident(Some(0x045e), Some(0x0b12), "Xbox Elite pad")));
        assert!(!rule.matches(&ident(Some(0x045e), Some(0x0b13), "Xbox pad")));
        assert!(!rule.matches(&ident(None, Some(0x0b13), "Xbox Elite pad")));
    }

    #[test]
    fn empty_rule_never_matches() {
        // FR-008-04
        let rule = LayoutRule {
            layout: LayoutKind::Xbox,
            vendor: None,
            product: None,
            name_contains: None,
        };
        assert!(!rule.matches(&ident(Some(1), Some(2), "x")));
    }

    #[test]
    fn invalid_documents_are_rejected() {
        // FR-008-06 (BUG-02)
        assert!(LayoutRules::from_json("{").is_err());
        assert!(LayoutRules::from_json(r#"{"version":2,"rules":[]}"#).is_err());
        assert!(LayoutRules::from_json(r#"{"version":1,"rules":[{"layout":"sega"}]}"#).is_err());
    }

    #[test]
    fn every_layout_labels_every_button() {
        // FR-003-07
        for layout in LayoutKind::ALL {
            for &b in Button::ALL {
                if let ButtonLabel::Text(t) = layout.label(b) {
                    assert!(!t.is_empty() && t.is_ascii(), "{layout:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn layout_specific_labels() {
        // FR-003-07 (BUG-15)
        assert_eq!(
            LayoutKind::Xbox.label(Button::South),
            ButtonLabel::Text("A")
        );
        assert_eq!(
            LayoutKind::Nintendo.label(Button::South),
            ButtonLabel::Text("B")
        );
        assert_eq!(
            LayoutKind::Nintendo.label(Button::Start),
            ButtonLabel::Text("+")
        );
        assert_eq!(
            LayoutKind::PlayStation.label(Button::South),
            ButtonLabel::Face(FaceShape::Cross)
        );
        assert_eq!(
            LayoutKind::PlayStation.label(Button::LeftTrigger),
            ButtonLabel::Text("L2")
        );
        assert_eq!(
            LayoutKind::Xbox.label(Button::Select),
            ButtonLabel::Text("View")
        );
        assert_eq!(
            LayoutKind::Xbox360.label(Button::Select),
            ButtonLabel::Text("Back")
        );
        assert_eq!(
            LayoutKind::PlayStation3.label(Button::Start),
            ButtonLabel::Text("Start")
        );
        assert_eq!(
            LayoutKind::Generic.label(Button::DPadUp),
            ButtonLabel::Arrow(Direction::Up)
        );
    }

    #[test]
    fn a_joy_con_has_only_its_own_controls() {
        // FR-003-19
        for (layout, side, other) in [
            (LayoutKind::JoyConLeft, Side::Left, Side::Right),
            (LayoutKind::JoyConRight, Side::Right, Side::Left),
        ] {
            assert!(layout.has_side(side) && !layout.has_side(other));
            assert!(layout.has_button(Button::stick_click(side)));
            assert!(!layout.has_button(Button::stick_click(other)));
            let count = Button::ALL
                .iter()
                .filter(|b| layout.has_button(**b))
                .count();
            assert_eq!(count, 11, "{layout:?}");
            // SL and SR sit in the shoulder slots of the missing half.
            assert_eq!(
                layout.label(Button::trigger(other)),
                ButtonLabel::Text("SR")
            );
        }
        assert!(LayoutKind::JoyConLeft.has_button(Button::DPadUp));
        assert!(!LayoutKind::JoyConLeft.has_button(Button::South));
        assert!(LayoutKind::JoyConRight.has_button(Button::South));
        assert!(!LayoutKind::JoyConRight.has_button(Button::DPadUp));
        assert!(
            Button::ALL
                .iter()
                .all(|b| LayoutKind::Nintendo.has_button(*b))
        );
        assert!(Side::ALL.iter().all(|s| LayoutKind::Nintendo.has_side(*s)));
    }

    #[test]
    fn only_face_buttons_have_tints() {
        // FR-005-08, FR-003-20
        for layout in LayoutKind::ALL {
            let is_switch = matches!(
                layout,
                LayoutKind::Nintendo | LayoutKind::JoyConLeft | LayoutKind::JoyConRight
            );
            for &b in Button::ALL {
                let is_face = matches!(
                    b,
                    Button::South | Button::East | Button::West | Button::North
                );
                assert_eq!(
                    layout.face_tint(b).is_some(),
                    is_face && !is_switch,
                    "{layout:?} {b:?}"
                );
            }
        }
    }
}
