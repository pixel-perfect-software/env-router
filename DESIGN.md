---
version: alpha
name: EnvRouter Design System
description: A quiet, precise Mac utility in two places, Profiles and Servers, where each profile is a card holding the folders it owns.
colors:
  window-ground: "#eceef3"
  card-surface: "#ffffff"
  card-muted: "#f5f6f9"
  raised-surface: "#ffffff"
  field-surface: "#ffffff"
  button-surface: "#ffffff"
  hairline-border: "rgb(16 24 48 / 0.1)"
  rule: "#e3e6ec"
  field-edge: "#7f848e"
  select-edge: "#6c717b"
  track: "rgb(16 24 48 / 0.07)"
  well: "#f1f3f7"
  ink-primary: "#1b1d22"
  ink-secondary: "#5b5f69"
  ink-tertiary: "#959aa5"
  system-accent: "#0a64d8"
  accent-ink: "#0a64d8"
  on-accent: "#ffffff"
  accent-tint: "color-mix(in srgb, #0a64d8 9%, #ffffff)"
  status-ok: "#24a148"
  status-warn: "#c47f00"
  status-problem: "#c9332a"
  window-ground-dark: "#14161b"
  card-surface-dark: "#20232a"
  card-muted-dark: "#1a1d23"
  raised-surface-dark: "#272b33"
  field-surface-dark: "#171a1f"
  button-surface-dark: "#3a3f4a"
  hairline-border-dark: "rgb(255 255 255 / 0.09)"
  rule-dark: "#30343c"
  field-edge-dark: "#808693"
  select-edge-dark: "#9aa0ad"
  track-dark: "rgb(0 0 0 / 0.32)"
  well-dark: "#31353e"
  ink-primary-dark: "#eef0f4"
  ink-secondary-dark: "#a9aeb9"
  ink-tertiary-dark: "#6c717c"
  system-accent-dark: "#2a6fd9"
  accent-ink-dark: "#5aa2ff"
  accent-tint-dark: "color-mix(in srgb, #3d8af7 18%, #20232a)"
  status-ok-dark: "#3ec46d"
  status-warn-dark: "#e5a83a"
  status-problem-dark: "#ff6b61"
  profile-cobalt: "#4f7cf0"
  profile-orchid: "#c45ab8"
  profile-lagoon: "#038eac"
  profile-violet: "#8669ff"
  profile-slate: "#7082b4"
  profile-sky: "#3187cd"
  profile-amethyst: "#a860e1"
  profile-graphite: "#7e838d"
  mark-plate-top: "#202b42"
  mark-plate-bottom: "#0d1320"
  mark-plate-glow: "#9fb6ff"
  mark-folder-back: "#2b7be0"
  mark-folder-front-top: "#72b8fb"
  mark-folder-front-bottom: "#3d8ff0"
  mark-lit: "#4aa3e8"
  mark-lit-coin-top: "#6cbcf6"
  mark-lit-coin-bottom: "#3d93e0"
  mark-idle: "#3a4560"
  mark-idle-small: "#56627f"
  mark-pivot: "#e9eef8"
typography:
  display:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Helvetica Neue, sans-serif"
    fontSize: 22px
    fontWeight: 600
    lineHeight: 28px
    letterSpacing: "-0.01em"
  heading:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Helvetica Neue, sans-serif"
    fontSize: 17px
    fontWeight: 600
    lineHeight: 22px
  title:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Helvetica Neue, sans-serif"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 19px
  body:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Helvetica Neue, sans-serif"
    fontSize: 13px
    fontWeight: 400
    lineHeight: 18px
  body-strong:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Helvetica Neue, sans-serif"
    fontSize: 13px
    fontWeight: 500
    lineHeight: 18px
  app-name:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Helvetica Neue, sans-serif"
    fontSize: 13px
    fontWeight: 700
    lineHeight: 18px
  small:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Helvetica Neue, sans-serif"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 16px
  label:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Helvetica Neue, sans-serif"
    fontSize: 12px
    fontWeight: 500
    lineHeight: 16px
  caption:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Helvetica Neue, sans-serif"
    fontSize: 11px
    fontWeight: 400
    lineHeight: 14px
  mono:
    fontFamily: "ui-monospace, SF Mono, SFMono-Regular, Menlo, monospace"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 16px
    fontFeature: '"calt" 0, "tnum" 1'
rounded:
  checkbox: 4px
  segment: 5px
  control: 6px
  row: 7px
  tile: 8px
  card: 12px
  pill: 9999px
spacing:
  xs: 4px
  sm: 8px
  md: 12px
  lg: 16px
  xl: 20px
  2xl: 24px
components:
  button-push:
    backgroundColor: "{colors.button-surface}"
    textColor: "{colors.ink-primary}"
    typography: "{typography.body}"
    rounded: "{rounded.control}"
    padding: 0 12px
    height: 26px
  button-primary:
    backgroundColor: "{colors.system-accent}"
    textColor: "{colors.on-accent}"
    typography: "{typography.body-strong}"
    rounded: "{rounded.control}"
    padding: 0 12px
    height: 26px
  button-primary-large:
    backgroundColor: "{colors.system-accent}"
    textColor: "{colors.on-accent}"
    typography: "{typography.body-strong}"
    rounded: "{rounded.pill}"
    padding: 0 16px
    height: 28px
  button-toolbar:
    backgroundColor: "{colors.button-surface}"
    textColor: "{colors.ink-primary}"
    typography: "{typography.body}"
    rounded: "{rounded.pill}"
    padding: 0 14px
    height: 34px
  button-toolbar-icon:
    backgroundColor: "{colors.button-surface}"
    textColor: "{colors.ink-primary}"
    rounded: "{rounded.pill}"
    size: 34px
  button-plain:
    textColor: "{colors.system-accent}"
    typography: "{typography.body}"
    rounded: "{rounded.control}"
    padding: 0 8px
    height: 26px
  button-plain-hover:
    backgroundColor: "{colors.accent-tint}"
  icon-button:
    textColor: "{colors.ink-secondary}"
    rounded: "{rounded.control}"
    size: 26px
  text-field:
    backgroundColor: "{colors.field-surface}"
    textColor: "{colors.ink-primary}"
    typography: "{typography.body}"
    rounded: "{rounded.control}"
    padding: 0 8px
    height: 28px
  text-field-mono:
    backgroundColor: "{colors.field-surface}"
    textColor: "{colors.ink-primary}"
    typography: "{typography.mono}"
    rounded: "{rounded.control}"
    padding: 0 8px
    height: 28px
  sealed-well:
    backgroundColor: "{colors.well}"
    textColor: "{colors.ink-secondary}"
    typography: "{typography.small}"
    rounded: "{rounded.control}"
    height: 28px
  checkbox:
    backgroundColor: "{colors.field-surface}"
    rounded: "{rounded.checkbox}"
    size: 14px
  checkbox-on:
    backgroundColor: "{colors.system-accent}"
    textColor: "{colors.on-accent}"
    rounded: "{rounded.checkbox}"
    size: 14px
  switch-on:
    backgroundColor: "{colors.system-accent}"
    rounded: "{rounded.pill}"
    width: 28px
    height: 16px
  segmented-track:
    backgroundColor: "{colors.track}"
    rounded: "{rounded.row}"
    padding: 2px
  segmented-selected:
    backgroundColor: "{colors.button-surface}"
    textColor: "{colors.ink-primary}"
    typography: "{typography.small}"
    fontWeight: 600
    rounded: "{rounded.segment}"
    height: 24px
    padding: 0 10px
  segmented-toolbar-track:
    backgroundColor: "{colors.track}"
    rounded: "{rounded.pill}"
    padding: 2px
  segmented-toolbar-selected:
    backgroundColor: "{colors.button-surface}"
    textColor: "{colors.ink-primary}"
    typography: "{typography.body}"
    fontWeight: 600
    rounded: "{rounded.pill}"
    height: 30px
    padding: 0 14px
  profile-card:
    backgroundColor: "{colors.card-surface}"
    textColor: "{colors.ink-primary}"
    rounded: "{rounded.card}"
  profile-card-targeted:
    backgroundColor: "{colors.accent-tint}"
  everywhere-else-card:
    backgroundColor: "{colors.card-muted}"
    textColor: "{colors.ink-secondary}"
    rounded: "{rounded.card}"
  new-profile-card:
    textColor: "{colors.ink-secondary}"
    rounded: "{rounded.card}"
  status-tile:
    rounded: "{rounded.tile}"
    size: 32px
  status-badge:
    backgroundColor: "{colors.status-ok}"
    textColor: "{colors.on-accent}"
    rounded: "{rounded.pill}"
    size: 16px
  health-line:
    textColor: "{colors.ink-primary}"
    typography: "{typography.small}"
    height: 20px
  health-banner:
    backgroundColor: "{colors.card-surface}"
    rounded: "{rounded.card}"
    padding: 12px
  welcome:
    textColor: "{colors.ink-primary}"
    typography: "{typography.display}"
    width: 440px
  welcome-art:
    size: 136px
  library-art:
    size: 112px
  server-ways-list:
    backgroundColor: "{colors.well}"
    rounded: 10px
    width: 420px
  server-way-tile:
    backgroundColor: "{colors.button-surface}"
    textColor: "{colors.ink-secondary}"
    rounded: "{rounded.row}"
    size: 28px
  docket-result:
    backgroundColor: "{colors.raised-surface}"
    rounded: "{rounded.card}"
    padding: 12px 16px
  docket-idle:
    textColor: "{colors.ink-secondary}"
    rounded: "{rounded.card}"
    padding: 12px 16px
  slip-row:
    backgroundColor: "{colors.accent-tint}"
    typography: "{typography.mono}"
    rounded: "{rounded.control}"
    padding: 4px 6px
  inspector:
    backgroundColor: "{colors.raised-surface}"
    width: min(440px, calc(100% - 40px))
    padding: 20px
  inspector-footer:
    backgroundColor: "{colors.card-muted}"
    padding: 12px 20px
  shells-popover:
    backgroundColor: "{colors.raised-surface}"
    rounded: "{rounded.card}"
    padding: 6px
    width: min(440px, calc(100vw - 32px))
  chip-login-shell:
    backgroundColor: "{colors.accent-tint}"
    textColor: "{colors.system-accent}"
    typography: "{typography.caption}"
    rounded: "{rounded.pill}"
    padding: 1px 6px
  server-list:
    backgroundColor: "{colors.card-surface}"
    rounded: "{rounded.card}"
    width: 232px
  server-row:
    textColor: "{colors.ink-primary}"
    typography: "{typography.mono}"
    rounded: "{rounded.row}"
    padding: 6px 8px
  server-row-selected:
    backgroundColor: "{colors.accent-tint}"
    textColor: "{colors.system-accent}"
    typography: "{typography.mono}"
    fontWeight: 600
    rounded: "{rounded.row}"
  server-detail:
    backgroundColor: "{colors.card-surface}"
    rounded: "{rounded.card}"
    padding: 16px 20px 20px
  server-detail-footer:
    backgroundColor: "{colors.card-muted}"
    padding: 12px 20px
  server-mark:
    size: 28px
    rounded: "{rounded.row}"
  server-mark-monogram:
    backgroundColor: "{colors.track}"
    textColor: "{colors.ink-secondary}"
    size: 28px
    rounded: "{rounded.row}"
  used-by-chip:
    textColor: "{colors.ink-secondary}"
    typography: "{typography.small}"
    rounded: "{rounded.pill}"
    padding: 0 12px 0 10px
    height: 28px
  used-by-chip-on:
    textColor: "{colors.ink-primary}"
    rounded: "{rounded.pill}"
  tools-list:
    backgroundColor: "{colors.well}"
    rounded: "{rounded.tile}"
    padding: 6px 12px
  app-icon:
    backgroundColor: "{colors.mark-plate-top}"
    size: 824px
  app-icon-small:
    backgroundColor: "{colors.mark-plate-top}"
    size: 824px
  menu-bar-glyph:
    height: 18pt
    size: 36px
