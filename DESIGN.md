# Suite Design System

A single source of truth for the look, spacing, typography, and accent colours across all desktop and web tools in this workspace.

## Direction

- **Product.** A family of small, fast, offline-first tools for one person who builds things.
- **Character.** Exact, tactile, a little cheerful.
- **World.** A maker's desk: charcoal ink `#141413` on archival paper `#F6F1E6`, coloured stationery tabs, drafting grids (derived from [BRAND-GUIDELINES.md](../Logo/kit/BRAND-GUIDELINES.md)).
- **Moments.** Colour lives in each app's content — the calculator's result and plot curve, Notepad's cursor and unsaved dot, Shelf's update badge, Forma's viewport — never in chrome.
- **Signature.** **The ink tab**: a 3px bar in the app's accent marking the one active item (selected tab, selected list row, active sidebar item). Same shape in every app; never used for anything else.

## Principles

1. **Quiet chrome.** Every app shares the same warm-graphite surfaces, borders, text roles, radii, and 4px spacing grid. Only the per-app accent pair changes.
2. **One accent, one signal.** The app's accent marks the primary action, selection, and ink tab. Its signal colour appears at most once per screen inside content (for example, `=` on the calculator or an unsaved dot in Notepad).
3. **Hairlines over shadows.** 1px borders separate regions. Dark mode uses surface steps and hairlines with no drop shadows; light mode adds a subtle neutral shadow only on floating menus and popovers.
4. **Mono numbers.** Figures, prices, sizes, timestamps, and hex values use `Geist Mono` with `tabular-nums` so columns align.
5. **Contrast enforced.** Every text role and derived `accent-text` / `on-accent` pair must meet WCAG AA (`4.5:1`) in both light and dark modes. `build.mjs` fails the build otherwise.
6. **Follow the OS.** Both light and dark themes are supported, tracking the Windows theme by default with an optional manual override.

## Deliberate Exceptions

- **Forma keeps violet (`#5D459B`).** Standard anti-slop rules avoid violet accents, but Forma's existing Bench icon tile is `#5D459B`. By explicit decision, Forma retains violet as its in-app accent (with its lightness automatically lifted in dark mode for `accent-text` contrast), paired with `#F5B32E` brass as its signal.

## Tokens Reference

### Shared Neutrals

| Role | Light | Dark | Use |
|---|---|---|---|
| `bg` | `#FAF8F4` | `#141413` | Window / page canvas |
| `surface` | `#FFFFFF` | `#1B1B19` | Cards, panels, sidebar |
| `surface-2` | `#F2EFE8` | `#232321` | Hover rows, table headers, input wells |
| `surface-3` | `#E8E4DA` | `#2C2C29` | Pressed states, scrollbar thumb |
| `border` | `#E4DFD4` | `#2E2D2A` | 1px hairlines |
| `border-strong` | `#B9B3A6` | `#46453F` | Control outlines, secondary button borders |
| `text` | `#141413` | `#EDEAE3` | Primary headings and body |
| `text-2` | `#55524B` | `#ABA79F` | Secondary labels and descriptions |
| `text-3` | `#6B675F` | `#8F8B83` | Captions, metadata, placeholders |

### Semantic Colours

| Role | Light | Dark | Use |
|---|---|---|---|
| `ok` | `#2A774D` | `#5BC48A` | Success, in stock, verified |
| `warn` | `#9A5F06` | `#F2A922` | Warning, low stock |
| `error` | `#C23B2A` | `#F07360` | Error, destructive action |

### Per-App Accents

| App | Accent (tile) | Signal (pop) | Note |
|---|---|---|---|
| **Shelf** | `#168D53` | `#F2A922` | Emerald / Amber |
| **Calculator** | `#0E94B4` | `#F27B29` | Blueprint teal / Drafting orange |
| **Notepad** | `#E89B12` | `#D94A38` | Ochre (`#141413` text on fill) / Vermilion |
| **Clip** | `#D95136` | `#F5B82E` | Terracotta / Amber-gold |
| **Forma** | `#5D459B` | `#F5B32E` | Violet (deliberate exception) / Brass |
| **pandora** | `#2E63D6` | `#F2A922` | Cobalt (adjustable when pandora gets a logo) / Amber |

### Type, Spacing, Radii, Motion

