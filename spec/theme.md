# Theme format

This is the theme format of the Polyfrost design system. Its Kotlin, Rust and TypeScript code reads, checks and shares themes in it. OneConfig still saves its themes as `OC1.` codes. Those codes import into this format (see Share codes), but there is no way back yet, so OneConfig can't open a theme made in this format. The website uses only the built-in themes, stored in the same format.

## Goals

- Users can change every color, the corners, the glass amount and the fonts.
- A theme can be small. Five colors are enough; everything else is worked out from them.
- Kotlin, Rust and TypeScript resolve a theme to the same values, checked by shared test cases.
- A theme with unreadable text still loads, with a warning. The high contrast setting always gives readable text.
- Themes can be shared as a text code of up to 4096 characters.

## Theme file

A theme is a JSON file, `<id>.theme.json`. A theme with its own fonts is a folder or a `.polytheme` zip holding `theme.json` and a `fonts/` folder.

```json
{
    "$schema": "https://raw.githubusercontent.com/Polyfrost/polyfrost-design-system/main/spec/theme.schema.json",
    "format": 1,
    "id": "midnight",
    "name": "Midnight",
    "author": "Deftu",
    "style": "polyfrost",
    "mode": "dark",
    "seeds": {
        "background": "#0E1116",
        "surface": "#171B22",
        "text": "#E6E9EF",
        "accent": "#4C8DFF"
    },
    "tokens": {
        "border.subtle": "#FFFFFF14"
    },
    "shape": { "radius-scale": 0.5 },
    "glass": 60,
    "fonts": {
        "sans": { "family": "Inter", "files": ["fonts/Inter.ttf"] },
        "mono": { "family": "JetBrains Mono" }
    },
    "apps": {
        "oneclient": { "pixel-icons": false }
    }
}
```

| Field | Required | Meaning |
|---|---|---|
| `format` | yes | Format version. This document is version 1. |
| `id` | yes | Lowercase letters, digits and `-`. Unique per user. Built-in ids are reserved. |
| `name` | yes | Shown in pickers. |
| `author` | no | Shown in pickers and share previews. |
| `style` | yes | `polyfrost`, `polyglass` or `pixel`. Picks the built-in theme the custom one starts from, and the effects that come with it (glass blur, square corners, pixel ring). |
| `mode` | yes | `dark` or `light`. With `style`, picks one of the six built-in base themes. |
| `seeds` | no | A few colors that the rest are worked out from. See below. |
| `tokens` | no | Direct values for any of the 42 semantic color tokens (`bg.page`, `status.danger.text` and so on). Applied after seeds, so they always win. |
| `shape.radius-scale` | no | 0 to 1.5. Replaces the style's radius scale (1 for `polyfrost` and `polyglass`, 0 for `pixel`), which multiplies every radius token. OneConfig's Rounded, Soft and Square presets are 1, 0.5 and 0. |
| `glass` | no | 0 to 100, `polyglass` only; left out, it counts as 100. How see-through the glass surfaces are. It scales the transparency of every `bg.*` token whose alpha is below 1: an alpha byte `A` becomes `round(255 - (255 - A) * glass / 100)`, halves rounded up. 100 keeps the built-in look, lower values are more solid, and 0 makes those tokens opaque and turns the glass effects off. Opaque tokens stay as they are. Other styles ignore it. |
| `fonts` | no | Font slots. See Fonts. |
| `apps` | no | Settings only one app understands. Other apps keep them when they save the file. |

Colors are `#RRGGBB` or `#RRGGBBAA`.

## How a theme is resolved

Every app does the same steps in the same order:

1. Start from the built-in theme for `style` and `mode`.
2. Apply the seeds through the rules below. On PolyGlass, seeded backgrounds then get their alpha (see Seeds).
3. Apply `tokens`.
4. Apply `shape`, `glass` and fonts. Glass scales the `bg.*` tokens left by steps 2 and 3. With high contrast on, glass counts as 0 here, so those tokens come out opaque before the high contrast step runs. The styles, the token list and the 100 reference are in the `glass` section of the rules data. An alpha byte of 255 is written as `#RRGGBB`.
5. If high contrast is on, apply the high contrast step.
6. Check contrast and report problems.