---

# Design System: EnvRouter

## Overview

**Creative North Star: "The Sorting Frame"**

EnvRouter is a native-feeling Mac utility, opened occasionally to set up profiles, to manage the MCP servers its agents load, or to find out why a folder didn't route. It is quiet, precise and dense in the way System Settings is: 13px system type, 26px controls, nothing decorative. Its materials and controls follow current macOS (macOS 27, measured natively): a 52px unified toolbar of 34px capsules, 12px card corners and soft two-step card shadows, while form buttons stay 26px and fields 28px on purpose, denser than the system default. The structure carries the product's one rule. Each profile is a card that holds the folders it owns, and a nested folder owned by another profile sits inside its parent's card as a carve-out tagged with the owner's colour, so "the most specific folder wins" is something you see.

The window is two places under one titlebar switch. **Profiles** is the map: the Sorting Frame, a post-office pigeonhole frame rendered as layered modern-Mac cards. **Servers** is the workbench: a master-detail split (in the manner of Mail or Notes) with every server in a list card and the chosen one's editor in a card beside it. Assignment between them is editable from both sides and visible on the cards. The user overrode an earlier flat, hairline-ruled sheet ("it's hard to tell between surfaces"), so depth is structural: a window ground through which macOS vibrancy shows faintly, opaque cards on it, and raised surfaces above those. Neutrals lean a few percent toward the app icon's signal-box navy, so the window belongs to its mark. The system accent follows the user's macOS accent colour and is spent on the one action that matters, selection, focus and the filed slip. Status always pairs colour with shape. Mono appears only where the text is a path, a name or a value worth copying.

The product's mark, "Points", carries the same idea into system chrome: a Finder-blue folder on a dark navy tile whose track forks to two accounts and lights the one it uses. In the menu bar it becomes a solid template folder with the fork cut through it. The mark is drawn as SVG and rendered by hand into every raster; it has its own fixed palette and does not theme. The window shows it once, in the titlebar; two illustrations drawn from it open it up for the first-run welcome and the empty server library.

Rejected, by the user: a web-app look, the System Settings sidebar-and-switches default, the flat ruled sheet, an inline profile editor in the grid, a slide-over drill-down three levels deep, and a sidebar app that would hide the map.

**Key Characteristics:**

- Two views, Profiles and Servers, under one segmented switch in the titlebar (⌘1, ⌘2).
- Three surface layers (window ground, card, raised), each visibly distinct in light and dark; the ground lets macOS vibrancy through, cards stay opaque.
- Neutrals tinted toward the icon's navy.
- One accent button per window state.
- Status is shape plus colour, in a tinted tile, or a solid badge on a one-line status.
- Toolbar controls are 34px capsules, as macOS 27 draws them; form controls stay 26px rounded rectangles.
- Working routing is a quiet line on the ground; only a state that needs attention gets a card.
- Id-keyed profile colours drawn from a status-free palette, washing each profile card's header.
- Servers wear their own logo in a brand-tinted tile; brand colour stays in the tile.
- System sans for everything; mono only for paths, names and values.
- Focus rings and field edges hold 3:1.
- Damped motion around 140 to 300ms on one settle curve; reduced motion keeps the fades and drops the movement.
- One mark in two cuts (the regular cut above 64 px, the small cut at 64 px and under) plus an alpha-only menu bar template.

## Colors

A cool, navy-tinted grey ground with white (dark: navy graphite) cards, one system accent, three status hues, eight profile hues that never borrow from status, and server brand colours confined to their logo tiles.

**How theming is applied.** Light and dark follow the system through a `prefers-color-scheme: dark` media query that redefines the `--er-*` custom properties on `:root` (`color-scheme: light dark` is set, so native controls and scrollbars follow too). There is no in-app toggle and no class or stored preference. The accent is derived from the `AccentColor` system keyword, so it tracks the user's macOS accent, but held to contrast, since system accents are bright (blue under white text is 4.0:1, yellow far less). Where WebKit has relative colour (`@supports (color: oklch(from AccentColor min(l, 0.5) c h))`), the accent's OKLCH lightness is clamped, keeping its hue: the fill (`system-accent`) at most 0.5 under white on-accent text, and the ink (`accent-ink`) at most 0.48 in light and at least 0.82 in dark. Measured across every macOS accent, that holds 5.2:1 for text on the fill and 4.5:1 for ink on the card, the tint and the well. Older WebKit mixes `AccentColor` instead (the fill 15% toward black with `AccentColorText` on it, the ink 20% toward black in light and 35% toward white in dark), which holds for blue but not the lightest accents. `system-accent`, `system-accent-dark`, `accent-ink` and `accent-ink-dark` are the fallbacks without `AccentColor`. A reviewer checks both themes by switching macOS appearance, and should check at least one non-blue system accent.

**How vibrancy is applied.** The Tauri window is transparent with macOS's `underWindowBackground` effect (following the window's active state). Only inside the app (`main.tsx` sets `data-vibrant` on `<html>` when Tauri is present) the body ground becomes `window-ground` at 76% over the vibrancy, and the titlebar band (`data-titlebar`) `window-ground` at 90%, so text on the ground keeps its contrast over any wallpaper. Cards, raised surfaces and fields stay opaque. In the browser preview there is no `data-vibrant` and the ground is solid.

### Primary

- **System Accent** (`system-accent`, from AccentColor at runtime): the fill. The window's single primary button, a checked checkbox, the switch's on track, the current setup step and text selection (30% mix). On-accent text holds 4.5:1 on it.
- **Accent Ink** (`accent-ink`, from AccentColor at runtime): the accent as a line or text. The focus ring (solid, 2px, 2px offset), selection and drop-target outlines, the caret, plain buttons, the selected server's name, hovered server links, the login-shell chip, a pressed icon button, and the filed slip. It holds 4.5:1 on the card, the accent tint and the well in both themes.
- **Accent Tint** (`accent-tint`, 9% accent over card; 18% in dark): the wash behind a drop-targeted card, the selected server row, the filed slip, the hovering docket, plain-button hover, an active Keychain lock, and the login-shell chip.

### Status

- **Routed Green** (`status-ok`): routing on, a passing check, a server that answered, completed setup steps, an installed shell's dot, the working-routing badge.
- **Caution Amber** (`status-warn`): routing off, a folder owned by a profile that doesn't set this agent, a server that needs a sign-in.
- **Problem Red** (`status-problem`): blocked routing, a missing shim, a server that didn't answer, errors, inline save errors.

### Profile colours

Eight hues (`profile-cobalt` through `profile-graphite`): blues, purples, cyans and greys only. Each profile's colour appears as its dot (card header, carve-outs that point to it, inspector header, server rows, Used by chips, "off in" marks), as a light wash across its card header (7% of the colour over the card; 12% in dark), and as the fill and 1.5px ring of a Used by chip that's on (16% over the card). A dot or a ring says which profile, so every hue holds 3:1 (WCAG 1.4.11) on every surface it sits on, in light and in dark (`ui.test.ts` measures each one). One hex serves both themes, which leaves a narrow band: the colour has to be dark enough for the white card and its chip fill, and light enough for the dark card, well and chip fill, so all eight sit at OKLCH lightness 0.60 to 0.63 and differ by hue and chroma. The washes and fills keep their alphas (7%, 12%, 16%), so the cards look as they did. Lagoon, violet, slate, sky, amethyst and graphite were adjusted for it; cobalt and orchid already held. Sky is its own value, `#3187cd`, which was `#4aa3e8`, 2.73:1 on white and now only the mark's `mark-lit`.

| Colour   | Hex       | Card | Muted card | Well | Header wash | Selected row | Chip fill | Dark card | Raised | Dark well | Dark wash | Dark row | Dark chip |
| -------- | --------- | ---- | ---------- | ---- | ----------- | ------------ | --------- | --------- | ------ | --------- | --------- | -------- | --------- |
| cobalt   | `#4f7cf0` | 3.84 | 3.55       | 3.45 | 3.54        | 3.37         | 3.19      | 4.10      | 3.70   | 3.20      | 3.54      | 3.42     | 3.36      |
| orchid   | `#c45ab8` | 3.82 | 3.53       | 3.44 | 3.52        | 3.35         | 3.16      | 4.12      | 3.72   | 3.22      | 3.59      | 3.44     | 3.41      |
| lagoon   | `#038eac` | 3.84 | 3.55       | 3.46 | 3.53        | 3.37         | 3.16      | 4.10      | 3.70   | 3.20      | 3.57      | 3.42     | 3.39      |
| violet   | `#8669ff` | 3.83 | 3.55       | 3.45 | 3.54        | 3.37         | 3.18      | 4.10      | 3.70   | 3.20      | 3.55      | 3.43     | 3.37      |
| slate    | `#7082b4` | 3.79 | 3.51       | 3.41 | 3.51        | 3.33         | 3.18      | 4.15      | 3.74   | 3.24      | 3.56      | 3.47     | 3.37      |
| sky      | `#3187cd` | 3.83 | 3.55       | 3.45 | 3.54        | 3.37         | 3.18      | 4.10      | 3.70   | 3.20      | 3.55      | 3.43     | 3.37      |
| amethyst | `#a860e1` | 3.87 | 3.58       | 3.48 | 3.57        | 3.40         | 3.21      | 4.06      | 3.67   | 3.17      | 3.53      | 3.39     | 3.35      |
| graphite | `#7e838d` | 3.81 | 3.52       | 3.43 | 3.53        | 3.34         | 3.20      | 4.13      | 3.73   | 3.23      | 3.55      | 3.45     | 3.36      |

The raised surface in light is the card's white. Selected row is the fallback accent's tint (9% light, 18% dark) over the card; the system accent moves it a little, and the clamped accents keep it within a few hundredths. The chip fill is the colour's own 16% over the card, which its 1.5px ring and dot sit against; the ring also meets the card outside it at the Card and Dark card ratios. Closest pairs by OKLab distance are lagoon/sky, slate/graphite, slate/sky and cobalt/sky, as close as the palette was before.

### Server brand colours

A server whose name, URL host or package names a known brand (Simple Icons, `src/lib/serverLogo.ts`) wears that brand's logo in its own colour on a tile of 13% of the colour over the card. A near-black or near-white brand (luminance under 0.2 or over 0.85) takes the ink colour instead, so it reads in both themes. A server without a brand gets a monogram: its first letter, semibold, in secondary ink on the `track` colour.

### Mark

The app icon's own fixed palette, defined only in the SVGs in `src-tauri/icons/`. The window shows the mark only as those images and never takes a colour from it; the mark never follows the theme, the system accent or a profile.