- **Fonts:** `Geist` (`Segoe UI Variable`, `Segoe UI`, `system-ui`, `sans-serif`) and `Geist Mono` (`Cascadia Mono`, `ui-monospace`, `monospace`).
- **Scale (size / line-height):** `xs` 12/16, `sm` 13/20 (desktop body), `md` 14/20 (web body), `lg` 16/24, `title` 20/28, `display` 24/32, `hero` 32/40.
- **Weights:** 400, 500, 600 only. Tracking `0` at `<=14px`, `-0.01em` at `16–20px`, `-0.02em` at `>=24px`.
- **Spacing:** 4px grid (`0, 2, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64`).
- **Radii:** `xs` 4px, `control` 6px, `card` 10px, `panel` 14px, `full` 9999px.
- **Heights:** `compact` 28px, `control` 32px, `touch` 36px, `tap` 44px.
- **Icons:** Lucide, 16px, 1.5 stroke, coloured by their text role.
- **Motion:** `cubic-bezier(0.2, 0, 0, 1)`, `120ms` fast, `200ms` base, `0.98` button press scale. No looping animations.

## Component Rules

- **Button:** 32px tall (36px on touch), 6px radius. Primary uses `accent-fill` with `on-accent` text; secondary uses `surface` with `border-strong`; ghost is transparent; danger uses `error` text.
- **Input / Select:** 32px tall, 6px radius, `bg` fill, `border-strong` border, 2px `accent-text` focus ring with 2px offset.
- **List / Table row:** 40px tall (44px minimum touch target on mobile), 1px `border` divider. Selected row uses `accent-soft` background plus the vertical `.ink-tab`.
- **Tab:** 36px tall horizontal strip; active tab gets the bottom `.ink-tab-h`.
- **Sidebar:** 240px wide, 32px rows, 2px gap between rows, section label closer to its own items (`8px` top, `4px` bottom). Active item gets `accent-soft` + `.ink-tab`.
- **Menu / Popover:** 10px radius, 4px padding, 28px rows. Light mode uses `elevation.lightPopover`; dark mode relies on `surface` + `border`.
- **Badge:** 20px tall, 6px radius, `surface-2` background with hairline border and semantic text (`ok`, `warn`, `error`).
- **Stat tile:** `14px` panel radius, caption label (`text-2`), `24px` mono tabular figure, delta text comparing against a baseline (e.g. `+4 vs last week`).
- **Dialog:** `14px` panel radius, `20px` padding, primary action right-aligned.

## Copy, Icons & Motion Rules

- Sentence case everywhere. No all-caps tracked labels, no exclamation marks in UI strings, no trailing periods on headings/buttons/labels.
- No emoji in the UI; replace with 16px Lucide stroke `1.5` icons.
- Respect `prefers-reduced-motion` and keep transitions scoped to colour, background, border, opacity, and transform.

## How Each Stack Consumes It

- **Rust + GPUI (`Calculator`, `Shelf`):** depend on vendored `vendor/suite-tokens`. Call `suite_tokens::palette(App::Calculator, mode)` and wrap fields with `gpui::rgb(p.accent)` or `gpui::rgba(p.accent_soft_rgba)`.
- **Rust + Win32 (`Notepad`, `Clip`):** depend on vendored `vendor/suite-tokens`. Convert any `u32` colour with `suite_tokens::to_colorref(p.bg)` for `COLORREF` (`0x00BBGGRR`).
- **Svelte / Web (`Forma`):** import `tokens.css` and `base.css`, set `data-app="forma"` on `<html>`, and toggle `data-theme="light" | "dark"` (or omit to follow OS).
- **Next.js + Tailwind v4 (`pandora`):** import `tokens.css`, `tailwind.css`, and `base.css` in `globals.css`, and set `data-app="pandora"` on `<html>`.

## One theme file for every app

The desktop apps read `<config>/suite/theme.toml` at start and again when their window gets the focus:

- Windows `%APPDATA%\devDocs404\suite\theme.toml`
- macOS `~/Library/Application Support/devDocs404/suite/theme.toml`
- Linux `$XDG_CONFIG_HOME/devdocs404/suite/theme.toml` (or `~/.config/...`)

`[colors]` applies to light and dark, `[light]` and `[dark]` to one of them. Only what the file names changes, so each app keeps its own accent unless the file sets `accent`. Without the file nothing changes, and every app has a "Use suite theme" setting to ignore it. `SUITE_CONFIG_DIR` replaces the config folder for tests. The web apps do not read it.

## Adding a New App

1. Add a new entry under `"apps"` in `tokens.json` with `name`, `role`, `accent`, `signal`, and `logo`.
2. Run `node build.mjs` from `design-system/` and verify all contrast checks pass and `cargo test` succeeds.
3. Add the app's target folder to `sync.config.json`, then run `node sync.mjs --dry-run` followed by `node sync.mjs --write`.
