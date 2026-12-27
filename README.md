# design-system

Single source of truth for the suite's colour tokens, spacing, typography, radii, motion, and signature ink tab across Rust (`GPUI`, `Win32`) and web (`Svelte`, `Next.js + Tailwind v4`) projects.

## Structure

- `tokens.json` — canonical design tokens (neutrals, semantic colours, per-app accents, type, spacing, radii, heights, motion).
- `build.mjs` — zero-dependency generator and WCAG `4.5:1` contrast gate.
- `dist/web/` — generated `tokens.css`, `tailwind.css`, `base.css`.
- `dist/rust/suite-tokens/` — generated zero-dependency Rust crate (`App`, `Mode`, `Palette`, `to_colorref`, layout constants).
- `dist/themes/` — the built-in themes as theme files; `theme.toml` is the starting point for the shared file.
- `rust/suite-theme/` — hand-written source of the runtime theme crate (model, file format, shared file). `sync.mjs` copies it into each Rust app; edit it here, never in an app.
- `rust/suite-ui/`: hand-written source of the shared widgets (drawing, text, focus, screen readers). Copied into the apps with a `ui` entry in `sync.config.json`: only Notepad for now.
- `dist/tokens.resolved.json` — full resolved colour and contrast output for tooling or future stacks.
- `fonts/` — bundled `Geist` and `Geist Mono` (`woff2` for web, `ttf` for native desktop bundling) plus `OFL.txt`.
- `assets/logos/` — app squircle icons copied from `../Logo/kit/`.
- `specimen.html` — standalone interactive preview across every app and theme mode.
- `DESIGN.md` — rules, direction, component specs, and instructions for adding a new app.
- `sync.mjs` / `sync.config.json` — copies generated outputs into each project repo.

## Usage

```powershell
# 1. Rebuild generated CSS, Tailwind, Rust crate, and verify contrast >= 4.5:1
node build.mjs

# 2. Verify the generated Rust crate compiles and passes unit tests
Set-Location dist\rust\suite-tokens; cargo test

# 2b. Test the theme crate
Set-Location ..\..\..\rust\suite-theme; cargo test

# 3. Preview what sync will copy into each project
node sync.mjs --dry-run

# 4. Copy generated files into project repos (or check in CI)
node sync.mjs --write
node sync.mjs --check
```

Open `specimen.html` directly in a browser (or append `?app=calculator&theme=dark` / `?app=notepad&theme=light`) to inspect any app in light, dark, or system theme.
