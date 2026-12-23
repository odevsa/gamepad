# ADR-0003: Own component library on plain gpui

**Status:** Accepted (2026-12-21)

## Context
gpui-component offers 60+ widgets, but couples our gpui version and theme model to
an external project. We need a small set of components fully driven by our own
theme tokens.

## Decision
`crates/gamepad-ui` is our component library built on plain gpui. It contains only
domain-agnostic components (Button, IconButton, Card, Tabs, SegmentedControl,
Select, Switch, Slider, Badge, ProgressBar, Kbd, Divider, EmptyState, Icon, ...),
the theme bridge (`ActiveTheme` global) and embedded SVG icons. Every component
reads colours, radii and spacing from theme tokens only.

## Consequences
* Fewer dependencies, faster builds, full visual control.
* We own the maintenance of each component; components are added only when a view
  needs them (YAGNI), via the `add-ui-component` skill.