- **Signal-Box Navy** (`mark-plate-top` to `mark-plate-bottom`, top to bottom): the 824 squircle plate. A radial glow of `mark-plate-glow` at 5% opacity falls from the top centre, and the same colour at 18% draws a 3px rim on the plate's edge.
- **Finder Blue** (`mark-folder-back`; front `mark-folder-front-top` to `mark-folder-front-bottom`): the folder. The back carries the tab; the front panel has a 5px white 50% highlight along its top edge and a 14px black 10% band where it overlaps the back.
- **Lit Route** (`mark-lit`): the branch the folder uses, drawn from the folder down through the pivot to the right-hand coin. In the regular cut it carries a pale rail sheen (#cfe8ff at 55%, 8.2 units wide). Its coin fills `mark-lit-coin-top` to `mark-lit-coin-bottom` with a 4px rim of #e6f3ff fading from 90% to nothing at 60% height. It was `profile-sky`'s hex until the profile colour was darkened to hold 3:1 on the card (below); the mark keeps this one, and in the mark it means "the route taken", not a profile.
- **Idle Route** (`mark-idle`; `mark-idle-small` in the small cut): the branch not taken and its coin. The idle coin is a gradient a step lighter than its track (#46526d to #333d55 regular, #5e6a87 to #4e5a76 small), so it stays visible on the navy plate.
- **Points Pivot** (`mark-pivot`): the single near-white disc where the track forks.
- **Account figures** (regular cut only): an avatar head and shoulders clipped inside each coin, #1a2236 on the idle coin and `mark-plate-bottom` on the lit one.

### Neutral

- **Window Ground** (`window-ground`): the window background and titlebar band; translucent over vibrancy in the app.
- **Card Surface** (`card-surface`): profile cards, the health banner, setup card, the server list and server detail, the inspector's folder and MCP lists, the catalog and import lists, and the icon tiles of the Servers empty state.
- **Muted Card** (`card-muted`): Everywhere else, the inspector and server editor footers.
- **Raised Surface** (`raised-surface`): the Shells and Editors popovers, the profile inspector, the docket's check result. In light it equals the card colour and is separated by shadow alone; in dark it is a step lighter (`raised-surface-dark`).
- **Field and Button Surfaces** (`field-surface`, `button-surface`): text fields, unchecked checkboxes, push buttons and the selected segment. In dark, buttons lift to a lighter grey and fields sink below the card.
- **Field Edge** (`field-edge`): the 1px inset stroke of every text field, chosen to hold 3:1 against both the field and the panel around it. It also rings an upcoming setup step.
- **Select Edge** (`select-edge`): the 1px inset ring on a chosen segment of a segmented control (the view switch, the docket's Agent and Shell, the Catalog's filters, Connects with). A white pill on the track is 1.33:1 on the titlebar's ground (1.15:1 on a card, 1.82:1 in dark), so lightness alone doesn't say which segment is chosen: the ring holds 3:1 against the track on the window ground, card and raised surface (light 3.68, 4.26, 4.26; dark 7.31, 6.79, 6.42) and against the segment's own fill (light 4.90, dark 4.02), and `ui.test.ts` measures each. The label steps up to 600 as well.
- **Track** (`track`): the segmented control's track (the toolbar's capsule too), a server monogram's tile, the plug tile of the Servers empty state, and the loading line's bar. In dark it darkens (black 32%) rather than lightening.
- **Well** (`well`): sunken, read-only content inside a card: a sealed Keychain value, a server's tool list, the stderr log of a failed check, and the Servers empty state's list of ways to add one.
- **Hairline Border** (`hairline-border`, navy at 10% in light): the 0.5px ring baked into card and raised shadows.
- **Rule** (`rule`): hairlines between card body and footer, between list rows, under the server list header, carve-out indents, the outline of New Profile, Everywhere else and an unselected Used by chip. Hairlines are 1px, or 0.5px on 2x displays. Rule is not a field stroke.
- **Primary Ink** (`ink-primary`): all reading text and folder leaf names.
- **Secondary Ink** (`ink-secondary`): supporting text, parent path segments, labels, placeholders, inactive segments and icons, the health line's summary, and an off shell's ring and name in the Shells control.
- **Tertiary Ink** (`ink-tertiary`): non-text strokes only. Used for the empty Everywhere else dot and the idle docket's dashed border at 45%.

### Named Rules

**The One Accent Rule.** At most one accent-filled button is visible per window state. On Profiles, the health banner's action outranks the check result's action, which outranks Check Folder… in the titlebar; whichever loses renders as a push button. With the profile inspector open, Save takes the accent and Check Folder… stands down. On Servers, Check Folder… is always a push button, a health banner shown there renders its action as a push button too, and the detail's footer action (Save, or Import N Servers) holds the accent; Save is disabled while the editor is clean. Two exceptions: a blocked banner's Check Again stays a push button, because the fix lives in the check result (Open ~/.zshrc and the like); with the result dismissed, Check Folder… takes the accent. An error banner's Try Again and the docket's Check Again (after a check that couldn't run, or beside the install command) are push buttons too, since Check Folder… stays the way to start over. In the docket only an action that fixes a problem takes the accent (Turn On, Open a file, Reinstall Shim, Edit or New Profile… for an agent no profile sets); Edit on Owned by, New Profile… on No profile owns this folder and Check Again only describe or retry, so they stay push buttons and Check Folder… keeps the accent. An unreadable config.json takes the accent whichever of its actions it offers, so a disabled Check Folder… never holds it: Open config.json, with Reveal in Finder (Show in Files off macOS) and Back Up and Start Over… beside it as push buttons until opening fails, when Reveal, which needs no editor, takes the accent (a failed Reveal or a refused Start Over moves nothing); or Try Again when there's no home folder to open it from. Uninstall EnvRouter… (Shells popover footer) is a push button wherever it shows, never the accent, and a native warning confirms it.

**The Status-Free Palette Rule.** Profile colours never use red, amber or green, which belong to status, so a profile tag can't read as a verdict. Colours are keyed by profile id, so they survive renames and reordering, and a profile moves off its preferred colour only when another profile on screen already holds it.

**The Logo Tile Rule.** A server's brand colour lives only inside its ServerMark tile. It never becomes a dot, a wash, a text colour or an outline, so a red brand can't read as a problem and a server can't pass for a profile.

**The Fixed Mark Rule.** The mark's palette is fixed in its SVGs. It is not recoloured for a profile, the system accent or dark mode; below the folder, the lit branch is the only blue and the idle branch stays grey.

**The Readable Ink Rule.** `ink-tertiary` is never used for text that must be read. Its contrast is for strokes and empty-state marks only; readable secondary text uses `ink-secondary`.

**The Three-to-One Rule.** Anything that marks where a control is or where focus sits holds 3:1 against what's around it: the focus ring is solid accent ink, a text field's edge is `field-edge` (which holds 3:1 on the well too), not `rule`, and an off switch carries the same edge. So does anything that marks what is chosen: a chosen segment's `select-edge` ring, the bar and the ring on a chosen server row and a pressed icon button (accent ink on the tint is 4.8:1 in light and 5.0:1 in dark). The accent tint alone is 1.14:1 on the card (1.20:1 in dark), so it never says "chosen" by itself.

## Typography

**Body Font:** the macOS system font (-apple-system, SF Pro Text, with Helvetica Neue and sans-serif fallbacks)
**Mono Font:** ui-monospace (SF Mono, with Menlo fallback), contextual alternates off and tabular figures on

**Character:** Native Mac metrics at the scale of System Settings. Hierarchy comes from weight (400, 500, 600) and ink step, not size; the working ramp spans 11 to 14px, and two larger sizes exist for hero moments only.

### Hierarchy

- **Display** (600, 22px, 28px, -0.01em tracking): the first-run welcome's heading, "The folder decides". Nowhere else.
- **Heading** (600, 17px, 22px): the Servers detail heading when nothing is selected ("Add your first server", "Add a server").
- **Title** (600, 14px, 19px): profile card names, the inspector heading, Everywhere else, the server list heading ("Servers" with its count in 400 secondary ink), the Catalog and Import headings, and the server editor's heading, which is a server name and so is set in mono at title size.
- **Body** (400 or 500, 13px, 18px): the base size. Banner titles, setup heading, primary button labels, shell names, catalog entry labels, the Servers empty state's way labels and the Tools headline use 500; the docket headline uses 600 at body size. The app name in the titlebar is body size at 700, as macOS 27 sets a toolbar title.
- **Small** (400, 12px, 16px): banner detail, verdict notes, empty-state lines, card footers, segmented controls, carve-outs, Used by chips, server names in lists, catalog descriptions, the health line (its "Routing is on" at 500) and summary, the Shells control's names, and the Servers empty state's descriptions.
- **Label** (500, 12px, 16px, `ink-secondary`, sentence case): form labels, fieldset legends and section headings (Used by, Name, Connects with, Tools) in the inspector and server editor.
- **Caption** (400, 11px, 14px): agent variable names, field notes, the login-shell chip, setup step numerals, ⌘ shortcut hints, a server row's transport and tool count, tool descriptions, "off in", tool names in a profile's tool filter.
- **Mono** (400, 12px, 16px): paths, environment variables, server and tool names, commands and URLs. Paths split into a secondary-ink parent and a primary-ink leaf so the folder name reads first.

### Named Rules

**The Mono-for-Values Rule.** Mono is only for paths and values (folder paths, `NAME=value` pairs, binary locations, startup files, variable names, server and tool names, commands, URLs). Labels, headings and prose stay in the system sans; a catalog entry's display label ("GitHub") is sans, the name it saves as is mono. Mono text is selectable, and so is error text (which turns neutral ink while selected, since red on the selection wash is under 3:1) (a banner's detail, an editor's inline error, a check's message), since that is what gets pasted into a report; the rest of the window is not.

**The Quiet Default Rule.** A default, empty or fallback state ("Every agent uses its default config", "No servers yet", "No folders yet", "Folders no profile owns", "Not checked yet", "All tools", "In Keychain", placeholders) is set in italic secondary ink, so it reads as absence rather than content.

**The Hero Moments Rule.** `heading` and `display` belong to a view with nothing else to show yet: the first-run welcome and the empty server detail. A working surface never sets type above title size.

## Layout

A single native window with an overlay titlebar. The 52px titlebar band is draggable; the traffic lights are centred on its 26px centre line, level with the icon and the view switch, and its content starts at an 86px inset. `trafficLightPosition` x 18, y 24 doesn't place them: tao uses it for their x and for the height of AppKit's titlebar container (a button plus y), and AppKit keeps each button 9pt above that container's bottom edge and resets the container to 32pt on a resize, so y 24 lands them at 22 on macOS 27.2, where 1e7f731 had measured 26.5. `src-tauri/src/traffic_lights.rs` takes the container's frame as tao does and puts each button's centre 26px (half the band, which a test holds to `Titlebar.tsx`'s `h-[52px]`) below the window's top, at launch and on every resize, move, focus change, appearance change and change of display density, straight from the event so no frame draws with them in AppKit's place. A y below 19 would leave the container too short to hold them, so the module leaves them where AppKit put them (and asserts in debug builds). Left to right: the app icon (22px) and name, then 12px on the Profiles | MCP Servers segmented switch, then, pushed right with 8px between them, the Shells control, Editors… and Check Folder… (⌘O), each a 34px toolbar capsule. Editors… appears only when an editor on the machine has an agent extension EnvRouter can route. ⌘1 and ⌘2 switch views; both stand down while the profile inspector is open. Switching view closes either popover, and opening one closes the other.

