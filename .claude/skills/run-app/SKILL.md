---
name: run-app
description: Launch the Gamepad app and walk the manual UI checklist. Use when asked to run the app, take screenshots, or verify a UI/manual requirement.
---

# Run the app

`just dev` (debug) or `cargo run --release` (performance checks). Logs: `RUST_LOG=gamepad=debug just dev`.

Drawings can be checked without a GUI: `just preview-geometry`.

## Manual checklist
- [ ] No device: empty state with illustration and localised hint; the drawing has one line
      colour and no letters (FR-001-08, FR-001-12).
- [ ] Plug a controller: appears in the sidebar, auto-selected, correct layout icon,
      `VID:PID`, wired/wireless icon; header shows connection and battery (FR-001-01..11).
- [ ] Tester: every button lights in the drawing and in the chips; trigger
      opacity follows pressure 0–100 %; sticks move and Y up is up; stick click highlights ring (003).
- [ ] PS4, PS3, Xbox Series and Xbox 360 pads look like the real ones; an unknown pad
      gets the generic drawing (FR-003-14, FR-003-15).
- [ ] Joy-Con (L) and (R), Linux over Bluetooth: each has its own upright drawing and only its
      own controls; every button (SL, SR and Capture/Home included) lights the matching
      element and up is up on the stick (FR-003-18, FR-003-19, FR-008-14).
- [ ] Xbox Series pad: Share lights up, by cable and over Bluetooth; an Xbox One pad has no
      Share in the drawing (FR-003-25, FR-008-17).
- [ ] Switch Pro Controller: Capture and Home light different elements (FR-008-17).
- [ ] Joy-Con pair, Linux with `joycond` (press L + R together to combine): one device in the
      sidebar, drawn as both Joy-Cons in the grip; every button except SL and SR lights
      its element, Capture included, and both sticks move (FR-003-23, FR-008-16, FR-008-17).
- [ ] App open, Linux with `joycond`: connect a Joy-Con and hold SL + SR; it appears once,
      without reopening the app, and the other controllers and the selection stay. Plugging
      an ordinary controller does not log "gilrs restarted" (FR-001-13).
- [ ] A DIY controller (no SDL mapping) lists every axis as a bar and every button as a
      circle, numbered from 1; the events panel shows the same numbers (FR-003-16, FR-003-17).
- [ ] Hammer buttons quickly: nothing stays pressed, d-pad included (FR-002-03, FR-002-13).
- [ ] Diagnostics: deadzone slider changes processed dot; circularity shows coverage
      then error %; Suggest sets a deadzone; values survive restart (004, 007).
- [ ] Rumble starts right after the click, also over Bluetooth (FR-009-06); no Rumble card when unsupported (FR-009-07).
- [ ] Settings (`ctrl-,`): each theme applies instantly; System follows OS dark/light
      switch live; each language applies instantly (005, 006).
- [ ] Keyboard only: Tab moves focus with visible ring; `ctrl-1`/`ctrl-2` switch tabs;
      `ctrl-]`/`ctrl-[` switch devices; Escape closes settings (NFR-UX-01).
- [ ] Resize to 800×560 and to full screen: layout stays usable, the Tester side panel
      scrolls, nothing is cut off in Diagnostics (NFR-UX-04, FR-003-13, FR-004-12).
- [ ] Title bar: drag moves, double-click maximises/restores, close quits, every edge
      and corner resizes (012).
- [ ] Idle with a pad connected: CPU ≈ 0 % in a system monitor (NFR-PERF-02).
