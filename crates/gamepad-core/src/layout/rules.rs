//! Detection rules: which layout a device gets (spec 008).

use super::LayoutKind;
use serde::{Deserialize, Serialize};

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
        Self::from_json(include_str!("../../../../data/layouts.json")).unwrap_or_default()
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
        let rules = LayoutRules::from_json(include_str!("../../../../data/layouts.json")).unwrap();
        assert!(!rules.rules.is_empty());
    }

    #[test]
    fn embedded_rules_cover_major_vendors_and_names() {
        // FR-008-07
        let rules = LayoutRules::embedded();
        let cases = [
            (
                ident(Some(0x045e), Some(0x0b13), "Xbox Wireless Controller"),
                LayoutKind::XboxSeries,
            ),
            // FR-008-18
            (
                ident(Some(0x045e), Some(0x0b12), "Microsoft Xbox One"),
                LayoutKind::XboxSeries,
            ),
            (
                ident(Some(0x20d6), Some(0x2005), "PowerA Xbox Series Controller"),
                LayoutKind::XboxSeries,
            ),
            (
                ident(Some(0x045e), Some(0x0b20), "Xbox One Controller"),
                LayoutKind::Xbox,
            ),
            (
                ident(Some(0x045e), Some(0x0b22), "Xbox One Elite 2 Controller"),
                LayoutKind::Xbox,
            ),
            (
                ident(Some(0x054c), Some(0x0ce6), "DualSense Wireless Controller"),
                LayoutKind::PlayStation5,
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
            // FR-008-19
            (ident(None, None, "PS5 DualSense"), LayoutKind::PlayStation5),
            (
                ident(Some(0x054c), Some(0x09cc), "Wireless Controller"),
                LayoutKind::PlayStation,
            ),
            (
                ident(None, None, "Nintendo Switch Pro Controller"),
                LayoutKind::Nintendo,
            ),
            // FR-008-15
            (
                ident(
                    Some(0x057e),
                    Some(0x0330),
                    "Nintendo Wii Remote Pro Controller",
                ),
                LayoutKind::WiiUPro,
            ),
            (
                ident(None, None, "Nintendo Wii Remote Pro Controller"),
                LayoutKind::WiiUPro,
            ),
            (
                ident(None, None, "Nintendo Wii U Pro Controller"),
                LayoutKind::WiiUPro,
            ),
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
                LayoutKind::JoyConPair,
            ),
            // FR-008-16
            (
                ident(
                    Some(0x057e),
                    Some(0x2008),
                    "Nintendo Switch Combined Joy-Cons",
                ),
                LayoutKind::JoyConPair,
            ),
            (
                ident(Some(0x057e), Some(0x2008), "Unknown name"),
                LayoutKind::JoyConPair,
            ),
            (ident(None, None, "Joy-Con (L/R)"), LayoutKind::JoyConPair),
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
}