Everything under the titlebar starts 8px below its edge, in both views and every health state, matching the 9px the toolbar capsules leave inside the band.

**Profiles view**, top to bottom under the titlebar: the health line (a 20px line on the ground while routing works, a banner card for any state that needs attention, or the three-step setup card for steps 2 and 3), a scrolling profile grid, and the docket along the bottom. Before the first profile there is no banner and no grid: the Welcome fills the view, centred. The window body does not scroll; only the grid does, with a soft fade mask at its top (10px) and bottom (18px) edges.

**Servers view**: the banner only when routing needs attention (not when it's on, loading or in setup), and the pending line while an uninstall runs, then a two-card split with a 12px gap, 16px side and bottom gutters and 8px at the top. The list card is 232px wide, 264px from a 820px window up; the detail card fills the rest. Both cards run full height; the list and the editor body scroll inside their cards while headers and footers stay put. Catalog and Import open in the detail card, so nothing sits more than one level deep. Checking a folder (⌘O, a drop, the menu bar) switches to Profiles, where the answer files.

- **Gutters:** 16px window gutter for banner, grid, server split and docket; 12px gap between cards; 20px padding inside the inspector and server detail, with 24px between their sections.
- **Grid:** `repeat(auto-fill, minmax(240px, 1fr))`. Cards have a 176px minimum height and stretch to their row.
- **Card interior:** header 10px vertical, 14px left; folder rows 4px by 6px; footer 8px by 14px under a hairline.
- **Server list:** header 8px vertical, 14px left, hairline under; the filter field, once shown, 6px from the card's edges; rows inside 6px padding with 1px between them.
- **Server detail:** header 16px top, 12px bottom, 20px sides, hairline under; footer 12px by 20px on muted card under a hairline.
- **Overlays:** the profile inspector slides in from the right edge at `min(440px, 100% − 40px)`, full window height, with its body scrolling and Save pinned in a footer. The view stays in place behind a scrim (black 15%, 35% in dark). The Shells and Editors popovers hang from their own button, right edges aligned and clamped to the 16px gutter, `min(440px, 100vw − 32px)` wide, and never taller than the window less 16px at the bottom: a small window or a text-spacing override scrolls the panel instead of clipping its last row.
- **Docket:** at least 60px tall. The verdict keeps a 300px minimum and the actions wrap underneath it in a narrow window rather than squeezing it. Its headline wraps rather than truncating; the folder path beside it gives way first, dropping to its own line and ending in an ellipsis. In a window under 520px tall the note keeps to one line (the full text in its tooltip), so a row of cards stays in view; each value carries its full text as a tooltip. While config.json can't be read there's no docket, since there's nothing to check against. The grid's scroller keeps a stable gutter, so a scrollbar appearing never reflows the cards.
- **Narrow window:** under 900px the app name hides (kept for screen readers); with three shells, under 760px the Shells control's names hide and its dots stay (the names kept for screen readers and in the popover). When the toolbar is still too tight (a text-spacing override at the minimum window), the Shells control is what gives way: its names truncate before Check Folder… would clip. Editors… is icon-only at every width. Check Folder… and the view switch always keep their text. The window's 680px minimum fits it all.

**Viewports that matter** (instead of 390 / 768 / 1440):

- **900 × 620**, the default window: a three-column grid; a 264px server list.
- **680 × 460**, the minimum window: a two-column grid; a 232px server list; the docket's actions wrap below the verdict, and the inspector still fits at full height.
- Check both views at both sizes in light and dark.

**Platform chrome.** One visual world on every system; only the parts the system owns change. They follow `SetupStatus.platform` (the user agent stands in until it loads, so the first frame already uses the right modifier), through `usePlatform()` in `src/lib/platform.ts`. The browser mock shows Linux with `?platform=linux`.

- **macOS:** the 52px band is the title bar: traffic lights, an 86px inset, the app icon and name. The ground is translucent over vibrancy. Shortcuts use ⌘ and read `⌘O`. Secrets are "In Keychain"; folders "Reveal in Finder". Closing the window keeps EnvRouter in the menu bar. The menu bar is the system's default with three changes: Settings… (⌘,) after About in the app menu, which opens the Shells popover since there's no Preferences window; EnvRouter's own Quit, which asks about unsaved edits; and a Help menu with EnvRouter Documentation and Report an Issue, which open without bringing the window forward: a failure brings it back, with a banner titled "Couldn't open Report an Issue" and Try Again.
- **Linux (and WSL through WSLg):** the system draws a normal title bar that already names the app, so the band is only the toolbar: a 16px inset (the window gutter), no icon or name (the name stays for screen readers). The window is opaque, with the solid ground. Shortcuts use Ctrl and read `Ctrl+O`. The secret store is the "keyring" ("In the keyring", "Saved to the keyring"); folders "Show in Files". Closing the window quits, because a Linux desktop may have no tray to return from. There's no menu bar: Settings… is Ctrl+, and the help links are in the Shells popover. Fonts fall back to the desktop's own (`system-ui`, Cantarell, Ubuntu, Noto; DejaVu or Ubuntu Mono). The accent still follows the system's `AccentColor` where WebKitGTK reports one.

**The mark's grid.** Both icon cuts sit on a 1024 grid with the plate as a continuous-corner squircle 824 wide (100 to 924 on both axes), centred, leaving the standard macOS margin for the system shadow.

- **Regular cut** (`app-icon.svg`): folder 400 wide (x 312 to 712, y 186 to 486), top centre. The track leaves from under it at y 470, runs down to the pivot (r 22) at y 598, and curves out to two coins (r 58) centred at y 790, idle at x 330 and lit at x 694. Track width 34, round caps.
- **Small cut** (`app-icon-small.svg`): the same composition drawn bolder. Folder 500 wide (x 262 to 762, y 150 to 530), track 72 wide from y 500, pivot r 40 at y 650, coins r 96 at y 800 (x 312 and 712). No account figures and no rail sheen.
- **Menu bar glyph** (`tray.svg`): an 18 × 18 viewBox (origin 2, 2.15) that hugs the folder, because tray-icon draws the image 18 pt tall whatever its size. Rendered at 36 × 36 px (2x).

## Elevation & Depth

Layered. Depth is structural and tells the surfaces apart: the window ground is flat (and, in the app, translucent over macOS's under-window vibrancy), cards sit on it with a hairline, a 1px contact shadow and a soft spread beneath, and raised surfaces (popover, inspector, check result) float with a deep, diffuse shadow. In light, shadows are tinted toward the same navy as the neutrals (`rgb(16 24 48 / …)`); in dark they are black. Every shadow carries a 0.5px hairline ring so edges stay crisp on both themes. Inside a card, sunken read-only content sits in a well rather than on another shadow. The app icon has its own three-step depth, drawn as SVG drop shadows in black: the plate lifts (0 10, blur 12, 28%), the folder and pivot drop above the track (0 10, blur 14, 45%), and the track and coins sit in contact with the plate (0 6, blur 7, 45%). The menu bar glyph has no depth; it is a flat template. Inset 1px rings, not shadows, mark the flatter containers (Everywhere else, New Profile, text fields, unselected Used by chips).

### Shadow Vocabulary

- **Card** (`0 0 0 0.5px hairline, 0 1px 2px rgb(16 24 48 / 0.05), 0 3px 10px -4px rgb(16 24 48 / 0.08)`; dark `…, 0 1px 2px rgb(0 0 0 / 0.35), 0 3px 10px -4px rgb(0 0 0 / 0.3)`): profile cards, the health banner, setup card, the server list and detail cards, the inspector's lists, the New Profile plus disc.
- **Raised** (`0 10px 30px -6px rgb(16 24 48 / 0.2), 0 2px 6px rgb(16 24 48 / 0.06), 0 0 0 0.5px hairline`; dark `0 12px 32px -6px rgb(0 0 0 / 0.6), …`): the Shells and Editors popovers, the profile inspector, the docket's check result.
- **Push** (`shadow-push`: `0 0 0 0.5px rgb(0 0 0 / 0.14), 0 1px 2px rgb(0 0 0 / 0.08)`; dark `0 0 0 0.5px rgb(0 0 0 / 0.5), 0 1px 2px rgb(0 0 0 / 0.3), inset 0 0.5px 0 rgb(255 255 255 / 0.12)`): push buttons at every size, and the icon tiles of the Servers empty state.
- **Primary** (`shadow-primary`: `0 1px 2px rgb(0 0 0 / 0.18), inset 0 0.5px 0 rgb(255 255 255 / 0.18)`; dark `0 0 0 0.5px rgb(0 0 0 / 0.5), 0 1px 2px rgb(0 0 0 / 0.3), inset 0 0.5px 0 rgb(255 255 255 / 0.22)`): the accent button. The 0.5px lit top edge is a control's upper rim catching the light, as macOS controls show it; in light it rides only on the accent fill.
- **Contact:** the switch knob, the selected segment (the toolbar's sliding thumb too) and a checked checkbox carry a small 0.5px-offset contact shadow.

### Named Rules

**The Three Layers Rule.** Every surface belongs to one of three layers: window ground, card, or raised. New surfaces pick a layer; they don't invent a fourth shadow. Vibrancy belongs to the ground alone: cards and raised surfaces are always opaque.

**The Outline Selection Rule.** Selection and drop-target states on cards use an outline (2px accent, 2px offset), never a box-shadow, because a card's own shadow utility would override a shadow ring. A drop target adds the accent tint behind the outline. Rows inside a card select with the accent tint instead.

## Shapes

Gently rounded, concentric corners. Cards, banners, the docket and the popovers use 12px, and so does the 48px plug tile; status tiles and the tools well use 8px; regular buttons, fields, icon buttons, folder rows and sealed wells use 6px. The bigger controls are capsules, as macOS 26 and later draw them: every toolbar item (34px), the view switch's track and thumb, and the large hero button (28px). Inside a 12px container, nested shapes step down (the Servers empty state's list well at 10px; server rows, popover rows, the small segmented track and the way tiles at 7px; segments at 5px; checkboxes at 4px). A profile card's header wash follows the card's top corners. Profile dots, shell dots, step numerals, the switch, the status badge, Used by chips and the login-shell chip are full circles or pills. A ServerMark's corner is a quarter of its size, never under 5px (9px at 36, 7px at 28, 5px at 20). The inspector panel is square-cornered because it is flush to the window edge, as macOS 27 runs inspectors edge to edge. The focus ring draws with a 6px radius.

The mark's plate is a continuous-corner squircle, not a rounded rectangle; its corners follow the macOS app-icon shape. Inside it everything is rounded: a Finder folder with a curved tab, a round-capped track, round coins and a round pivot. The menu bar folder uses 1.6-unit corner radii on its 18-unit grid.

Carve-outs and slips indent 13px under their parent folder with a hairline left rule; a profile's tool filter indents the same way under its server. The idle docket is the one dashed shape in the system (1.5px dashed). Icons come from Lucide (`src/components/icons.tsx`), rendered as inline SVG at 16px with a true 1.5px stroke (`absoluteStrokeWidth`), so 14px, 12px and 11px variants (folders, the plug, branches, chevrons, locks, transports) keep the same line weight.

## Components

### Buttons

Native push buttons, small and tactile.

- **Sizes:** regular, the form control: gently rounded (6px), 26px tall, 12px horizontal padding, 6px icon gap. Large: a 28px capsule with 16px padding, for a hero's one action (the Welcome's New Profile). Toolbar: a 34px capsule with 14px padding, for the titlebar's controls. Plain buttons are always regular.
- **Push:** button surface with the push shadow; hover darkens slightly (brightness 0.97), active to 0.9. A push button held open (the Shells control or Editors… while its popover is open) stays at 0.9.
- **Primary:** system accent with on-accent text at 500 weight and the primary shadow's lit top edge; hover brightens (1.05). Only one per window state (see The One Accent Rule).
- **Plain:** accent text with no fill, 8px padding pulled back into the margin; hover shows the accent tint. Used for in-row actions such as Undo, Replace, All On and All Off (the last three at 22px).
- **Icon button:** 26px square, borderless, secondary ink; hover adds an 8% ink wash and primary ink. Pressed (`aria-pressed`, such as Add from Catalog while the Catalog is open, or `aria-expanded` while a menu it opened is showing, such as a folder row's or a server row's …) takes the accent tint, accent ink and a 1px accent-ink ring, since the tint alone is 1.14:1. Always carries an accessible label and tooltip.
- **Disabled:** 45% opacity, no pointer events. A button that must keep focus while busy (Check Server while running, Save while saving) takes `busy`: `aria-disabled` at the same 45%, ignoring presses.

### Chips

- **Login shell:** an accent-tinted pill with accent caption text, beside the default shell's name in the shells popover.
- **Used by:** one pill per profile in the server editor, 28px tall, small text, the profile dot leading. Off: secondary ink inside a 1px rule ring, the dot at full strength (a faded dot would fall under 3:1), a 5% ink wash on hover. On: primary ink on 16% of the profile's colour over the card with a 1.5px ring of the colour. The change runs 150ms on the settle curve. This is the one place a profile colour fills a control.

### Cards / Containers

- **Profile card:** card surface, 12px, card shadow, 176px minimum. Header: a wash of the profile's colour (7% light, 12% dark), profile dot, name (title), pencil icon button; when the profile is in the inspector the pencil becomes an accent "Editing" label, holding the pencil's 26px so the card doesn't shift, and the card takes the selection outline. Body: folder rows (folder icon, mono path, parent secondary and leaf primary, then an ellipsis icon button, "Actions for ~/dev/work", `aria-haspopup="menu"`, hidden at rest and shown on row hover or keyboard focus, and held in view, pressed (`aria-expanded`, the accent tint), while its menu is open, since the pointer is on the menu by then; it sits flush with the row's right edge, in the pencil's column, 8px from the card; its 26px box takes negative vertical margin so a row stays 24px; it opens a native menu holding Check This Folder and Reveal in Finder, under the button on macOS and at the pointer elsewhere (a position there counts from the system title bar, which the window can't measure), and focus stays on it; a carve-out row has none, its owner's card does), each followed by its carve-outs. Right-clicking a card or folder opens the full menu: Edit Profile…, Duplicate Profile…, Reveal MCP Folder in Finder (Show MCP Folder in Files off macOS; only when the saved profile has servers), a separator, Check This Folder and Reveal in Finder (on a folder), a separator, Delete Profile…. Footer under a hairline: see Card footers under Iconography.
- **Carve-out:** small secondary text indented 13px with a hairline left rule: branch icon, relative path in mono, then the owning profile's dot (8px) and name aligned right.
- **New Profile:** a flat placeholder (inset 1.5px rule ring, no fill) with a 36px card-surface plus disc, label and ⌘N hint. Hover fills it with card surface and turns it accent; while creating, it shows the accent tint with a 2px accent ring.
- **Everywhere else:** muted card with an inset rule ring, no shadow and no header wash, an empty circle dot, and title in secondary ink. It always sits last.
- **Health line:** working routing doesn't ask for attention, so it isn't a card: a 20px line on the ground, a 16px status badge, "Routing is on in zsh and bash" at 500, and, right-aligned in secondary ink with tabular figures, what the map holds ("4 profiles · 6 folders · 6 MCP servers", servers left out at 0). While loading, the same 20px line holds a 12px `track` bar, 192px wide, that pulses only when motion is allowed, since working routing is the likeliest answer. Every health state, line or card, renders inside one persistent `role="status"` region, and every docket state is one polite live region, so a change is announced in place rather than as a new region appearing.
- **Health banner:** every other state: card surface, 12px padding: status tile, a one-line body-strong title, optional small detail, at most one accent action. An unreadable config.json adds a push Reveal and, only when the file won't parse, a push Back Up and Start Over… (confirmed first by a native sheet) beside Open config.json; a file from a newer EnvRouter or one that can't be read gets no Start Over. The actions wrap under the text when the window is too narrow for both. An error's Try Again sits beside its Dismiss icon; a message of several sentences (an uninstall that stopped on two files) sets each on its own line. An error that names what stopped says so in its title ("Uninstall stopped" instead of "Something went wrong"); so does a failed reveal ("Couldn't show config.json", "Couldn't open ~/.envrouter", "Couldn't show the MCP folder"), whose Try Again keeps the banner up with the button busy and focus on it until the answer (a success moves focus on by that rule; a banner that something else replaced or cleared meanwhile stays as that left it), and a repeat of the same message is set as a new line so the status region announces it again; a reveal from the menu bar that fails where the banner can't show it (the inspector is open and its scrim covers the banner, the status error has no room for it, or the unreadable-config banner is up and the place isn't config.json, whose Reveal has a line of its own there) is told in a native message titled for the place, and one that fails after an uninstall began is dropped, without bringing the window forward; when the uninstall finished and only quitting failed, the title is "EnvRouter is uninstalled", the message asks the user to quit, and Try Again quits again rather than uninstalling. Every banner action that removes its banner (Try Again, Reinstall Shim, Turn On, Check Again, Dismiss, a setup step's action) follows one rule: focus was on its button, so when the button goes with the banner, focus moves to Check Folder…, as after the docket's Dismiss, and to the status line (the region is focusable, `tabindex="-1"`) when Check Folder… is out of reach; a press that never had focus on the banner moves nothing. While an uninstall runs the banner holds one state whatever the files it is changing say: a quiet line the size of working routing's, a pending badge and "Uninstalling EnvRouter…", with no action; asking again from a stopped one keeps that banner in place with Try Again and Dismiss held busy until the answer, and when an uninstall stops, focus goes to Try Again, since the button that held it is gone. Nothing holds the accent meanwhile: Check Folder… and the docket stand down, and the titlebar's Shells control and Editors… look disabled but keep focus. A save that went through but left something undone (the secret store wouldn't drop a secret nothing uses) is a warn banner, "Saved, with a loose end", with the store's reason and a Dismiss icon only.
- **Setup card:** the banner's form for setup steps 2 and 3: "Set up EnvRouter" over the three `SetupSteps` (done: green with a check; current: accent; upcoming: a `field-edge` ring) and the current step's single primary action.
- **Welcome:** step 1, before any profile, replaces both the setup card and the grid: a centred column at most 440px wide that rises in (300ms), with the welcome illustration at 136px (96px in a window under 520px tall), "The folder decides" in display, one sentence in secondary ink stating the rule (the agent commands in mono, an uninstalled one followed by "(not installed)" in small italic secondary ink), the same `SetupSteps` centred, and a large primary New Profile with its shortcut hanging beside it in plain caption text, out of the layout, so the button sits on the column's axis. While the inspector is open over it, New Profile stands down to a push button, so Save stays the one accent.

