# Design Tokens & Layout Semantics

Source of truth for colors, spacing and layout semantics in the FOHCC UI
(egui rebuild of the Fantech HG23 Octane Control Center). Runtime values live
in `crates/hg23-app/src/theme.rs`; this document records the *semantics* so
the two themes and future changes stay consistent.

## Color roles (semantic, not hue names)

| Role | Usage |
| --- | --- |
| `surface_base` | Window background, sidebar, action bar, status bar. |
| `surface_card` | Cards, active chip fill, hovered button fill. |
| `surface_elevated` | Nav pill, inactive chip fill, banner, track. |
| `surface_sunken` | Topbar, status bar step (color-only separation, no line). |
| `text_primary / secondary / tertiary` | Headings & values / labels / meta & hints. |
| `border_subtle` | Card + chip borders, dividers. |
| `accent` | Primary action, selection (presets, language), slider fill. |
| `status_success / warning / error / info` | Functional states only. |

Palettes exist per mode (dark = frozen baseline, light = editable); hex values
are never free-floating — every color maps to a role above.

### Two "active" languages (intentional, documented 2026-12-14)

- **`status_success` (green)** = *functional state ON*: summary chips,
  switches, "Conectado", "Ativo" profile badge, state icons when on.
- **`accent` (red)** = *selection / primary action*: preset chips (V-Shape),
  language selector, primary buttons, nav accent bar.

Never swap the roles: green must stay functional-state, accent must stay
selection/action.

## Spacing & proximity (4/8pt scale)

- `S1..S8` = 4..48. Group relations use a 1:3 ratio inner vs outer gap:
  - chip icon ↔ chip pill: **4px**; chip ↔ chip (between groups): **12px**;
  - switch pair internal: **8px**; between function groups (3D vs EQ): **24px**.
- Card gap 16; card padding 24; nav item height follows the page title line.

## Horizontal axis

- Content column left rail: **236px** (title, chips, cards, selects share it).
- Right edge margin: **16px** (scrollbar zone; the scrollbar is floating and
  reserves no space). Left axis margin (nav inset): 8px — the asymmetry is a
  calibrated user decision (2026-12-14), not a bug.
- Content max width 920; when the cap engages the column centers.
- Action rows share one cluster extent; buttons distribute equally per row
  (3-up top, 2-up bottom).
- Sticky action bar shares the content column rails: left rail
  `SIDEBAR_W + PANEL_INSET` (8px = egui panel frame inset), right edge at
  `min(avail − MAIN_PAD_X, CONTENT_MAX)` — the button cluster's right edge
  coincides with the cards' right border at any window width (2026-12-18).

## Changelog — colors & semantics (v1.1.4 → v1.1.5)

No palette hue changed (the red/black baseline is frozen); what v1.1.5
formalized is the *rules* around the colors:

- **Green (`status_success`) is functional-state only** — chips ON, switches
  ON, "Conectado", "Ativo" badge, state icons when on. It is never used for
  selection or primary actions.
- **Red (`accent`) is selection / primary action only** — primary buttons,
  preset chips (EQ shapes), language selector, nav accent bar, slider fill.
- **Chip states stabilized** (v1.1.5): ON = `surface_card` fill + success
  border/text; OFF = `surface_elevated` + `border_subtle` + `text_secondary`;
  pill radius in both states; widths fixed to the worst-case text so rows do
  not reflow when toggling.
- **Slider fill semantics** (v1.1.5): unipolar ranges fill from the left
  edge; bipolar ranges (±12 dB) fill from the track center (0 = no fill), so
  the fill reads as deviation from 0 instead of absolute position.
- **Nav active pill** = `surface_elevated` + accent bar (inset 2–5px), height
  follows the page-title line.

## Sliders

- Unipolar ranges (0..100 mic volume): fill from the left edge.
- Bipolar ranges (±12 dB EQ): fill represents the **deviation from 0**
  (center of the track); 0 = no fill. Negative reads left of center,
  positive right of center.