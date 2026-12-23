# 008: Layouts & mappings

**Status:** Implementing (automated checks green; manual checklist pending)  ·  **Related:** ADR-0002, REF-05, BUG-01, BUG-02, BUG-07, BUG-17

## 3. Requirements
| ID | Requirement | Verification |
|----|-------------|--------------|
| ~~FR-008-01~~ | ~~Input remapping uses gilrs' embedded SDL GameControllerDB plus `SDL_GAMECONTROLLERCONFIG`.~~ Replaced by FR-008-08. | – |
| ~~FR-008-02~~ | ~~If `<config dir>/gamepad/gamecontrollerdb.txt` exists, its lines are added after the embedded DB (user lines win).~~ Replaced by FR-008-10. | – |
| FR-008-03 | `data/layouts.json` (embedded via `include_str!`) has `{"version":1,"rules":[{"layout":"xbox","vendor":"045e","product":null,"name_contains":null}, …]}`. | unit |
| FR-008-04 | Matching order: user rules before embedded rules; within a file, first match wins. A rule matches when every non-null field matches (vendor/product hex case-insensitive, name substring case-insensitive). | unit |
| FR-008-05 | No match → `LayoutKind::Generic`. | unit |
| FR-008-06 | Invalid user `layouts.json` is ignored with a log line; embedded rules still apply. | unit |
| FR-008-07 | Embedded rules cover at least: Microsoft (045e) → xbox; Sony (054c) → playstation; Nintendo (057e) → nintendo; names containing "xbox", "dualshock", "dualsense", "playstation", "pro controller", "joy-con" when vendor is unknown (e.g. Bluetooth via some drivers). | unit |
| FR-008-08 | Input remapping uses the SDL GameControllerDB shipped unmodified in `data/sdl/gamecontrollerdb.txt`; gilrs' own copy is disabled. | unit |
| FR-008-09 | `data/gamecontrollerdb_extra.txt` ships mappings missing upstream, including Xbox Series over Bluetooth with firmware 5.23 (GUID `050000005e040000130b000023050000`). | unit |
| FR-008-10 | For the same GUID the priority is, highest first: `SDL_GAMECONTROLLERCONFIG`, the user's `<config dir>/gamepad/gamecontrollerdb.txt`, the extra file, the SDL database. | unit (user and shipped files); code review (environment) |
| FR-008-11 | Embedded rules detect the Xbox 360 pad (`xbox360`: 045e with 028e, 028f, 0291, 02a1, 0719, or "xbox 360" / "x-box 360" in the name) and the PlayStation 3 pad (`playstation3`: 054c:0268, or "playstation(r)3", "playstation 3", "dualshock 3", "ps3", "sixaxis" in the name) before the general family rules. | unit |
| FR-008-12 | A device is *unrecognised* when no layout rule gives it a family, no SDL mapping exists for its GUID, and its GUID is not all-zero (Windows reports that for pads it already standardises). Adding an SDL mapping or a layout rule makes it a normal gamepad again. | unit |
| FR-008-13 | Embedded rules detect a single Joy-Con (`joy-con-left`: 057e:2006, or "joy-con (l)" / "left joy-con" in the name; `joy-con-right`: 057e:2007, or "joy-con (r)" / "right joy-con") before the general Nintendo rules. A combined pair is not a single Joy-Con (FR-008-16). | unit |
| FR-008-14 | On Linux, the extra file maps each Joy-Con over Bluetooth as held upright, every button included. SL/SR use the shoulder slots of the missing half (left: `rightshoulder`/`righttrigger`; right: `leftshoulder`/`lefttrigger`) and Capture uses `guide`. | unit + manual |
| FR-008-15 | Embedded rules detect the Wii U Pro Controller (`wii-u-pro`: 057e:0330, or "wii u pro" / "wii remote pro" in the name) before the general Nintendo rules. | unit |
| FR-008-16 | Embedded rules detect two Joy-Cons combined into one controller (`joy-con-pair`: 057e:2008, or "combined joy-con" / "joy-con (l/r)" in the name) before the single Joy-Con and general Nintendo rules. On Linux, the `joycond` service creates that device; the app does not combine Joy-Cons itself. | unit + manual |
| FR-008-17 | The Capture button of the Switch Pro Controller and of a Joy-Con pair, and Share on the Xbox Series pad, are the logical button `Capture`, apart from Home / Guide (`mode`). SDL calls it `misc1`, which gilrs reports as unknown, so the mappings are handed to gilrs with `z` instead. Only layouts that draw the button have it; on other pads `misc1` is ignored. | unit + manual |
| FR-008-18 | Embedded rules detect the Xbox Series pad (`xbox-series`: 045e with 0b12 or 0b13, or "xbox series" in the name) before the general Xbox rules. Other Xbox pads, Xbox One included, stay `xbox`. | unit |
| FR-008-19 | Embedded rules detect the PlayStation 5 pad (`playstation5`: 054c with 0ce6 or 0df2, or "dualsense" / "ps5" in the name when the vendor is not Sony) before the general Sony rule. | unit |

## 5. Design notes
`gamepad_core::layout::{LayoutKind, LayoutRule, LayoutRules, DeviceIdentity}` with
pure `resolve(&DeviceIdentity) -> LayoutKind`. Infra only reads files and parses
JSON into `LayoutRules`.

`gamepad_infra::mappings::sdl_mappings` joins the mapping files, lowest priority
first, because gilrs keeps the last line of each GUID. gilrs always inserts its own
database after the lines it receives, so that copy must stay disabled. To update the
SDL database, replace the files in `data/sdl/` with the upstream ones.

Mappings for an all-zero GUID (a Bluetooth pad whose IDs the OS did not report) are
not shipped, because they would match any such controller. Users add them locally.

On Linux a Bluetooth LE pad may show up as 0000:0000 right after pairing, because its ids
arrive late. An Xbox Series pad then looks like an Xbox One pad; reconnecting it fixes it.

## Amendments
| Date | Change | Reason |
|------|--------|--------|
| 2026-12-22 | FR-008-01 and FR-008-02 replaced by FR-008-08 to FR-008-10; approved by the product owner. | gilrs' database overrode user lines, and it lacks Xbox Series firmware 5.23 (right stick moved LT/RT). |
| 2026-12-22 | FR-008-11 added. | Own drawings for the Xbox 360 and PS3 pads (FR-003-15). |
| 2026-12-22 | FR-008-12 added. | Raw list for DIY controllers (FR-003-16). |
| 2026-12-22 | FR-008-13 and FR-008-14 added. | Own drawings for the Joy-Cons (FR-003-18). The upstream mappings are for sideways use, and the left one names buttons that current kernels do not report. Windows and macOS keep the upstream mappings: not tested there. |
| 2026-12-23 | FR-008-15 added. | Own drawing for the Wii U Pro Controller (FR-003-21). The upstream SDL mapping is kept. |
| 2026-12-23 | FR-008-16 added; it changes FR-008-13, where a combined pair was `nintendo`. | Own drawing for the pair (FR-003-23). The upstream SDL mapping is kept; it leaves out SL and SR. |
| 2026-12-23 | FR-008-17 added (`Button::Capture`). | Product owner: Capture did nothing on the pair and on the Switch Pro Controller. |
| 2026-12-23 | FR-008-18 added; the extra file also maps the Xbox Series pad by cable with firmware 5.23. | Own layout for the Xbox Series pad (FR-003-25). |
| 2026-12-23 | FR-008-19 added. | Own layout for the PlayStation 5 pad (FR-003-26). |