### Inputs / Fields

- **Text field:** field surface, 6px, 28px tall, 8px padding, an inset 1px `field-edge` stroke; overflowing text ends in an ellipsis; placeholders in italic secondary ink. A mono variant holds paths and values at 12px.
- **Focus:** the stroke becomes a 1.5px inset accent ring (no outer focus outline in normal colours; under forced colours, which drop the shadow, the field keeps a transparent outline, which the system draws in its own colour).
- **Error:** shown inline as small problem-red text in the footer, never as a modal, and selectable. When it is about a field of its own (a profile's or a server's name, a server's command or URL, the name or value input of one row in Arguments, Environment or Headers), that field takes `aria-invalid` and the footer's message joins its `aria-describedby` (`invalidProps` in `ui.tsx`; `serverOf` names the field), and a failed Save moves focus to it, so the problem is read with the field and not only as an alert. One that isn't in a field (the backend refuses a save with only a sentence) stays in the footer alone, and focus stays on Save. Empty, it's the footer's spacer; once it says something it takes its own full-width row above the buttons (`Footer` in `ui.tsx`), so a sentence never squeezes between them. A save keeps Save focused (`Button`'s `busy`: `aria-disabled`, not `disabled`), and a saved server's editor reopens with focus on its row in the list.
- **Checkbox:** a drawn 14px box (4px corners) for rows whose whole surface is the label of a hidden native checkbox: unchecked, field surface with a 1px `field-edge` ring; checked, accent with an on-accent check (1.6px stroke) and a contact shadow. The row shows the hidden control's focus as the standard ring around the row (`focus-within-ring`).
- **Switch:** 28 × 16 pill, accent when on, 18% ink inside a 1px `field-edge` ring when off, with a white 13px knob that slides 12px over 150ms on the settle curve.
- **Segmented:** a `track` well with 2px padding; the selected segment is button surface with a contact shadow, a 1px `select-edge` ring and a semibold label (the unseen copy of each label holds the semibold width, so choosing never moves the others), the others secondary ink, primary on hover. Small size (7px track, 22px segments at 5px, small text) in the docket and the server editor, where the chosen segment simply lifts. Toolbar size for the titlebar's view switch: a capsule track of 30px capsule segments (body text, 14px padding) and one raised thumb that slides to the chosen segment over 200ms on the settle curve, as macOS 27's tabs do; under reduced motion it jumps, and under forced colours it takes `Highlight`. Segments may lead with an icon.
- **Keychain value:** every value field in the server editor carries a lock icon button at its right edge, in secondary ink; on (accent tint and accent), the value is masked and goes to the Keychain on Save. A new value under a name like `API_KEY` or `Authorization` starts with it on. A value already in the Keychain renders as a sealed well (6px, 28px): a lock, italic "In Keychain", and a plain Replace button; it is never shown or read back. With no secret store (`SetupStatus.secretStoreProblem`, off macOS: no Secret Service running, no Windows helper in WSL) the lock is disabled and every value shows as plain text, including one the editor marked for the store (by name, import, catalog, duplicate or Replace): `serverOf` saves it as plain text, deciding once for every path, a credential-looking one gets the plain-credential caution naming config.json, and the legend gives the store's reason. A store that is merely slow to answer isn't "no store": the lock stays on.

### Navigation

