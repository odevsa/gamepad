//! Controller layouts: names, labels, drawings and detection (specs 003 and 008).
//!
//! **One file per controller** (ADR-0010). To add one, write its file with a `LAYOUT`
//! and register it here: a `mod` line and a line in [`layouts!`]. The enum, the list of
//! layouts, the lookups and the cached drawing all come from that line.

mod definition;
mod illustration;
mod rules;
mod shapes;

mod generic;
mod joy_con;
mod nintendo;
mod playstation;
mod playstation_3;
mod playstation_5;
mod wii_u_pro;
mod xbox;
mod xbox_360;
mod xbox_series;

pub use definition::{ButtonLabel, Direction, FaceShape, FaceTint};
pub use illustration::{Illustration, illustration};
pub use rules::{DeviceIdentity, LayoutRule, LayoutRules, LayoutRulesError};
pub use shapes::{Cmd, Control, Element, Geometry, Pt, STICK_CAP_RATIO, Shape, VIEW_H, VIEW_W};

use crate::input::{Button, Side};
use definition::LayoutDef;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

macro_rules! layouts {
    ($( $(#[$meta:meta])* $kind:ident = $id:literal => $def:path ),* $(,)?) => {
        /// Visual family of a controller. `Generic` is the fallback (FR-008-05).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
        pub enum LayoutKind { $( $(#[$meta])* #[serde(rename = $id)] $kind ),* }

        impl LayoutKind {
            /// Every family, in declaration order.
            pub const ALL: &'static [LayoutKind] = &[ $( LayoutKind::$kind ),* ];

            fn definition(self) -> &'static LayoutDef {
                match self { $( LayoutKind::$kind => &$def ),* }
            }

            /// The drawing of this family, built once and cached (FR-003-02).
            pub fn geometry(self) -> &'static Geometry {
                match self {
                    $( LayoutKind::$kind => {
                        static CACHE: LazyLock<Geometry> = LazyLock::new(|| ($def.geometry)());
                        &CACHE
                    } ),*
                }
            }
        }
    };
}

// Kind = id in `layouts.json` => definition.
layouts! {
    /// Microsoft Xbox One.
    Xbox = "xbox" => xbox::LAYOUT,
    /// Microsoft Xbox Series X|S.
    XboxSeries = "xbox-series" => xbox_series::LAYOUT,
    /// Microsoft Xbox 360.
    Xbox360 = "xbox360" => xbox_360::LAYOUT,
    /// Sony PlayStation 4.
    PlayStation = "playstation" => playstation::LAYOUT,
    /// Sony PlayStation 5.
    PlayStation5 = "playstation5" => playstation_5::LAYOUT,
    /// Sony PlayStation 3.
    PlayStation3 = "playstation3" => playstation_3::LAYOUT,
    /// Nintendo (Switch Pro).
    Nintendo = "nintendo" => nintendo::LAYOUT,
    /// Nintendo Wii U Pro Controller.
    WiiUPro = "wii-u-pro" => wii_u_pro::LAYOUT,
    /// A single left Joy-Con, held upright.
    JoyConLeft = "joy-con-left" => joy_con::LEFT,
    /// A single right Joy-Con, held upright.
    JoyConRight = "joy-con-right" => joy_con::RIGHT,
    /// Both Joy-Cons combined into one controller.
    JoyConPair = "joy-con-pair" => joy_con::PAIR,
    /// Anything else.
    #[default]
    Generic = "generic" => generic::LAYOUT,
}

impl LayoutKind {
    /// Product name, the same in every language; `None` for the generic layout.
    pub fn name(self) -> Option<&'static str> {
        self.definition().name
    }

    /// The only side a single Joy-Con has, `None` for complete controllers.
    pub fn single_side(self) -> Option<Side> {
        self.definition().single_side
    }

    /// Whether this family has the stick and the trigger of `side` (FR-003-19).
    pub fn has_side(self, side: Side) -> bool {
        self.single_side().is_none_or(|only| only == side)
    }

    /// Whether this family has `button` (FR-003-19). A Joy-Con reports SL and SR in
    /// the shoulder slots of its missing half (FR-008-14).
    pub fn has_button(self, button: Button) -> bool {
        match button {
            // Few pads have it, so the drawing alone tells (FR-008-17).
            Button::Capture => {
                let capture = Control::Button(Button::Capture);
                self.geometry()
                    .elements
                    .iter()
                    .any(|e| e.control == capture)
            }
            _ => !self.definition().missing.contains(&button),
        }
    }

    /// How `button` is labelled on this family (FR-003-07).
    pub fn label(self, button: Button) -> ButtonLabel {
        match (self, button) {
            (LayoutKind::XboxSeries, Button::Capture) => ButtonLabel::Text("Share"),
            _ => self.definition().label(button),
        }
    }

    /// Identity tint of a face button on this family, if it has one (FR-005-08).
    pub fn face_tint(self, button: Button) -> Option<FaceTint> {
        self.definition().face_tint(button)
    }
}

#[cfg(test)]
mod tests {
    use super::shapes::path_bounds;
    use super::*;

    #[test]
    fn every_layout_labels_every_button() {
        // FR-003-07
        for layout in LayoutKind::ALL.iter().copied() {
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
        // FR-003-21
        for (button, label) in [
            (Button::South, "B"),
            (Button::East, "A"),
            (Button::West, "Y"),
            (Button::North, "X"),
            (Button::LeftTrigger, "ZL"),
            (Button::RightBumper, "R"),
            (Button::Select, "Select"),
            (Button::Start, "Start"),
            (Button::Mode, "Home"),
        ] {
            assert_eq!(LayoutKind::WiiUPro.label(button), ButtonLabel::Text(label));
        }
        assert_eq!(
            LayoutKind::Generic.label(Button::DPadUp),
            ButtonLabel::Arrow(Direction::Up)
        );
    }

    #[test]
    fn only_face_buttons_have_tints() {
        // FR-005-08, FR-003-20, FR-003-21, FR-003-23
        for layout in LayoutKind::ALL.iter().copied() {
            let is_nintendo = matches!(
                layout,
                LayoutKind::Nintendo
                    | LayoutKind::WiiUPro
                    | LayoutKind::JoyConLeft
                    | LayoutKind::JoyConRight
                    | LayoutKind::JoyConPair
            );
            for &b in Button::ALL {
                let is_face = matches!(
                    b,
                    Button::South | Button::East | Button::West | Button::North
                );
                assert_eq!(
                    layout.face_tint(b).is_some(),
                    is_face && !is_nintendo,
                    "{layout:?} {b:?}"
                );
            }
        }
    }

    fn covered(g: &Geometry) -> Vec<Button> {
        let mut out = Vec::new();
        for e in &g.elements {
            match e.control {
                Control::Button(b) => out.push(b),
                Control::Stick(s) => out.push(Button::stick_click(s)),
                Control::Trigger(s) => out.push(Button::trigger(s)),
            }
        }
        out
    }

    #[test]
    fn every_layout_has_every_button_exactly_once() {
        // FR-003-02, FR-003-03, FR-003-19
        for layout in LayoutKind::ALL.iter().copied() {
            let mut buttons = covered(layout.geometry());
            buttons.sort();
            let mut all = Button::ALL.to_vec();
            all.retain(|b| layout.has_button(*b));
            all.sort();
            assert_eq!(buttons, all, "{layout:?}");
        }
    }

    #[test]
    fn elements_stay_inside_the_view_box() {
        // FR-003-01
        for layout in LayoutKind::ALL.iter().copied() {
            let g = layout.geometry();
            let bounds = g
                .elements
                .iter()
                .map(|e| e.shape.bounds())
                .chain(g.decorations.iter().map(Shape::bounds))
                .chain(std::iter::once(path_bounds(&g.body)));
            for s in bounds {
                let (a, b, c, d) = s;
                assert!(
                    a >= 0.0 && b >= 0.0 && c <= VIEW_W && d <= VIEW_H,
                    "{layout:?} {s:?}"
                );
            }
        }
    }

    #[test]
    fn body_is_symmetric_and_closed() {
        // FR-003-01
        for layout in LayoutKind::ALL.iter().copied() {
            let body = &layout.geometry().body;
            assert_eq!(body.last(), Some(&Cmd::Close));
            let (a, _, c, _) = path_bounds(body);
            let symmetric = (a - (VIEW_W - c)).abs() < 1e-3;
            assert_eq!(symmetric, layout.single_side().is_none(), "{layout:?}");
        }
    }

    #[test]
    fn known_families_have_their_own_outline() {
        // FR-003-14, FR-003-15
        let generic = &LayoutKind::Generic.geometry().body;
        for layout in LayoutKind::ALL.iter().copied() {
            let same = &layout.geometry().body == generic;
            assert_eq!(same, layout == LayoutKind::Generic, "{layout:?}");
        }
    }

    #[test]
    fn only_pads_with_a_capture_button_have_it() {
        // FR-003-25, FR-008-17
        for layout in LayoutKind::ALL.iter().copied() {
            let expected = matches!(
                layout,
                LayoutKind::Nintendo | LayoutKind::JoyConPair | LayoutKind::XboxSeries
            );
            assert_eq!(layout.has_button(Button::Capture), expected, "{layout:?}");
        }
        let label = |layout: LayoutKind| layout.label(Button::Capture);
        assert_eq!(label(LayoutKind::XboxSeries), ButtonLabel::Text("Share"));
        assert_eq!(label(LayoutKind::Nintendo), ButtonLabel::Text("Capture"));
        // FR-003-26: the same button has another name on each generation.
        let select = |layout: LayoutKind| layout.label(Button::Select);
        assert_eq!(select(LayoutKind::PlayStation), ButtonLabel::Text("Share"));
        assert_eq!(
            select(LayoutKind::PlayStation5),
            ButtonLabel::Text("Create")
        );
    }

    #[test]
    fn shoulder_buttons_float_above_the_body() {
        // FR-003-24
        for layout in LayoutKind::ALL.iter().copied() {
            let g = layout.geometry();
            let bounds = |control| {
                let element = g.elements.iter().find(|e| e.control == control);
                element.unwrap().shape.bounds()
            };
            let (_, body_top, _, _) = path_bounds(&g.body);
            for (side, bumper) in [
                (Side::Left, Button::LeftBumper),
                (Side::Right, Button::RightBumper),
            ] {
                if !layout.has_side(side) {
                    continue;
                }
                let trigger = bounds(Control::Trigger(side));
                let bumper = bounds(Control::Button(bumper));
                assert!(trigger.3 < bumper.1, "{layout:?} {side:?}: trigger");
                assert!(bumper.3 < body_top, "{layout:?} {side:?}: bumper");
            }
        }
    }

    #[test]
    fn live_elements_do_not_overlap() {
        // FR-003-03
        for layout in LayoutKind::ALL.iter().copied() {
            let g = layout.geometry();
            for (i, a) in g.elements.iter().enumerate() {
                for b in &g.elements[i + 1..] {
                    let (a0, a1, a2, a3) = a.shape.bounds();
                    let (b0, b1, b2, b3) = b.shape.bounds();
                    let overlap_x = a0.max(b0) < a2.min(b2) - 2.5;
                    let overlap_y = a1.max(b1) < a3.min(b3) - 2.5;
                    let dpad_pair = matches!(
                        (a.control, b.control),
                        (Control::Button(x), Control::Button(y)) if x.is_dpad() && y.is_dpad()
                    );
                    assert!(
                        !(overlap_x && overlap_y) || dpad_pair,
                        "{layout:?}: {:?} vs {:?}",
                        a.control,
                        b.control
                    );
                }
            }
        }
    }

    /// Dev tool: `just preview-geometry` writes one SVG per layout so drawings can be
    /// reviewed (by humans or agents) without opening the app.
    #[test]
    fn export_svg_previews_when_requested() {
        let Ok(dir) = std::env::var("GAMEPAD_PREVIEW_DIR") else {
            return;
        };
        std::fs::create_dir_all(&dir).unwrap();
        let open = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {VIEW_W} {VIEW_H}" width="960" height="660"><rect width="100%" height="100%" fill="#15181d"/><g fill="none" stroke="#8b93a1" stroke-width="2" stroke-linejoin="round">"##
        );
        let path_svg = |cmds: &[Cmd]| {
            let mut d = String::new();
            for cmd in cmds {
                match cmd {
                    Cmd::Move((x, y)) => d += &format!("M{x} {y} "),
                    Cmd::Line((x, y)) => d += &format!("L{x} {y} "),
                    Cmd::Cubic((a, b), (c, e), (x, y)) => {
                        d += &format!("C{a} {b} {c} {e} {x} {y} ")
                    }
                    Cmd::Close => d += "Z",
                }
            }
            format!(r##"<path d="{d}" fill="#191c22"/>"##)
        };
        let shape_svg = |s: &Shape| match s {
            Shape::Circle((x, y), r) => format!(r#"<circle cx="{x}" cy="{y}" r="{r}"/>"#),
            Shape::RoundRect(x, y, w, h, r) => {
                format!(r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}"/>"#)
            }
            Shape::Polygon(pts) => {
                let pts: Vec<String> = pts.iter().map(|(x, y)| format!("{x},{y}")).collect();
                format!(r#"<polygon points="{}"/>"#, pts.join(" "))
            }
        };
        for layout in LayoutKind::ALL.iter().copied() {
            let g = layout.geometry();
            let mut svg = open.clone() + &path_svg(&g.body);
            for deco in &g.decorations {
                svg += &shape_svg(deco);
            }
            // The arms of a d-pad cross are only painted when pressed.
            let is_arm = |e: &Element| matches!((e.control, &e.shape), (Control::Button(b), Shape::RoundRect(..)) if b.is_dpad());
            for e in g.elements.iter().filter(|e| !is_arm(e)) {
                svg += &shape_svg(&e.shape);
            }
            svg += "</g></svg>";
            std::fs::write(format!("{dir}/{layout:?}.svg"), svg).unwrap();
        }
        let i = illustration();
        let mut svg = open;
        for path in i.shoulders.iter().chain(std::iter::once(&i.body)) {
            svg += &path_svg(path);
        }
        for shape in &i.outlines {
            svg += &shape_svg(shape);
        }
        svg += "</g></svg>";
        std::fs::write(format!("{dir}/EmptyState.svg"), svg).unwrap();
    }

    #[test]
    fn only_the_generic_layout_has_no_product_name() {
        // FR-003-02
        for &layout in LayoutKind::ALL {
            assert_eq!(layout.name().is_none(), layout == LayoutKind::Generic);
        }
    }
}
