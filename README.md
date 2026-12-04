# Polyfrost design system

Design tokens, themes, fonts and shared UI rules for OneConfig, the OneClient launcher, the store and the website. The token files are in [DTCG](https://www.designtokens.org/) format, and a Node script turns them into CSS, JSON, Kotlin and Rust.

## Themes

There are 12 themes. Each one is a scheme, dark or light, plus a style, at normal or high contrast. Only the two schemes are written by hand. The generator works out the rest.

The three styles:

- Polyfrosted is flat.
- PolyGlass is translucent glass.
- Pixel looks like Minecraft, with square corners, no shadows, the Minecraft font and a white or black focus ring.

High contrast raises text to 7:1 on every background, and controls and focus rings to 3:1. The generator moves each color's lightness in OKLCH and keeps its hue. If you change a background in a scheme, the high-contrast colors update on the next build.

## Building

You need Node 22.18 or newer. The Kotlin jar also needs JDK 21.

```sh
npm run build      # contrast checks, then dist/ and the Kotlin sources
npm run check      # contrast checks only
cd jvm && ./gradlew build
```

The build fails if an opaque theme fails a contrast check. PolyGlass themes are see-through, so the generator tests them over pure black and pure white with PolyGlass's minimum opacities applied. It prints their failures and keeps going.

The build writes these files to `dist/`:

- `css/tokens.css` has every token as a CSS custom property starting with `--pf-`.
- `json/tokens.json` has every token and every theme with all aliases resolved.
- `dtcg/` has a copy of the token files, and each generated theme in `dtcg/resolved/`.
- `css/typography.css` has one class per type role, from `pf-type-caption` to `pf-type-hero`.
- `tailwind/theme.css` maps the tokens into Tailwind v4.
- `uno/preset.js` is a UnoCSS preset.
- `launcher/` has the OneClient launcher's theme files.
- `docs/index.html` shows every token and contrast check for each theme. It works offline.
- `spec/interaction.json` is the interaction spec with every token reference filled in.
- `spec/theme.schema.json` and `spec/theme-rules.json` are the custom theme schema and seed rules.
- `spec/theme-cases.json` has sample themes and the exact colors they resolve to. The Kotlin and Rust tests load it to check they match.

## Interaction spec

`spec/interaction.json` describes how controls behave on every platform: each component's accessibility role, the states it reports, the keys and controller buttons it responds to, when the focus ring shows, and what reduced motion and high contrast change. The Compose kit, the Freya crate and the web styles all follow it, and the Rust tests check the crate against it.

Controller buttons are named by position (South, East, West, North), so one mapping works for Xbox, PlayStation, Nintendo and Steam Deck controllers. Each family has its own button labels, such as Cross and Circle for DualSense and DualShock 4.

## Custom themes

A custom theme is a JSON file, `<id>.theme.json`, that changes the colors, corners, glass and fonts of any Polyfrost app. [spec/theme.md](spec/theme.md) has the full format. `spec/theme.schema.json` checks a file. The generator rewrites the schema from the token files, and `npm run check` fails if the committed copy is out of date.

A theme names a `style` (`polyfrost`, `polyglass` or `pixel`) and a `mode` (`dark` or `light`). Every app resolves it in the same order:

1. Start from the built-in theme for that style and mode.
2. Work out colors from the `seeds`, such as `background`, `text` and `accent`.
3. Apply `tokens`, which set any of the semantic colors directly.
4. Apply the radius scale, glass and fonts. On PolyGlass, glass below 100 makes the see-through backgrounds more solid, and 0 makes them opaque.
5. With high contrast on, use the theme's `high-contrast` colors or derive them.
6. Check contrast and report failing pairs. A failing theme still loads.

The seed rules live in `spec/theme-rules.json` as data, so Kotlin and Rust read the same rules as the TypeScript resolver. Built-in themes never go through them.

A share code is `PT1.` followed by the theme as minified JSON, zlib-deflated and base64url-encoded. Font files are left out and codes over 4096 characters are refused. OneConfig's older `OC1.` codes still import.

The TypeScript resolver is in `scripts/lib/theme.ts` and isn't part of the package. The website only uses the built-in themes.

## CSS

Dark is the default. When `<html>` has no theme set, the page follows the system's light or dark setting. Set these on `<html>` to pick a theme:

- `class="light"` or `data-theme="light"` for the light scheme.
- `data-style="glass"` or `data-style="pixel"` for the other styles.
- `data-contrast="high"` for high contrast.

High contrast also turns on when the browser reports `prefers-contrast: more`. Set `data-contrast="normal"` to turn that off.

With Tailwind v4, import the tokens before the theme file:

```css
@import "tailwindcss";
@import "@polyfrost/design-system/tokens.css";
@import "@polyfrost/design-system/tailwind.css";
```

Then use classes like `bg-page`, `bg-control`, `text-primary`, `border-control`, `ring-accent`, `text-danger`, `rounded-lg`, `text-body` and `light:bg-surface`. Each color group has its own namespace, so `bg-control` and `border-control` are different colors, and Tailwind's default palette still works.

Type classes like `text-body` set size, line height and weight, not the font. Add `font-ui` to your app's root element so text uses the theme's font, including the pixel font under the pixel style. The package doesn't ship font files, so load Poppins and the Minecraft font yourself, for example with `@font-face`. Without them the browser uses the fallback fonts.

With UnoCSS, add `presetPolyfrost()` from `@polyfrost/design-system/uno` after `presetUno()`, and import `tokens.css` in your app. The class names are the same. In UnoCSS, `ring-accent` uses the border colors.

The `light:` and `dark:` variants pick the same scheme as `tokens.css`. A `light` or `dark` class or a `data-theme` attribute wins. Without one, they follow the system setting.

## Kotlin

```kotlin
val theme = Themes.of(Scheme.Dark, Style.Flat, Contrast.Normal)
val page = theme.bgPage
val gap = Space.S8
val menuIn = Durations.MODERATE
```

Colors are ARGB `Int`s and sizes are dp `Float`s. Values are `@JvmField` fields, so your code reads them at runtime and picks up new values without a rebuild.

`org.polyfrost.design:design-ui` is the Compose UI kit that OneConfig uses. It runs on PolyCompose. `UiTheme.of(Scheme.Dark, Style.Flat, Contrast.Normal)` builds a kit theme from the tokens.

Every build runs `checkKotlinAbi`, which fails when the public API changes. If you meant to change it, run `./gradlew updateKotlinAbi` and commit the new file in `api/`.

## Rust

The crate in `rust/` has every theme and token as constants. Add it by git tag:

```toml
polyfrost-design = { git = "https://github.com/Polyfrost/polyfrost-design-system", tag = "v0.1.0", features = ["serde", "freya-0_5"] }
```

```rust
let theme = Theme::of(Scheme::Dark, Style::Flat, Contrast::Normal);
let page = theme.colors.bg_page;
```

The `serde` feature reads and writes the launcher's theme files as a `Palette`. The `freya-0_5` feature adds `colors_sheet` and `freya_theme`. Freya needs its runtime for `freya_theme`, so call it inside a component, for example in `use_init_theme`. To get a Freya color, use `Color::from(c.argb())`.

The `serde` feature also adds the `theme` module, which reads, checks and resolves custom themes. `ThemeFile::from_json(text)?.resolve(high_contrast)` returns the colors, radius scale, glass, ring width, fonts and any failing contrast pairs. The `share-codes` feature adds `PT1.` share codes and `OC1.` import.

The crate also has the shared interaction rules. It has accessibility roles and states, `describe` for screen reader text, the focus ring size, `Prefs` and `Motion` for reduced motion, an `Announcer` for screen reader announcements, and controller button labels and family detection. `spatial::next` picks the next element to focus when the D-pad or stick moves, the same way OneConfig does.

With `freya-0_5`, `a11y(label, role, state)` sets an element's accessibility info and `focus_ring` draws the ring only for keyboard and controller focus. The `os-prefs` feature reads the system's reduced motion, contrast and transparency settings.

The `controller` module handles gamepad navigation. `controller::input` turns raw pad input into navigation events, with the stick deadzone, the trigger threshold and repeat while a direction is held. `controller::nav` picks the next element to focus, keeps focus inside the topmost dialog or menu, remembers where you came from so you can go back, and works out how far to scroll a clipped element into view. `controller::sony` reads DualShock 4 and DualSense HID reports. None of these need a feature.

The `gilrs` feature adds `InputThread`, which reads every connected pad through gilrs on a background thread. On Linux, gilrs needs `libudev-dev` and `pkg-config`. The `hid` feature adds a HID reader for Sony pads on Windows, because Windows.Gaming.Input doesn't list a DualSense connected over Bluetooth. We confirmed that on real hardware with Steam closed. On other platforms, `hid` compiles to nothing.

With `freya-0_5`, `freya::controller` has the Freya side. `ControllerPlugin` collects focus targets from the accessibility tree, and `ControllerDriver` (which also needs `gilrs`) turns pad input into focus moves, key presses and scrolling. `FallbackRing` draws a ring around a focused element that doesn't draw its own, and `ButtonPrompt` shows the right button label for the connected pad. Anything that uses `focus_ring` is marked as drawing its own ring, so it never gets a second one. To use it, pass `ControllerPlugin` to `with_plugin` and mount `ControllerDriver` and `FallbackRing` once near the root.

Only two things have been tested on a real pad: the DualSense's simple Bluetooth report (`0x01`) and the full navigation flow on Windows. The other report layouts use the offsets from SDL and the Linux kernel driver.

The files in `rust/src/generated` are committed, because git dependencies can't run the generator. CI fails if they're out of date.

## Fonts

`fonts/` holds the fonts the themes use: Poppins for UI text, JetBrains Mono for code and logs, and the Minecraft font for the pixel style. Each font's folder has its license file where it has one.

## License

The code is under LGPL-3.0-or-later with the Additional Terms Applicable to OneConfig. See [LICENSE](LICENSE).

That license doesn't cover the Polyfrost, OneConfig and OneClient names, logos and wordmarks. See [BRAND.md](BRAND.md).