- **View switch:** the titlebar's toolbar-size segmented control, a capsule, Profiles (folder icon) and MCP Servers (plug icon), right of the app name. ⌘1 and ⌘2.
- **Titlebar:** the app icon (the small cut at 22px, 8px before the name) and the app name in body at 700; the view switch; then three toolbar capsules. **Shells**: each shell's state lives in the control that changes it, one capsule of dots and names (a green dot when on, an empty secondary-ink ring when off, a red cross when blocked; on names in primary ink, off ones in secondary) and a disclosure chevron that opens the Shells popover. Its accessible name begins with the visible names and goes on with a hidden ", Shells: zsh on, bash off", so speech input matches what's on screen. **Editors…**: an icon-only 34px capsule, its name the label and tooltip. **Check Folder…** (⌘O): its icon and label. Check Folder… takes the accent only on Profiles and only when nothing outranks it; its label always reserves the accent's 500-weight width, so the toolbar doesn't shift as it stands down.
- **Server links:** a server name in a profile card's footer opens that server's editor in Servers.
- **The context-menu key** (or Shift+F10) on a card's name or a server row opens its menu under the focused control, on macOS, not at the control's centre as a pointer's menu would: a `contextmenu` is the keyboard's unless it is the right button, a Ctrl-click, or follows a pointer that is down or let go within half a second on the same control (a touch or pen long-press, whatever button the engine reports); WebKit's key sends button 0 and Chromium's -1 with centre coordinates.
- **The profile inspector holds Tab:** (over the controls Tab really lands on: not `tabindex=-1`, hidden or disabled, one radio per group) at its last control Tab goes to its first, and Shift+Tab at the first goes to the last, since the window behind it is inert and focus would otherwise fall to the page.
- **Lists by keyboard:** the server list's rows and the Catalog's entries are real one-stop lists and take the arrow keys, Home and End as a **roving tab stop** (`useRoving`): one item is in the Tab order, the arrows move it, and Tab leaves the list instead of stepping through every row (the row's "…" is the one stop after it). Not `aria-activedescendant`: every item is a real button, so real focus keeps its ring, Enter and Space, and the context-menu key opening the menu under the focused row. The stop is the row last used (focused, or clicked, since WebKit doesn't focus a clicked button), until that row goes away, then the open server's row, then the first. The profile grid is not roving: its cards hold controls of their own, so every card's name and New Profile stay in the natural Tab order, and the arrow keys are an added way between them (`onGridKeyDown`; Left and Right in order, Up and Down to the nearest card in the row above or below, measured by each card's whole box, since a name sits lower in a card than New Profile does). The arrows stop at the ends rather than wrap; the context-menu key on a card opens its menu under the focused control, on macOS.
- **Shortcuts that act on the window's state:** ⌘N (Ctrl+N) is New Profile on Profiles and Add by Hand on Servers, and never switches views (on a blank server that's already open it leaves the draft as it is and focuses the name, as Add by Hand does); ⌘S (Ctrl+S) presses the open editor's Save, the profile inspector's or the server editor's, exactly as a click would (disabled while the form is clean, ignored while it saves) and does nothing with no editor open, on Profiles with the server editor hidden behind it, or in Catalog, Paste and Import. ⌘O and the menu bar's Check Folder… that can't start (the inspector is open, or config.json can't be read) say why in a native note, as Check Last Folder does; the titlebar's button needs no note, since it is out of reach while the inspector is open.

### Iconography

One vocabulary, so a glance says what a row is:

- **Agents** wear their own marks (Simple Icons, CC0): Claude's starburst and the Copilot face, monochrome in ink colour, at 14px in card footers and the inspector and 12px in the docket's Agent segments. An agent without a mark gets Lucide's bot.
- **MCP** is the plug: the MCP Servers segment, a card footer's server line, and the Servers empty state's tile once the library has servers.
- **Servers** wear a ServerMark (below), never the plug, wherever one server is listed.
- **Transports**: a terminal for Command, a globe for HTTP, a radio tower for SSE, a cable for WebSocket, on server rows and catalog entries (11px) and the Connects with segments (12px).
- **Actions**: a down chevron closing the Shells control (it opens a popover), an ellipsis for a folder row's or a server row's actions menu, code brackets for Editors…, a folder with a lens for Check Folder…, a plus for Add Server, a package for the catalog, an import arrow for Import, a pulse for Check Server, a lock for the Keychain.
- **Card footers** are a two-column list: the mark, then the value in mono. Each agent line shows its config folder; the plug line lists the profile's servers, each name a link with a resting underline (28% ink, 3px offset) that turns accent on hover. More than three servers show the first two and "+N", which expands the list in place and moves focus to the first name it revealed. The label lives in the tooltip and for screen readers. An agent a new terminal doesn't find gets "Not installed" after its folder (caption, quiet italic, never truncated before the folder is). A profile that routes no agent says so in quiet italic; above a plug line it starts in the value column.

### ServerMark

A server's face: its brand logo (Simple Icons path, 56% of the tile) in the brand colour on a tile of 13% of that colour over the card, or the ink colour for a near-black or near-white brand; a server with no brand gets its initial (46% of the tile, semibold, secondary ink) on the `track` colour. The protocol's own reference servers wear the MCP logo; a Docker command wears Docker's. Sizes: 36px in the server editor header, 28px in the server list, catalog and import, 20px in a profile's MCP checklist. An imported server already in the library fades its tile to 50%, never its text.

### Server List

The left card of the Servers view. Header: "Servers" (title) with its count in regular secondary ink ("2/6" while a filter narrows it, read as "2 of 6" by a screen reader), then Add Server, Add from Catalog, Import from Your Agents and Paste JSON as icon buttons. The last three open their view in the detail card and, pressed again, close it; leaving a view any way puts focus back on its button.

**Filter.** Under the header's hairline, fixed while the rows scroll, a text field in the Catalog's search style (search icon inset, `role="searchbox"`, italic placeholder "Filter servers"), 6px from the list's edges so it lines up with the rows' washes. It shows only once the library holds more than five servers, since a handful reads at a glance and a field over three rows is clutter (typed words keep it up if deleting brings the library back under). It matches case-insensitively, every word of the query against the name and what the server runs (its command with its arguments, so an `npx` package or a container image, or its URL). Escape in the field clears it. A polite sr-only status counts the servers shown, said once typing has paused (400ms), not at each keystroke; the Catalog's count does the same. A query with no match leaves a well with "No servers match" in quiet italic and a plain Clear Filter button under it, stacked because the card is 232px wide at the minimum window; Clear Filter puts focus back in the field. The filter hides rows, never the editor: a server the filter hides stays open beside the list. It lasts as long as the window (the view stays mounted while Profiles shows) and is never saved. Importing servers clears it, and so does saving a server the filter would hide (a new one, or one renamed or edited out of it), so what just arrived or changed is in the list and takes focus. The field is the Catalog's search field (`SearchField` in `ui.tsx`, one component, one word-by-word match in `text.ts`), so Escape behaves the same in both.

**Rows** (7px): a 28px ServerMark, the name in mono small, and a caption line with the transport icon, its label, "· Deprecated" for SSE (in text, the transport's glyph and the caption's ink don't say it), and, once checked, "· N tools"; at the right, in a slot at least 26px wide, the dots (8px) of up to four profiles that load it, or, when more than four do, three dots and a "+N" in secondary caption counting everyone the row has no room for (the slot is there with no dots too, so the "…" never covers a name). The dots are decorative, and colour alone says neither who nor how many past three: who loads the server is the row's tooltip and accessible description ("Used by Personal, Scratch", on the whole row, since the "…" covers the dots on hover). Hover is a 5% ink wash; the selected row takes the accent tint, a 3px bar of accent ink at its leading edge (the one cue that holds 3:1 where the tint can't), and its name turns accent and semibold. The row's tooltip starts with the full name, since the name truncates, then "· Used by …"; assistive tech gets who uses it as the description (`aria-describedby` on screen-reader-only text), so the name isn't read twice. Right-clicking a row opens a native menu at the pointer (the ContextMenu key or Shift+F10 opens it under the focused row on macOS, as the "…" does): Duplicate… (a new server copied from the saved one, as the editor's Duplicate), Check Server (opens that server's editor and runs its check there, so the answer files in the Tools section, scrolled into view; the open server is checked as its form stands, edits included; one click is one check, never replayed when the editor opens again, and ignored while a check is already running), a separator, and Delete… (the editor's Delete… is the same path: one native confirmation naming the profiles that stop loading it, and a failure shows in the window's banner with Try Again, the one place both can reach). Duplicate and Check Server on another server ask before dropping the open editor's unsaved edits; Delete on another server leaves them alone, and Delete on the open server closes its editor with it, as the editor's own Delete… does. The menu has a keyboard door as a folder row does: an ellipsis icon button, "Actions for github" (`aria-haspopup="menu"`), at the row's right edge in the place of the dots, quiet until the row is hovered or the button focused and held in view, pressed (`aria-expanded`), while its menu is open; it opens under the button on macOS and at the pointer elsewhere. A right-click presses nothing: the row keeps its hover wash, and the "…" is pressed only when it opened the menu. Empty: "No servers yet" in quiet italic.

### Server Editor

The detail card for one server, fading in over 160ms. Header under a hairline: a 36px ServerMark, the name in mono title and its command or URL in mono caption ("Not set up yet" until it has one). Body, in order:

- **Used by:** the profile chips, then a caption naming what they do. First, because it's the part people change most.
- **Name:** a mono field with a caption on the allowed characters.
- **Connects with:** a small segmented control (Command, HTTP, SSE, WebSocket) with transport icons. SSE's segment carries a "deprecated" tooltip, and choosing it shows a caution row under the control (the MCP spec has deprecated it, Codex CLI doesn't load it, use HTTP if the server offers it) with no button, since an SSE endpoint's URL usually differs from its HTTP one and a one-click switch would quietly break the server. Choosing WebSocket shows a plain caption in caption-size secondary ink under the control, like the editor's other field notes (only Claude Code loads it), not a caution, since nothing is wrong. Either note is the control's description (`aria-describedby`). The wording is built from `transports.json` (`transportCaveat`), never from agent names in a component.
- **Command, Arguments, Environment** (one mono field per argument; name/value rows for variables) or **URL, Headers**, each list with remove buttons and an Add push button; values carry the Keychain lock.
- **Lock legend:** a caption under the label of the first list that has values, before its rows: "Click [lock icon] to keep a value in the Keychain instead of config.json". The lock's native tooltip comes up too slowly to explain it. With no secret store it reads "The lock is off. The keyring can't keep a value: " and the store's own reason, then "Values are saved in config.json."
- **Caution rows:** tucked under the field they're about: a well (8px) with a 20px warn StatusTile, one line in small secondary ink, and at most one push button. Under Arguments, for a `docker run` or `podman run` without `--init` (Add `--init`); under Arguments or the URL, for a value that looks like a credential but would be saved as plain text (an `--api-key=` argument, a connection string with a password, a key in the URL's query), naming where and how to move it; under Arguments, for an `npx` package without one exact version (Pin Version, which reads Looking Up… while npm answers). A pinned package gets no caution: a line in small secondary ink, "Pinned to 1.2.3" with the version in mono primary ink, and a plain Check for Update; once npm has answered, "1.4.0 is out." with an Update to 1.4.0 push button, or ", the newest release." with no button. Import rows carry the same credential line in caption with a 14px warn tile, and a transport line the same way: for SSE a 14px warn tile and "Deprecated in the MCP spec; Codex CLI doesn't load it.", for WebSocket the caption alone ("Only Claude Code loads it."). Catalog entries carry that line under their description when their transport has one (none does today). In the profile inspector's MCP checklist a checked server that an agent skips has a caption under its row ("Not loaded by Codex CLI."), and the line under the list then reads "…load these in this profile's folders, except where marked." One caution row sits at the top of the server editor instead, about the whole server: while the editor holds unsaved edits and config.json changed or dropped that server underneath it (the CLI, a hand edit), "config.json changed this server after you started editing. Saving replaces that change; Revert shows it." (or "config.json no longer has this server. Saving adds it back."), announced as a status.
- **Tools:** see below.