The seed rules only run for custom themes. Built-in themes, PolyGlass included, are used as they are.

The rules live in the design system as data. The generator writes test cases (seed sets and their expected tokens) that the Kotlin and Rust tests load, so all three implementations must agree to the hex digit.

## Seeds

All mixing happens in OKLCH. `mix(a, b, t)` moves `t` of the way from `a` to `b`. "Readable on X" means the color is lightened or darkened in OKLCH lightness only, keeping its hue, until it reaches the contrast target against X. It first tries the direction that suits the first background it fails on, then the other one. If neither works, it falls back to the base theme's value.

| Seed | Sets |
|---|---|
| `background` | `bg.page`; `bg.well` = mix toward black (dark) or white (light) by 4% |
| `surface` | `bg.surface`; `bg.chrome` = mix(background, surface, 0.25); `bg.control` = mix(surface, text, 0.06); `bg.overlay` = mix(surface, text, 0.03) |
| `text` | `text.primary`; `text.secondary` = mix(text, background, 0.35) unless set; `text.disabled` = mix(text, background, 0.6); `state.hover` and `state.pressed` = text flattened over the background, at the base theme's alpha values, so a see-through text seed doesn't change them. `state.fill-*` keep the base theme's values, since they darken colored fills. |
| `text-secondary` | `text.secondary` |
| `border` | `border.subtle`; `border.control` = mix(border, text, 0.3), made readable at 3:1 on every background controls sit on |
| `accent` | `accent.solid`, `border.selected`; `accent.on-solid` = black or white, whichever reads better on the fill at rest, hovered and pressed; `accent.ring` = accent readable on `bg.page` at 3:1, except in the `pixel` style, which keeps its white or black ring; `text.link` = accent readable at 4.5:1 on every background text can sit on |
| `danger`, `success`, `warning`, `info` | that status group: `solid` = seed; `on-solid` = black or white, picked the same way as the accent's; `text` = seed readable at 4.5:1 on every background text can sit on and on its own `subtle` fill; `subtle` = seed at 16% over `bg.surface`; `border` = seed at 40% |

When neither black nor white reaches 4.5:1 on an accent or status fill in all three states, the fill's lightness moves away from the better label until it does.

On PolyGlass, the `background` and `surface` seeds count as opaque in every formula, whether they are set or left out, so their alpha never leaks into text, border or status colors. Contrast is measured against a background's color, not its alpha. After the seed rules, each background a seed sets gets one alpha byte: `background` sets `bg.page` and `bg.well`, `surface` sets `bg.surface`, `bg.chrome`, `bg.control` and `bg.overlay`. A seed written as `#RRGGBB` gives each of them the base theme's alpha byte for that token. A seed written as `#RRGGBBAA` gives all of them its own alpha, so `#RRGGBBFF` stays opaque. This runs before `tokens`, and `glass` then scales the result. The lists are the `glass.baseAlpha` section of the rules data. Other styles keep seeds as written.

Seeds left out keep the base theme's values. If `background` or `surface` is seeded, the text, link and border tokens that came from the base theme still go through the same "readable on" step as seeded ones, so they stay readable on the new backgrounds. `scrim` and the shadow tokens always come from the base theme.

## Contrast

Custom themes get the same contrast checks as the built-in ones. A see-through fill is measured over every background it can sit on, and the worst result counts. A custom theme that fails still loads. The theme picker lists the failing pairs, and the editor can offer "Fix contrast", which runs the "readable on" step on each failing text color.

## High contrast

When the user turns on high contrast, or the OS asks for it:

- Built-in themes switch to their `-hc` variant.
- The app derives high contrast colors for a custom theme, then applies the theme's own `high-contrast` object on top if it has one. That object has the same shape as `tokens`.
- The derivation: `text.primary` is pushed to 7:1 on every background. If no color can get there, it falls back to the base theme's value, and each background it doesn't reach 7:1 on is lightened or darkened until it does. Then the other text colors are pushed to 7:1 and borders to 3:1 on the final backgrounds, translucent ones first flattened over the surface they sit on. If status text can't reach 7:1 on both its `subtle` fill and every background, it still reaches 7:1 on every background. Accent and status fills are darkened, or lightened under dark labels, until their `on-solid` label reaches 7:1 at rest, hovered and pressed. If no fill gets that label there, the fill moves for black or white text instead, and the label is lightened or darkened until it reads on all three. `text.disabled` becomes `text.primary` at the base theme's disabled alpha. The focus ring uses `focus.ring-high-contrast`, and glass is turned off, so the translucent `bg.*` tokens are opaque.

