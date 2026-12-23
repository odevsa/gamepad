//! SDL controller mappings, in priority order (spec 008, ADR-0002).

/// The upstream SDL GameControllerDB, unmodified (FR-008-08).
const SDL_DB: &str = include_str!("../../../data/sdl/gamecontrollerdb.txt");
/// Project additions for controllers missing upstream (FR-008-09).
const EXTRA_DB: &str = include_str!("../../../data/gamecontrollerdb_extra.txt");

/// All mapping lines, lowest priority first: gilrs keeps the last line of each GUID,
/// so user lines win (FR-008-10).
///
/// gilrs' own copy of the database must stay disabled: it is always inserted after
/// the lines we pass and would override the user's.
///
/// gilrs reports the field `misc1` as an unknown button. It is Capture on Nintendo pads
/// and Share on the Xbox Series pad, so it is passed as `z`, which gilrs does have a
/// button for (FR-008-17).
pub fn sdl_mappings(user: Option<&str>) -> String {
    [SDL_DB, EXTRA_DB, user.unwrap_or_default()]
        .join("\n")
        .replace(",misc1:", ",z:")
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINUX: &str = "platform:Linux";

    /// The line gilrs ends up using on Linux: the last one with this GUID.
    fn effective<'a>(db: &'a str, guid: &str) -> Option<&'a str> {
        db.lines()
            .rfind(|l| l.split(',').next() == Some(guid) && l.contains(LINUX))
    }

    #[test]
    fn upstream_database_is_included() {
        // FR-008-08: Xbox Series over Bluetooth, firmware 5.17
        let db = sdl_mappings(None);
        assert!(effective(&db, "050000005e040000130b000017050000").is_some());
    }

    #[test]
    fn extra_mapping_covers_xbox_series_firmware_5_23() {
        // FR-008-09: right stick on a2/a3, triggers on a5/a4
        let db = sdl_mappings(None);
        let line = effective(&db, "050000005e040000130b000023050000").unwrap();
        for field in [
            "rightx:a2",
            "righty:a3",
            "lefttrigger:a5",
            "righttrigger:a4",
        ] {
            assert!(line.split(',').any(|f| f == field), "missing {field}");
        }
    }

    #[test]
    fn joy_cons_are_mapped_upright() {
        // FR-008-14
        let db = sdl_mappings(None);
        for (guid, fields) in [
            (
                "050000007e0500000620000001800000",
                [
                    "leftx:a0",
                    "lefty:a1",
                    "dpup:b7",
                    "rightshoulder:b2",
                    "righttrigger:b4",
                ],
            ),
            (
                "050000007e0500000720000001800000",
                [
                    "rightx:a0",
                    "righty:a1",
                    "b:b1",
                    "leftshoulder:b4",
                    "lefttrigger:b6",
                ],
            ),
        ] {
            let line = effective(&db, guid).unwrap();
            for field in fields {
                assert!(
                    line.split(',').any(|f| f == field),
                    "{guid}: missing {field}"
                );
            }
            // Each Joy-Con reports 11 buttons, all of them mapped once.
            let mut buttons: Vec<u8> = line
                .split(',')
                .filter_map(|f| f.split_once(":b")?.1.parse().ok())
                .collect();
            buttons.sort_unstable();
            assert_eq!(buttons, (0..11).collect::<Vec<u8>>(), "{guid}");
        }
    }

    #[test]
    fn capture_reaches_the_app() {
        // FR-008-17
        let db = sdl_mappings(None);
        for guid in [
            "060000007e0500000820000000000000", // Joy-Con pair
            "030000007e0500000920000011810000", // Switch Pro, USB
            "050000007e0500000920000001800000", // Switch Pro, Bluetooth
        ] {
            let line = effective(&db, guid).unwrap();
            assert!(line.split(',').any(|f| f == "z:b4"), "{guid}");
        }
        // Xbox Series, firmware 5.23, by cable and over Bluetooth
        for (guid, share) in [
            ("030000005e040000120b000023050000", "z:b11"),
            ("050000005e040000130b000023050000", "z:b15"),
        ] {
            let line = effective(&db, guid).unwrap();
            assert!(line.split(',').any(|f| f == share), "{guid}");
        }
        assert!(!db.contains(",misc1:"));
    }

    #[test]
    fn user_lines_win_over_shipped_ones() {
        // FR-008-10
        for guid in [
            "050000005e040000130b000017050000", // upstream
            "050000005e040000130b000023050000", // extra
        ] {
            let user = format!("{guid},Mine,a:b1,{LINUX},");
            let db = sdl_mappings(Some(&user));
            assert_eq!(effective(&db, guid), Some(user.as_str()));
        }
    }
}
