@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.fonts

import androidx.compose.ui.text.font.FontFamily
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.themes.UITheme
import org.polyfrost.design.ui.internal.themes.UITypography
import org.polyfrost.design.ui.theme.FontSlot
import org.polyfrost.design.ui.theme.LoadedFonts
import org.polyfrost.design.ui.theme.PolyThemeData
import org.polyfrost.design.ui.theme.PolyTypography
import org.polyfrost.design.ui.theme.ThemeStyle

internal object FontTheming {
    fun textFamily(fonts: LoadedFonts, style: ThemeStyle): FontFamily? = textFamily(fonts, style == ThemeStyle.Pixel)

    private fun textFamily(fonts: LoadedFonts, pixel: Boolean): FontFamily? =
        fonts.family(if (pixel) FontSlot.Pixel else FontSlot.Sans)

    fun apply(theme: PolyThemeData, fonts: LoadedFonts): PolyThemeData {
        if (theme !is UITheme || fonts.slots.isEmpty()) return theme
        val base = theme.typography.family
        val text = textFamily(fonts, theme.pixelFont) ?: base
        val display = fonts.family(FontSlot.Display) ?: text
        val mono = fonts.family(FontSlot.Mono) ?: FontFamily.Monospace
        if (text == base && display == base && mono == FontFamily.Monospace) return theme
        return theme.copy(typography = UITypography(text, typography(text, display, mono)))
            .withControlTrackColor(theme.controlTrackColor)
            .withLightMode(theme.isLight)
    }

    fun typography(text: FontFamily, display: FontFamily, mono: FontFamily): PolyTypography {
        val plain = PolyTypography(text)
        return PolyTypography(
            title = plain.title.copy(fontFamily = display),
            heading = plain.heading,
            body = plain.body,
            label = plain.label,
            small = plain.small,
            caption = plain.caption,
            eyebrow = plain.eyebrow,
            mono = plain.mono.copy(fontFamily = mono),
        )
    }
}