A user-picked accent is ignored on built-in themes. A custom theme keeps its accent if it reaches 3:1 against `bg.page`.

## Share codes

A share code is `PT1.` followed by the theme JSON, minified, deflated and encoded as base64url without padding. It holds font family names but never font files. Codes over 4096 characters are rejected, and so is theme JSON over 65536 bytes. Apps refuse to make a code for such a theme, since no app would open it.

OneConfig's `OC1.` codes import too. They convert to `style` (`POLYFROSTED` to `polyfrost`, `POLYGLASS` to `polyglass`, `MINECRAFT` to `pixel`), `mode`, the color seeds (with the accent when the code has one), `shape.radius-scale` from the corners preset, and `glass`.

The OC1 `font` (`poppins` or `minecraft`) only matters when it isn't the base's own font, which is Minecraft for `MINECRAFT` and Poppins for the others. Then the import sets the style's text slot to that font's family: `fonts.sans` for `polyfrost` and `polyglass`, `fonts.pixel` for `pixel`. A missing or unknown font counts as the base's own font, as it does in OneConfig. The mapping is in the `oc1.font` section of the rules data.

Newer OneConfig codes also hold a `fonts` object, keyed by slot name (`sans`, `display`, `mono` or `pixel`). Each entry has a `family` and an optional `size-adjust`. The import uses the same entries OneConfig uses:

- `display` and `mono` go into the same slots.
- The text entry depends on the OC1 `font`, not the base: `pixel` when the font is `minecraft`, `sans` otherwise. It goes into the style's text slot (`fonts.sans` for `polyfrost` and `polyglass`, `fonts.pixel` for `pixel`) and wins over the legacy `font` there. The other one of `sans` and `pixel` is ignored, as it is in OneConfig.

Entries are cleaned the way OneConfig cleans them. The import skips unknown slots, entries that aren't objects, and families that are blank. It removes control characters from a family, trims it and cuts it to 64 characters. It clamps `size-adjust` to 0.75 to 1.25 and leaves out one that isn't a number. These limits and slot mappings are in the `oc1.fonts` section of the rules data.

## Fonts

### Slots

| Slot | Used for | Built-in |
|---|---|---|
| `sans` | All UI text | Poppins |
| `display` | Large headings | Same as `sans` |
| `mono` | Logs, code, IDs | JetBrains Mono |
| `pixel` | The `pixel` style | Minecraft (see Licensing) |

Each slot is:

```json
{ "family": "Inter", "files": ["fonts/Inter.ttf"], "fallback": ["Noto Sans"], "size-adjust": 1.0 }
```

- `family`: the name to use.
- `files`: font files relative to the theme folder. Optional; without it the app looks for the family in its fonts folder, then in the system fonts.
- `fallback`: tried in order for missing glyphs, before the built-in font.
- `size-adjust`: 0.75 to 1.25. Scales the font so its x-height matches the built-in one, so a font that runs large or small doesn't break layouts.
- `pixel-size`: for pixel fonts, the design size in pixels. The font only renders at whole multiples of it.

### Fonts without a theme

Users can also pick fonts without making a theme. Each app gets a fonts folder (OneClient: `<data>/fonts`; OneConfig: `config/OneConfig/fonts`) and a font picker per slot in its appearance settings. A picked font wins over the theme's font for that slot.

### Rules every app follows

- TTF and OTF only, including variable fonts. Weights come from the files present, or the weight axis of a variable font.
- Files over 10 MB are refused. Each file is parsed before use; a file that fails is skipped and the next fallback is used.
- A missing family never fails the theme. The slot falls back to `fallback`, then the built-in font.
- OneConfig fonts only change the OneConfig UI, never Minecraft's own text.

### Licensing

- The design system ships Poppins and JetBrains Mono (both SIL OFL 1.1) and the Minecraft font, each in `fonts/<Family>/` with its license file where one exists.
- Users are responsible for the fonts they add.
