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
        val pixel = theme.pixelFont
        val text = textFamily(fonts, pixel) ?: base
        val display = fonts.family(FontSlot.Display) ?: text
        val mono = fonts.family(FontSlot.Mono) ?: FontFamily.Monospace
        if (text === base && display === base && mono === FontFamily.Monospace) return theme
        return theme.copy(typography = UITypography(text, typography(theme.typography, text, display, mono), pixel))
            .withControlTrackColor(theme.controlTrackColor)
            .withLightModeOf(theme)
    }

    fun typography(source: PolyTypography, text: FontFamily, display: FontFamily, mono: FontFamily): PolyTypography = PolyTypography(
        title = source.title.copy(fontFamily = display),
        heading = source.heading.copy(fontFamily = display),
        body = source.body.copy(fontFamily = text),
        label = source.label.copy(fontFamily = text),
        small = source.small.copy(fontFamily = text),
        caption = source.caption.copy(fontFamily = text),
        eyebrow = source.eyebrow.copy(fontFamily = text),
        mono = source.mono.copy(fontFamily = mono),
        titleSmall = source.titleSmall.copy(fontFamily = display),
        titleLarge = source.titleLarge.copy(fontFamily = display),
        display = source.display.copy(fontFamily = display),
        bodyMedium = source.bodyMedium.copy(fontFamily = text),
        smallMedium = source.smallMedium.copy(fontFamily = text),
        headingMedium = source.headingMedium.copy(fontFamily = display),
        captionMedium = source.captionMedium.copy(fontFamily = text),
        titleMedium = source.titleMedium.copy(fontFamily = display),
        labelRegular = source.labelRegular.copy(fontFamily = text),
    )
}
