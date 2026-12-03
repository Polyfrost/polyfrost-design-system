@file:OptIn(ExperimentalDesignUiApi::class, InternalDesignUiApi::class)

package org.polyfrost.design.ui.theme

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertSame
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.InternalDesignUiApi
import org.polyfrost.design.ui.host.PolyFocusRing
import org.polyfrost.design.ui.internal.themes.Accent
import org.polyfrost.design.ui.internal.themes.MinecraftDark
import org.polyfrost.design.ui.internal.themes.MinecraftLight
import org.polyfrost.design.ui.internal.themes.PolyGlassDark
import org.polyfrost.design.ui.internal.themes.PolyGlassLight
import org.polyfrost.design.ui.internal.themes.PolyfrostedDark
import org.polyfrost.design.ui.internal.themes.PolyfrostedLight

class UiThemeAdapterTest {
    private val accent = Color(0xFF405DFF)

    private val builtIns = listOf(PolyfrostedDark, PolyfrostedLight, PolyGlassDark, PolyGlassLight, MinecraftDark, MinecraftLight)

    @Test
    fun everyBuiltInKeepsItsColoursForRolesWithAnOldEquivalent() {
        for (theme in builtIns) {
            val ui = theme.toUiTheme(UiContrast.Normal, accent)
            val name = theme.name
            assertEquals(theme.name, ui.name, name)
            assertEquals(theme.isLight, ui.isLight, name)
            assertEquals(theme.style, ui.style, name)
            assertEquals(UiContrast.Normal, ui.contrast, name)
            assertSame(theme.fontFamily, ui.fontFamily, name)

            assertEquals(theme.pageBackground, ui.backgrounds.page, name)
            assertEquals(theme.sidebarBackground, ui.backgrounds.chrome, name)
            assertEquals(theme.modCardBackground, ui.backgrounds.surface, name)
            assertEquals(theme.componentBackground, ui.backgrounds.control, name)
            assertEquals(theme.popupBackground, ui.backgrounds.overlay, name)

            assertEquals(theme.textColor, ui.text.primary, name)
            assertEquals(theme.textColorSecondary, ui.text.secondary, name)
            assertEquals(theme.borderColor, ui.borders.subtle, name)

            assertEquals(accent, ui.accent.solid, name)
            assertEquals(theme.accentTextColor, ui.accent.onSolid, name)
            assertEquals(theme.focusRingColor, ui.accent.ring, name)
            assertEquals(accent, ui.borders.selected, name)

            assertEquals(theme.error, ui.status.danger.text, name)
            assertEquals(theme.error, ui.status.danger.solid, name)
            assertEquals(theme.onError, ui.status.danger.onSolid, name)
            assertEquals(theme.success, ui.status.success.text, name)
            assertEquals(theme.success, ui.status.success.solid, name)
            assertEquals(theme.onSuccess, ui.status.success.onSolid, name)
            assertEquals(theme.warning, ui.status.warning.text, name)
            assertEquals(theme.warning, ui.status.warning.solid, name)
            assertEquals(theme.info, ui.status.info.text, name)
            assertEquals(theme.info, ui.status.info.solid, name)

            assertEquals(theme.textColor.copy(alpha = theme.hoverOverlayAlpha), ui.states.hover, name)
            assertEquals(theme.textColor.copy(alpha = theme.pressedOverlayAlpha), ui.states.pressed, name)
            assertEquals(theme.scrimColor, ui.scrim, name)
            assertEquals(theme.shadowColor, ui.shadows.color, name)
            assertEquals(theme.shadowEnabled, ui.shadows.enabled, name)
            assertEquals(2.dp, ui.ringWidth, name)
        }
    }

