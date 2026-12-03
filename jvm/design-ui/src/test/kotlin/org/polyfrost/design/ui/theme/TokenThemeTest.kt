@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.theme

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertSame
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import org.polyfrost.design.tokens.Contrast
import org.polyfrost.design.tokens.Scheme
import org.polyfrost.design.tokens.Style
import org.polyfrost.design.tokens.Themes
import org.polyfrost.design.ui.ExperimentalDesignUiApi

class TokenThemeTest {
    @Test
    fun flatPagesComeFromTheTokens() {
        assertEquals(Color(0xFF11171C), UiTheme.of(Scheme.Dark, Style.Flat, Contrast.Normal).backgrounds.page)
        assertEquals(Color(0xFFD0D7F3), UiTheme.of(Scheme.Light, Style.Flat, Contrast.Normal).backgrounds.page)
    }

    @Test
    fun highContrastRingsComeFromTheTokens() {
        assertEquals(Color(0xFF3B54F6), UiTheme.of(Scheme.Dark, Style.Flat, Contrast.High).accent.ring)
        assertEquals(Color(0xFF2F41E3), UiTheme.of(Scheme.Light, Style.Flat, Contrast.High).accent.ring)
    }

    @Test
    fun schemeStyleAndContrastCarryOver() {
        val theme = UiTheme.of(Scheme.Light, Style.Pixel, Contrast.High)
        assertTrue(theme.isLight)
        assertEquals(ThemeStyle.Pixel, theme.style)
        assertEquals(UiContrast.High, theme.contrast)
        assertEquals(0f, theme.radiusScale)
        assertEquals(3.dp, theme.ringWidth)
        assertFalse(theme.shadows.enabled)
        assertEquals("Minecraft Light High Contrast", theme.name)
    }

    @Test
    fun glassThemesAreTranslucent() {
        assertTrue(UiTheme.of(Scheme.Dark, Style.Glass, Contrast.Normal).translucent)
        assertFalse(UiTheme.of(Scheme.Dark, Style.Flat, Contrast.Normal).translucent)
    }

    @Test
    fun sameTokenThemeGivesTheSameInstance() {
        assertSame(UiTheme.from(Themes.DARK), UiTheme.of(Scheme.Dark, Style.Flat, Contrast.Normal))
    }

    @Test
    fun everyTokenThemeHasItsOwnName() {
        assertEquals(Themes.ALL.size, Themes.ALL.map { UiTheme.from(it).name }.toSet().size)
    }
}
