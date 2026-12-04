@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertNotEquals
import org.junit.jupiter.api.Assertions.assertNull
import org.junit.jupiter.api.Test
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.themes.MinecraftDark
import org.polyfrost.design.ui.internal.themes.MinecraftLight
import org.polyfrost.design.ui.internal.themes.PolyGlassDark
import org.polyfrost.design.ui.internal.themes.PolyGlassLight
import org.polyfrost.design.ui.internal.themes.PolyfrostedDark
import org.polyfrost.design.ui.internal.themes.PolyfrostedLight
import org.polyfrost.design.ui.theme.ThemeFile
import org.polyfrost.design.ui.theme.contrastAgainst

class StatusToneColorTest {
    private val accent = Color(0xFF405DFF)

    @Test
    fun badgeToneUsesTheResolvedStatusTextColour() {
        val resolved = ThemeFile.parse("""{"format":1,"id":"contrast","name":"Test","style":"polyfrost","mode":"dark"}""").resolve(true)
        val data = resolved.toPolyThemeData()

        assertEquals(Color(0xFFFF9289), badgeToneColor(data, BadgeTone.Danger, accent))
        assertEquals(Color(resolved.color("status.success.text")), badgeToneColor(data, BadgeTone.Success, accent))
        assertEquals(Color(resolved.color("status.warning.text")), badgeToneColor(data, BadgeTone.Warning, accent))
        assertEquals(Color(resolved.color("status.danger.subtle")), badgeStatus(data, BadgeTone.Danger)?.subtle)
        assertEquals(Color(resolved.color("status.danger.border")), badgeStatus(data, BadgeTone.Danger)?.border)
    }

    @Test
    fun builtInBadgeTonesKeepTheirFillColours() {
        for (theme in listOf(PolyfrostedDark, PolyfrostedLight, PolyGlassDark, PolyGlassLight, MinecraftDark, MinecraftLight)) {
            assertEquals(theme.error, badgeToneColor(theme, BadgeTone.Danger, accent), theme.name)
            assertEquals(theme.success, badgeToneColor(theme, BadgeTone.Success, accent), theme.name)
            assertEquals(theme.warning, badgeToneColor(theme, BadgeTone.Warning, accent), theme.name)
            assertNull(badgeStatus(theme, BadgeTone.Danger), theme.name)
        }
    }

    @Test
    fun solidDangerUsesTheResolvedOnSolidColour() {
        val resolved = ThemeFile.parse("""{"format":1,"id":"ink","name":"Test","style":"polyfrost","mode":"dark","seeds":{"danger":"#E05050"}}""").resolve()
        val data = resolved.toPolyThemeData()
        val onSolid = Color(resolved.color("status.danger.on-solid"))

        assertNotEquals(Color.White, onSolid)
        assertEquals(onSolid, ButtonDefaults.contentColor(data, ControlStyle.DangerFilled))
        assertEquals(onSolid, solidBadgeContent(data, BadgeTone.Danger, data.error))
        assertEquals(Color(resolved.color("status.success.on-solid")), solidBadgeContent(data, BadgeTone.Success, data.success))
        assertEquals(Color(resolved.color("status.warning.on-solid")), solidBadgeContent(data, BadgeTone.Warning, data.warning))
    }

    @Test
    fun builtInSolidDangerKeepsItsInk() {
        for (theme in listOf(PolyfrostedDark, PolyfrostedLight, PolyGlassDark, PolyGlassLight, MinecraftDark, MinecraftLight)) {
            val white = Color.White.contrastAgainst(theme.error) >= 3f
            assertEquals(if (1.05f / (theme.error.luminance() + 0.05f) >= 3f) Color.White else theme.onError, ButtonDefaults.contentColor(theme, ControlStyle.DangerFilled), theme.name)
            assertEquals(if (white) Color.White else Color.Black, solidBadgeContent(theme, BadgeTone.Danger, theme.error), theme.name)
        }
    }
}