Footer on muted card: Delete… and Duplicate (a saved server only; it opens a new server with the same definition, secrets kept by name but empty), inline error, Revert (Cancel for a new server) and Save as the accent button. Revert and Save are disabled while nothing has changed. Leaving with unsaved edits asks first.

### Tools Section

How the server answered. A 28px status tile and a body-strong headline and, under it, the message, each a live region (`role="status"`, present before its text changes), so a check's answer is announced as the headline and the reason, and the tool list is never read out again: the tool count (ok), Needs a sign-in (warn), Didn't answer (problem), Not checked (neutral, for SSE and WebSocket), Can't check yet (problem, the form is incomplete), or Starting the server… (pending). The last good check's count shows with "from the last check" in small secondary ink until a new one runs. Then a Check Server (Check Again) push button. A message follows in small secondary ink; a failed server's last stderr lines sit in a well, mono caption, at most 120px tall. A disclosure ("Show all N tools" / "Hide tools", chevron rotating 90° over 150ms) opens the list; it starts open for eight tools or fewer and keeps the user's choice. The list is a well (8px) of rows at least 32px tall with hairlines between: the tool name in mono small, its description in caption, and at the right "off in" with the dots of the profiles that turn it off. Editing the form clears a fresh result.

### Catalog and Import

Shown in the server detail card, each with a header (title and a close button that takes focus on open, except in the Catalog, whose search does; Escape closes).

