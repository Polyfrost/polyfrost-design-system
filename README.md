# Polyfrost design system

Design tokens for OneConfig, the OneClient launcher, the store and the website. The token files are in [DTCG](https://www.designtokens.org/) format, and a Node script turns them into CSS, JSON and Kotlin.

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

## CSS

Dark is the default. When `<html>` has no theme set, the page follows the system's light or dark setting. Set these on `<html>` to pick a theme:

- `class="light"` or `data-theme="light"` for the light scheme.
- `data-style="glass"` or `data-style="pixel"` for the other styles.
- `data-contrast="high"` for high contrast.

High contrast also turns on when the browser reports `prefers-contrast: more`. Set `data-contrast="normal"` to turn that off.

## Kotlin

```kotlin
val theme = Themes.of(Scheme.Dark, Style.Flat, Contrast.Normal)
val page = theme.bgPage
val gap = Space.S8
val menuIn = Durations.MODERATE
```

Colors are ARGB `Int`s and sizes are dp `Float`s. Values are `@JvmField` fields, so your code reads them at runtime and picks up new values without a rebuild.

Every build runs `checkKotlinAbi`, which fails when the public API changes. If you meant to change it, run `./gradlew updateKotlinAbi` and commit the new file in `api/`.

## License

The code is under LGPL-3.0-or-later with the Additional Terms Applicable to OneConfig. See [LICENSE](LICENSE).

That license doesn't cover the Polyfrost, OneConfig and OneClient names, logos and wordmarks. See [BRAND.md](BRAND.md).
