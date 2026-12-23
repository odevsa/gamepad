# 010: Component library (`gamepad-ui`)

**Status:** Implementing (automated checks green; manual checklist pending)  ·  **Related:** ADR-0003, BUG-12, NFR-UX-01

## 3. Requirements
| ID | Requirement | Verification |
|----|-------------|--------------|
| FR-010-01 | Components are domain-agnostic (no `gamepad-core` import) and read every colour/radius/spacing from the active theme. | script (architecture check) |
| FR-010-02 | Each component is a `RenderOnce` struct with a builder API (`Button::new(id, label).variant(..).on_click(..)`), documented with a usage example. | code review |
| FR-010-03 | Initial set: `Button` (primary/secondary/ghost/danger; sm/md), `IconButton`, `Card`, `Tabs`, `SegmentedControl`, `Select` (popover menu), `Switch`, `Slider`, `Badge`, `ProgressBar`, `Kbd`, `Divider`, `EmptyState`, `Icon`, `ListItem`, `SectionHeader`, `Tooltip`. | code review |
| FR-010-04 | Interactive components expose hover, active, disabled and keyboard focus states (focus ring token). | manual |
| FR-010-05 | Icons are embedded SVG assets (`assets/icons/*.svg`, Lucide-style 24×24 stroke icons) served by the crate's `AssetSource`; `IconName` enum is the only way to reference them. | unit (every IconName has an asset) |
| FR-010-06 | Pure helpers (slider value↔position, colour conversion) are unit-tested. | unit |
| FR-010-07 | Text uses the embedded font, then the installed CJK fonts, starting with the ones for the active language so Han characters get the right regional shape. | unit (order) + manual |

## Amendments
| Date | Change | Reason |
|------|--------|--------|
| 2026-12-21 | FR-010-03 set implemented: Button, IconButton, Card, SegmentedControl (also used as tabs), Select, Slider, Badge, ProgressBar, Kbd, Divider, EmptyState, Icon, ListItem, SectionHeader, Tooltip. `Switch` and a separate `Tabs` were not built. | YAGNI: no view needs a switch; tabs are a SegmentedControl variant. |
| 2026-12-22 | `WindowFrame` and `TitleBar` added; `SectionHeader` accepts trailing actions. | Spec 012, FR-004-11. |
| 2026-12-22 | `ListItem` icons have no box behind them; `icon_size` sets their size. | Product owner request. |
| 2026-12-22 | FR-010-07 added (`font::ui_font`); the `Select` menu has a maximum height and scrolls. | Chinese, Japanese and Korean (spec 006); 15 language rows do not fit the minimum window. |