- **Catalog:** the header counts the entries shown. Under it, fixed while the list scrolls: a search field (search icon inset, italic placeholder) that takes focus on open, where Escape clears a search before it closes the view; then two small segmented filters, All · Hosted · Runs locally and All · No sign-in · Sign-in · Secret. The list sits on the sealed `well` (8px, hairline-ruled rows), never a card inside the detail card, sorted by label: a 28px ServerMark, the label at 500, then in caption where it runs (globe Hosted, the vendor runs it at a URL; laptop Runs locally, the agent starts it on this machine, even when it calls the vendor's cloud; a loopback URL counts as local) and what it needs (lock "Needs a secret", sign-in arrow "Sign in with /mcp" or "Signs in" for a vendor's own sign-in, open lock "No sign-in"), "In the library" when the same server is already there, a description in small secondary ink, and a chevron. No match: a well with italic "No servers match" and a plain Clear Filters button. Picking one opens the editor prefilled, its secret fields empty and masked, with the expected format as the placeholder.
- **Official MCP Registry** (`RegistryResults.tsx`): under the Catalog's own entries, in the same scroll, and also under its "No servers match" well. Nothing is sent until the user asks: with 3 or more characters typed, a plain button reads "Search the Official MCP Registry for “query”"; with fewer, a quiet italic line says how many it needs. Once asked, it searches again whenever typing pauses (400ms) until the Catalog closes. A caption heads the section: "Data from the Official MCP Registry. Entries are published by their authors and aren't reviewed by EnvRouter." (the registry's terms ask for the attribution and forbid implying affiliation, so no registry or MCP logo, and no "partner" or "official integration"). Loading is the pending mark and "Searching the Official MCP Registry…"; a failure is the backend's sentence in a well with a 14px problem StatusTile and a plain Try Again, and the curated list above stays as it is. Results sit on their own `well` list (a roving list of its own, labelled "Official MCP Registry servers"), rows built like the catalog's: a 28px ServerMark from the name after the namespace, the label (the entry's title, else that name) at 500, then in caption Hosted, or Runs locally with what runs it ("npm", "PyPI", "Container"), "Needs a secret" with the lock, "Needs values" for plain values to fill in, and "In the library"; the description; the registry name and version in mono caption, so the publisher's namespace is always visible; a "Fill in …" line naming plain values the editor won't prompt for; for a deprecated entry a 14px warn StatusTile and "Deprecated by its publisher" with its message as text; the transport line; a chevron. The registry search matches names only, so its no-match line says "No registry servers have “query” in their name". Under the list, in caption: "More servers match; add words to narrow it." when there's another page, and how many matched that EnvRouter can't add. The filters apply (Where it runs, and Secret); No sign-in and Sign-in hide the results with a line saying the registry doesn't say how its servers sign in. The header's count stays the curated count. A polite sr-only status announces the registry's count once it holds still (400ms). A pick opens the editor prefilled and pinned to the entry's version, its secrets empty and masked with the entry's hint as the placeholder.
- **Import:** a list on the `well`, like Catalog, of the servers the agents already define, one checkbox row each: the name in mono (with "`name` is taken" when it was renamed, `github-2`), its command or URL, "from" the file, and which values go to the Keychain. Ones already in the library fade their box and tile and read "In the library"; a value the library keeps in the secret store matches whatever the agent's file holds there, so a server imported once isn't offered again under a new name. Pasted servers have no "from" line. Footer on muted card: inline error, Cancel and "Import N Servers" as the accent button. Source files are never changed.
- **Paste JSON:** a server's config as a README or an agent's file writes it (`mcpServers`, VS Code's `servers`, a bare table, one unnamed server, comments allowed). A mono text area in the field style fills the body, its example in the italic placeholder, with a one-line caption on what it reads. The search-style rule applies: the area takes focus on open. Footer on muted card: inline error, Cancel and Continue as the accent button (⌘Return too). One server opens the editor prefilled, named from its host or package; several open the Import review titled "Import Pasted Servers", with a line naming any it left out. Either way, credential-looking values head for the Keychain and containers get `--init`.
- **Nothing selected:** a hero centred in the detail card, at most 420px wide, fading in over 160ms. An empty library starts from its illustration (112px; 64px under 520px tall), as first run does; with servers in the list, a 48px plug tile on `track`. Then a heading ("Add your first server" or "Add a server") and one small secondary line. Then the four ways as one list on the `well` (10px, hairlines between rows): a 28px button-surface icon tile (7px, push shadow), which lifts off the well in both themes, whose glyph turns primary on hover, the label at 500 (Add from Catalog…, Import from Your Agents…, Paste JSON…, Add by Hand…), a small secondary line on what it starts from, kept to one line at the minimum window, and a chevron. Rows wash with 4% ink on hover; focus draws inside the row. Under 520px tall the plug tile drops to 40px, the list's gap above it to 12px and each row's padding to 8px, so the four ways fit.

**The Both Sides Rule.** Which profiles load a server is editable from both ends: a profile's MCP checklist and tool filter in the inspector, and a server's Used by chips in the editor. Both write the same profile data; keep both doors, and keep the result visible on the cards (the footer's server links) and on the server rows (the profile dots).

### Status Tile

The shared status mark for the banner (32px) and the check result and Tools section (28px): an 8px-rounded tile washed with 14% of the status colour, holding a 1.8px stroke glyph whose shape states the result. Check is ok, bang is warn, cross is problem, dash is neutral (no profile owns the folder; a server not checked), and a dashed circle pulsing at 1.1s is pending. A new verdict stamps in (scale 1.35 to 1, 180ms). Under reduced motion the stamp is a fade, and the pending pulse holds still at 60% opacity. The badge variant is a solid disc of the status colour holding a white glyph in light and a `window-ground` glyph in dark, where the green is too pale for white (2.4px stroke, 62% of the disc), for a one-line status where a pale tile would wash out; the health line uses it at 16px. A done setup step's disc takes the same glyph colours. Under forced colours it takes a `CanvasText` border and glyph.

### Docket

The floating check result along the bottom of Profiles, one complete state at a time, never a log.

- **Idle:** a dashed drop zone (1.5px dashed, tertiary ink at 45%) with the drop icon and a one-line instruction in secondary ink.
- **Hovering a drag:** accent tint, accent text and a 1.5px accent ring: "Release to check" plus the path.
- **Result:** raised surface, rises in over 180ms: status tile, headline and folder path, then a note and `label value` pairs in mono, then the verdict's single action, Agent and Shell segmented controls, and Dismiss.
- **Copy:** from `src/lib/verdict.ts`. One terse headline ("Routed to Work", "Another claude comes first on PATH"), an optional plain sentence that says what to change, the values behind it (`sets`, `via`, `mcp`, `runs`, `instead of`, `defined in`), and at most one action labelled as a verb ("Turn On zsh", "Open ~/.zshrc", "Reinstall Shim", "Edit Work…", "New Profile…", "Check Again"). A profile's name in a label is truncated at 16rem and shown whole as the button's tooltip. "Edit Work…" and "New Profile…" open the inspector (the new one starts with the checked folder as its trigger); an agent that isn't installed gets Check Again and, as an `install` value in mono that can be selected and copied, the vendor's one-line installer from `agents.json`. A routed verdict has no action: when it works, it stays out of the way.

### Slip

The signature interaction of Profiles. A checked folder becomes a slip filed in the owning card (or Everywhere else): accent-tinted row with a 40% accent inset ring, a state mark (filled accent dot when routed, red cross on a problem) and the mono path. It animates from the drop point into its slot over 300ms on the settle curve, the card it will land in lights up with the drop-target outline before release, and then the status tile stamps.

### Profile Inspector

The only profile editor: a raised panel sliding in from the right (220ms), over a scrim that keeps the view visible. It's a modal dialog to assistive tech (`role="dialog"`, `aria-modal`), traps focus, and on close returns it to the pencil that opened it. Header: profile dot (12px), name, close. Body: Name field (32px, title size), Trigger folders as a card list with remove buttons that strike rows through (Undo) until saved, Add Folder…, then one mono path field per agent with its variable name and Choose…, then MCP servers. An agent a new terminal's PATH doesn't hold is still offered, and says so: "Not installed" (caption, quiet italic) ends its label row, and a caption under its field gives the vendor's install line in mono to copy. When the PATH couldn't be read nothing is marked.

**MCP checklist:** the library as a card list, one row per server: a hidden native checkbox labelled by the whole row, the drawn 14px box, a 20px ServerMark, the name in mono (primary ink when on, secondary when off) and its command or URL in mono caption, truncated. A caption under it names the agents that load them. With no servers, a quiet line points to Servers (⌘2). Under that caption a saved profile that has servers gets a push Reveal MCP Folder in Finder (Show MCP Folder in Files off macOS), 8px below it, which opens the folder the profile's MCP files are rendered into and is busy (looks disabled, keeps focus, ignores presses) until the answer; if it fails, the reason shows in small problem text right under the button (the path as a mono value) and scrolls into view: the footer's error would grow the footer over the button, which still has focus, and the banner is behind the scrim.

**Tool filter:** under each checked server, aligned past its checkbox. When the server has been checked, a disclosure ("7 of 9 tools on", or "All 9 tools") opens a nested checklist indented on a hairline like a carve-out: 28px rows with the drawn box, the tool name in mono caption (struck through and secondary when off) and its description; All On and All Off sit as plain buttons beside the disclosure. Without a checked tool list it reads a quiet "All tools", or how many are off. Footer on muted card: Delete… and Duplicate (a saved profile only; it opens a new profile named "‹name› copy" with the same agents, servers and turned-off tools but no folders, since a folder belongs to one profile), inline error, Cancel, and Save as the accent button. A profile card's context menu offers Duplicate Profile… too. Escape cancels.

**Folder contents:** under each agent's row, after its note, what its config folder holds, read only. One disclosure line, the tool filter's (chevron, caption, hairline down what opens), closed by default, counting the folder's own items ("Instructions, 3 skills, 2 commands"); trouble shows without opening it (the small warn badge, then "1 skipped"). An unset agent names its default folder ("2 skills in ~/.codex") and shows no line when that folder doesn't exist, unless a folder it shares with other profiles holds something ("1 skill shared by every profile"); a set folder that's missing or empty says so in plain text. Opened: kinds under small labels, each a list; a row is the name in mono caption (a command with its `/`), at most 60% of the row beside a description so both can be read, and its description cut to one line, with facts in words on their own lines below ("Linked from …", "From claude.ai", "No description, so Claude Code skips it"). Folders that aren't the agent's own get a label that says whose they are. A row that opens a file is a button with the checklist's row hover; one that can't is plain text. A list shows 8, then Show All. Nothing for the first 300ms of a read, then "Reading…"; a failed read says why in the line's place, and a file that won't open says why under the list. No badges, chips, cards or search field.

### Shells Popover

A raised panel hanging from the Shells control, right edges aligned, that opens with a 4px drop (140ms): one row per shell with its name, login-shell chip, startup files in mono, and a switch; an unavailable shell has no switch: its name steps down to secondary ink and "Not installed" (quiet italic) stands in for the startup files. Opening it, by pointer or keyboard, moves focus to its first control, as a native popover takes it; tabbing out past either end closes it, so focus never sits on a control the panel covers. Escape returns focus to the button that opened the popover. A hairline footer states what the app edits, or the error; the Shells popover's ends in two rows of push buttons, each 8px under the one above, since the three never fit one at the popover's width: Reveal config.json in Finder (Show config.json in Files off macOS) and Open ~/.envrouter on the left, then the help links, Documentation and Report an Issue, as plain accent-ink buttons (links, not actions) at the left and Uninstall EnvRouter… at the right. ⌘, (Ctrl+, off macOS) and the macOS app menu's Settings… open the popover from any view and move focus into it, as the button does; they never toggle it (the menu and the key can both arrive), they close the Editors popover, and they stand down wherever the Shells control does: while the profile inspector is open, as ⌘O and ⌘1 do, while an uninstall runs, and when there's no shell to show (no control, so no anchor for the popover). A reveal or a link that fails replaces the note with its reason, as a switch's failure does, with the path set as a mono value. The Editors popover behaves the same way. Its note adds, per agent shown and from the registry (`ide.note` in `agents.json`), what the switch does that the user wouldn't expect: for Claude Code, a tab that doesn't pick a permission mode starts in “default” rather than the configured one (anthropics/claude-code#99263).

### The Mark

The app icon and menu bar glyph, drawn by hand as SVG in `src-tauri/icons/` and rendered into every raster at its exact pixel size with a transparent background.

- **Regular cut** (`app-icon.svg`): 128 px and up: `128x128.png`, `256x256.png`, `icon.png` (512), and the 128 to 1024 px members of `icon.icns`.
- **Small cut** (`app-icon-small.svg`): 64 px and under: `32x32.png` and the 16, 32 and 64 px members of `icon.icns`, assembled through an `iconutil` iconset.
- **Menu bar glyph** (`tray.svg` to `tray.png`, 36 × 36): loaded by `tray.rs` with `icon_as_template(true)`. A solid black folder masked by the fork: the lit branch (stem, curve) and a 1.8-radius coin are cut fully through (mask #000, alpha 0); the idle branch is half cut (mask #808080, alpha 0.5) and has no coin. Branch strokes are 1.6 wide with round caps.
- **In the window:** the small cut, imported straight from `app-icon-small.svg`, at 22px before the app name in the titlebar, centred with the traffic lights. Nowhere else; the Welcome and the empty Servers detail use the illustrations below.
- **Provenance:** every top-level PNG carries a `impeccable:prompt` text chunk naming its SVG source and size.

**The Two Cuts Rule.** The mark is drawn twice on one grid. Sizes of 64 px and under use the small cut (thicker track, solid coins, no figures); 128 px and up use the regular cut. Never downscale the regular cut into a small slot.

### Illustrations

Two drawings in `src/assets/` open the mark up where the window has nothing else to show, imported as images at fixed sizes. Both are drawn on the mark's 1024 grid with its folder, track, pivot and coins copied from `app-icon.svg`, and without its plate, so they sit on a card or the ground in either theme.

- **Welcome** (`welcome.svg`, 136px): the folder, its track forking to two accounts with the right one lit, and a terminal window whose prompt is the lit route's blue: a command run there gets that account.
- **Empty library** (`servers-library.svg`, 112px): the folder, its track forking three ways (all lit) to three servers drawn as app-icon tiles holding Lucide's plug, terminal and globe in white.
- **Off the plate:** shadows are navy-tinted and lighter than the icon's (`#101830` at 24% for the drop, 28% for contact), since the icon's black ones are drawn for its dark plate. The near-white pivot takes a 6-unit ring of the lit route so it holds on a white card. The idle branch and coin take the small cut's lighter greys (#56627f; #5e6a87 to #4e5a76) so they read on the dark ground. Tiles and the terminal are a navy gradient (#2a3754 to #141c2e) with a 3-unit #9fb6ff rim at 30%, which separates them from a dark card; the terminal's window dots are a neutral grey, never red, amber and green, which would read as status.
- They never theme: one drawing serves light and dark, like the mark.

**The Alpha-Only Rule.** The menu bar glyph is a template image: macOS reads only its alpha and paints it for the menu bar's appearance. Every inner shape is a mask cutout, full for the lit route and half for the idle one; colour inside the glyph means nothing.

**The Rendered-From-Source Rule.** Rasters are outputs of the SVGs, rendered one size at a time. They are never edited by hand and never regenerated from a single source.

## Do's and Don'ts

### Do:

- **Do** keep exactly one accent button per window state: on Profiles, the banner action, then the check result's action, then Check Folder…; on Servers, the detail footer's Save or Import; every other action is a push or plain button.
- **Do** pair every status with a shape as well as a colour: check (ok), bang (warn), cross (problem), dash (neutral), dashed ring (pending).
- **Do** give each profile an id-keyed colour from the eight profile hues, shifting it only when two profiles on screen clash, and wash its card header with it (7% light, 12% dark).
- **Do** keep server brand colour inside its ServerMark tile, and give an unbranded server its monogram on the track colour.
- **Do** set paths, names, variables and values in mono and keep them selectable, error text too; everything else stays system sans and unselectable.
- **Do** draw the titlebar's controls as 34px toolbar capsules, keep form buttons at 26px and fields at 28px, and give a hero's one action the 28px large capsule.
- **Do** show working routing as the quiet 20px line on the ground; a card is for a state that needs attention.
- **Do** edit profiles in the right-side inspector, with the view visible behind it and the edited card outlined.
- **Do** edit servers in the Servers view's detail card beside the list, and open Catalog and Import in that same card.
- **Do** keep server assignment editable from both the profile inspector and the server's Used by chips.
- **Do** make a server name in a card footer a link to its editor.
- **Do** mark card selection and drop targets with a 2px accent outline at 2px offset (plus the tint for a drop target); select rows inside a card with the accent tint.
- **Do** use the solid 2px accent focus ring at 2px offset, and draw it around a row whose hidden native control has focus.
- **Do** stroke text fields with `field-edge` so they hold 3:1.
- **Do** put sunken read-only content (a sealed secret, a tool list, a server log) in a well, not on another card.
- **Do** keep cards and raised surfaces opaque; only the ground and titlebar band let vibrancy through.
- **Do** take icons from `src/components/icons.tsx` (Lucide at a true 1.5px stroke, agent marks from Simple Icons), and add a new one there rather than drawing it inline.
- **Do** show the idle docket as a dashed drop zone, and the result as a single raised card.
- **Do** keep motion on the settle curve (`cubic-bezier(0.16, 1, 0.3, 1)`) between 140 and 300ms. Under reduced motion keep the fades and drop the movement: the slide, drop, rise and stamp keyframes become fades, transitions skip transforms (a switch's knob and a chevron jump), scrolling is instant, and pending marks hold still.
- **Do** keep every edge and state visible under forced colours (`forced-colors: active`), where shadows and tints drop out: cards and raised surfaces get a 1px `CanvasText` outline, buttons and fields a `ButtonText` border, and a control whose state is a fill (a switch, the selected segment or the view switch's thumb, a checked box, an on shell's dot, the current setup step, a Used by chip that's on) takes `Highlight` with `forced-color-adjust: none`. A Used by chip keeps a `ButtonText` border on or off, since its ring and fill drop out. A profile dot keeps its own colour (`forced-color-adjust: none`) in a `CanvasText` ring, so which profile survives. The selected server row, whose tint drops out, takes a 2px `Highlight` outline drawn inside it, and its bar takes `Highlight`.
- **Do** verify both views in both themes and a non-blue system accent at 900 × 620 and 680 × 460, and check vibrancy in the real app window.
- **Do** render each icon raster from its SVG at its exact pixel size: the small cut for 64 px and under, the regular cut for 128 px and up, and `tray.svg` at 36 px.
- **Do** make every inner shape of the menu bar glyph a mask cutout: full for the lit branch and its coin, half (alpha 0.5) for the idle branch.
- **Do** check the mark at 16 and 32 px and the glyph in a light and a dark menu bar after any change.

### Don't:

- **Don't** use red, amber or green for a profile colour; those belong to status.
- **Don't** let a server's brand colour leave its tile as a dot, wash, text colour or outline.
- **Don't** signal status with colour alone.
- **Don't** use mono for labels, headings or prose.
- **Don't** edit a profile inline in the grid; the user rejected it because the editor got hidden.
- **Don't** bring back the MCP Servers… button or a slide-over library that drills down a level at a time; servers live in their own view.
- **Don't** turn the window into a sidebar app; Profiles keeps the whole map on screen.
- **Don't** use a box-shadow ring for card selection or drop target; the card's own shadow overrides it.
- **Don't** use a translucent focus ring or a `rule`-coloured field stroke; both fall under 3:1.
- **Don't** make cards or raised surfaces translucent.
- **Don't** use Unicode glyphs (✓, ✗, ⚠, →) as icons. ⌘ shortcut notation in a `kbd` is text, not an icon, and is fine.
- **Don't** use `ink-tertiary` for any text that must be read.
- **Don't** put a second accent-filled button on screen.
- **Don't** return to the flat, hairline-ruled sheet or to a System Settings sidebar-and-switches layout; surfaces must stay visibly layered.
- **Don't** set `heading` or `display` type on a working surface; they're for the welcome and an empty detail only.
- **Don't** add help paragraphs; a verdict is one headline, one note, its values and one action.
- **Don't** run `tauri icon`: it rebuilds every size from one source, losing the small cut and the provenance, and recreates the Windows tiles.
- **Don't** draw the menu bar glyph's cutouts with white fills; a template reads only alpha, so white paint renders as solid.
- **Don't** recolour the mark per profile, per system accent or per theme, or use the profile palette as a set in it.
- **Don't** make the mark a terminal prompt, a config gear or a generic folder with a badge.
- **Don't** size `tray.svg`'s viewBox with padding around the glyph; tray-icon scales the whole image to 18 pt, so padding shrinks the folder.

### Known drift (not intent)

- The New Profile card's creating state, the hovering docket, and the whole-window drag ring use inset or outer box-shadow rings rather than outlines. They don't sit under a card shadow, so they render, but they predate The Outline Selection Rule.
- The inspector's Name field overrides the field height and size with `!important` (32px, title size); it's a one-off, not a second field size.
