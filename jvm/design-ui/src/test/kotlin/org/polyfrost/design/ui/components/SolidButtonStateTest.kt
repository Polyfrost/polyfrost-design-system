@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertNull
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.themes.MinecraftDark
import org.polyfrost.design.ui.internal.themes.MinecraftLight
import org.polyfrost.design.ui.internal.themes.PolyGlassDark
import org.polyfrost.design.ui.internal.themes.PolyGlassLight
import org.polyfrost.design.ui.internal.themes.PolyfrostedDark
import org.polyfrost.design.ui.internal.themes.PolyfrostedLight
import org.polyfrost.design.ui.theme.PolyThemeData
import org.polyfrost.design.ui.theme.ResolvedTheme
import org.polyfrost.design.ui.theme.ThemeFile
import org.polyfrost.design.ui.theme.contrastAgainst

class SolidButtonStateTest {
    private val builtIns = listOf(PolyfrostedDark, PolyfrostedLight, PolyGlassDark, PolyGlassLight, MinecraftDark, MinecraftLight)

    private fun resolved(): ResolvedTheme =
        ThemeFile.parse("""{"format":1,"id":"ember","name":"Ember","style":"polyfrost","mode":"dark","seeds":{"accent":"#E05050","danger":"#E05050"}}""").resolve()

    private fun surface(theme: PolyThemeData, colors: ButtonFrameColors, accent: Color): Color {
        var color = colors.fill.compositeOver(theme.pageBackground.copy(alpha = 1f))
        if (colors.accentAlpha > 0f) color = accent.copy(alpha = accent.alpha * colors.accentAlpha).compositeOver(color)
        val overlay = colors.overlay
        return if (overlay == null) color else overlay.compositeOver(color)
    }

    @Test
    fun hoveredAndPressedFilledButtonsKeepTheirLabelReadableOnResolvedThemes() {
        val resolved = resolved()
        val theme = resolved.toPolyThemeData()
        val accent = Color(resolved.color("accent.solid"))
        val danger = Color(resolved.color("status.danger.solid"))
        for (style in listOf(ControlStyle.DangerFilled, ControlStyle.Primary)) {
            val label = ButtonDefaults.contentColor(theme, style)
            for ((lit, pressed) in listOf(false to false, true to false, true to true)) {
                val colors = buttonFrameColors(theme, style, accent, danger, lit, pressed)
                val ratio = label.contrastAgainst(surface(theme, colors, accent))
                assertTrue(ratio >= 4.5f, "$style lit=$lit pressed=$pressed contrast $ratio")
            }
        }
    }

    @Test
    fun hoveredFilledButtonsDrawTheResolvedOverlayOnTheOpaqueFill() {
        val resolved = resolved()
        val theme = resolved.toPolyThemeData()
        val accent = Color(resolved.color("accent.solid"))
        val danger = Color(resolved.color("status.danger.solid"))
        val hover = Color(resolved.color("state.fill-hover"))
        val press = Color(resolved.color("state.fill-pressed"))

        val dangerHover = buttonFrameColors(theme, ControlStyle.DangerFilled, accent, danger, lit = true, pressed = false)
        assertEquals(danger, dangerHover.fill)
        assertEquals(hover, dangerHover.overlay)
        assertEquals(press, buttonFrameColors(theme, ControlStyle.DangerFilled, accent, danger, lit = true, pressed = true).overlay)

        val primaryHover = buttonFrameColors(theme, ControlStyle.Primary, accent, danger, lit = true, pressed = false)
        assertEquals(1f, primaryHover.accentAlpha)
        assertEquals(hover, primaryHover.overlay)
        assertNull(buttonIndication(ControlStyle.DangerFilled, glass = false, stateOverlay = usesStateOverlay(theme, ControlStyle.DangerFilled)))
    }

    @Test
    fun accentedIconButtonsKeepTheirLabelReadableOnResolvedThemes() {
        val resolved = resolved()
        val theme = resolved.toPolyThemeData()
        val accent = Color(resolved.color("accent.solid"))
        val danger = Color(resolved.color("status.danger.solid"))
        for (isDanger in listOf(false, true)) {
            val label = if (isDanger) ButtonDefaults.contentColor(theme, ControlStyle.DangerFilled) else theme.accentTextColor
            for ((lit, pressed) in listOf(false to false, true to false, true to true)) {
                val colors = accentedIconFrame(theme, isDanger, danger, lit, pressed)
                val ratio = label.contrastAgainst(surface(theme, colors, accent))
                assertTrue(ratio >= 4.5f, "danger=$isDanger lit=$lit pressed=$pressed contrast $ratio")
            }
        }
    }

    @Test
    fun builtInFilledButtonsKeepTheirHoverFade() {
        val accent = Color(0xFF405DFF)
        for (theme in builtIns) {
            val danger = theme.error
            for (pressed in listOf(false, true)) {
                val dangerHover = buttonFrameColors(theme, ControlStyle.DangerFilled, accent, danger, lit = true, pressed = pressed)
                assertEquals(danger.copy(alpha = ButtonDefaults.FILLED_HOVER_ALPHA), dangerHover.fill, theme.name)
                assertNull(dangerHover.overlay, theme.name)
                val primaryHover = buttonFrameColors(theme, ControlStyle.Primary, accent, danger, lit = true, pressed = pressed)
                assertEquals(ButtonDefaults.FILLED_HOVER_ALPHA, primaryHover.accentAlpha, theme.name)
                assertEquals(Color.Transparent, primaryHover.fill, theme.name)
                assertNull(primaryHover.overlay, theme.name)
                val icon = accentedIconFrame(theme, false, danger, lit = true, pressed = pressed)
                assertEquals(ButtonDefaults.FILLED_HOVER_ALPHA, icon.accentAlpha, theme.name)
                assertNull(icon.overlay, theme.name)
                val dangerIcon = accentedIconFrame(theme, true, danger, lit = true, pressed = pressed)
                assertEquals(danger, dangerIcon.fill, theme.name)
                assertEquals(0f, dangerIcon.accentAlpha, theme.name)
                assertNull(dangerIcon.overlay, theme.name)
            }
            assertEquals(danger, buttonFrameColors(theme, ControlStyle.DangerFilled, accent, danger, lit = false, pressed = false).fill, theme.name)
            assertEquals(1f, buttonFrameColors(theme, ControlStyle.Primary, accent, danger, lit = false, pressed = false).accentAlpha, theme.name)
            for (style in ControlStyle.entries) {
                assertEquals(buttonIndication(style, glass = false), buttonIndication(style, glass = false, stateOverlay = usesStateOverlay(theme, style)), "${theme.name} $style")
            }
        }
    }
}