    @Test
    fun polyGlassKeepsItsProtectedValues() {
        val dark = PolyGlassDark.toUiTheme(UiContrast.Normal, accent)
        assertEquals(ThemeStyle.Glass, dark.style)
        assertEquals(Color(0x8C16181D), dark.backgrounds.page)
        assertEquals(Color(0x99121419), dark.backgrounds.chrome)
        assertEquals(Color(0x6620232A), dark.backgrounds.surface)
        assertEquals(Color(0x7322252C), dark.backgrounds.control)
        assertEquals(Color(0xCC16181D), dark.backgrounds.overlay)
        assertEquals(Color(0x14FFFFFF), dark.borders.subtle)
        assertEquals(Color.White, dark.text.primary)
        assertEquals(Color(0xB3FFFFFF), dark.text.secondary)
        assertEquals(Color.Black.copy(alpha = 0.5f), dark.scrim)
        assertEquals(Color.White.copy(alpha = 0.08f), dark.states.hover)
        assertEquals(Color.White.copy(alpha = 0.14f), dark.states.pressed)

        val light = PolyGlassLight.toUiTheme(UiContrast.Normal, accent)
        assertEquals(Color(0xA6FAFBFF), light.backgrounds.page)
        assertEquals(Color(0xB8F2F4F9), light.backgrounds.chrome)
        assertEquals(Color(0x57FFFFFF), light.backgrounds.surface)
        assertEquals(Color(0x66FFFFFF), light.backgrounds.control)
        assertEquals(Color(0xD1F6F8FC), light.backgrounds.overlay)
        assertEquals(Color(0x8CFFFFFF), light.borders.subtle)
        assertEquals(Color(0xFF0E1118), light.text.primary)
        assertEquals(Color(0x9E0E1118), light.text.secondary)
        assertEquals(Color.Black.copy(alpha = 0.35f), light.scrim)
    }

    @Test
    fun styleRadiusAndTranslucencyFollowTheTheme() {
        assertEquals(1f, PolyfrostedDark.toUiTheme(UiContrast.Normal, accent).radiusScale)
        assertEquals(1f, PolyGlassLight.toUiTheme(UiContrast.Normal, accent).radiusScale)
        assertEquals(0f, MinecraftDark.toUiTheme(UiContrast.Normal, accent).radiusScale)
        assertEquals(ThemeStyle.Pixel, MinecraftLight.toUiTheme(UiContrast.Normal, accent).style)
        assertTrue(PolyGlassDark.toUiTheme(UiContrast.Normal, accent).translucent)
        assertTrue(PolyfrostedDark.toUiTheme(UiContrast.Normal, accent).translucent)
        assertFalse(MinecraftDark.toUiTheme(UiContrast.Normal, accent).translucent)
    }

    @Test
    fun highContrastUsesTheDeeperRingAndSelectedColours() {
        for (theme in listOf(PolyfrostedDark, PolyGlassDark)) {
            val ui = theme.toUiTheme(UiContrast.High, accent)
            assertEquals(Color(0xFF3B54F6), ui.accent.ring, theme.name)
            assertEquals(Color(0xFF3B54F6), ui.borders.selected, theme.name)
            assertEquals(UiContrast.High, ui.contrast, theme.name)
            assertEquals(3.dp, ui.ringWidth, theme.name)
        }
        for (theme in listOf(PolyfrostedLight, PolyGlassLight)) {
            val ui = theme.toUiTheme(UiContrast.High, accent)
            assertEquals(Color(0xFF2F41E3), ui.accent.ring, theme.name)
            assertEquals(Color(0xFF2F41E3), ui.borders.selected, theme.name)
        }
    }

    @Test
    fun highContrastPixelRingStaysWhiteOrBlack() {
        val dark = MinecraftDark.toUiTheme(UiContrast.High, accent)
        assertEquals(Color.White, dark.accent.ring)
        assertEquals(Color(0xFF3B54F6), dark.borders.selected)
        val light = MinecraftLight.toUiTheme(UiContrast.High, accent)
        assertEquals(Color.Black, light.accent.ring)
        assertEquals(Color(0xFF2F41E3), light.borders.selected)
    }

    @Test
    fun highContrastFocusRingUsesTheDeeperColours() {
        assertEquals(Color(0xFF3B54F6), PolyFocusRing.of(PolyfrostedDark, highContrast = true).color)
        assertEquals(Color(0xFF2F41E3), PolyFocusRing.of(PolyGlassLight, highContrast = true).color)
        assertEquals(Accent, PolyFocusRing.of(PolyfrostedDark, highContrast = false).color)
    }

    @Test
    fun oldFocusRingOverloadMatchesTheUiThemeOne() {
        for (theme in builtIns) {
            for (high in listOf(false, true)) {
                val old = PolyFocusRing.of(theme, high)
                val new = PolyFocusRing.of(theme.toUiTheme(if (high) UiContrast.High else UiContrast.Normal))
                assertEquals(new.color, old.color, theme.name)
                assertEquals(new.gapColor, old.gapColor, theme.name)
                assertEquals(new.width, old.width, theme.name)
                assertEquals(new.gap, old.gap, theme.name)
                assertEquals(new.cornerRadius, old.cornerRadius, theme.name)
                assertEquals(theme.pageSurface, new.gapColor, theme.name)
            }
        }
    }
}
