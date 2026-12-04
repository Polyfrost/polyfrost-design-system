@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.theme

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.host.FocusRingDefaults
import org.polyfrost.design.ui.internal.themes.MinecraftDark
import org.polyfrost.design.ui.internal.themes.MinecraftLight
import org.polyfrost.design.ui.internal.themes.PolyGlassDark
import org.polyfrost.design.ui.internal.themes.PolyGlassLight
import org.polyfrost.design.ui.internal.themes.PolyfrostedDark
import org.polyfrost.design.ui.internal.themes.PolyfrostedLight
import org.polyfrost.design.ui.internal.themes.UITheme
import org.polyfrost.design.ui.internal.themes.accentTextOn
import org.polyfrost.design.ui.internal.themes.palette

class ResolvedThemeDataTest {
    private fun theme(id: String, style: String, extra: String = ""): ThemeFile =
        ThemeFile.parse("""{"format":1,"id":"$id","name":"Test","style":"$style","mode":"dark"$extra}""")

    private fun data(resolved: ResolvedTheme): UITheme = resolved.toPolyThemeData() as UITheme

    @Test
    fun semanticColorsComeFromTheResolvedTokens() {
        val resolved = theme("warm", "polyfrost", ""","seeds":{"accent":"#FF7A00","danger":"#C2185B","success":"#00897B"}""").resolve()
        val data = resolved.toPolyThemeData()
        fun token(name: String) = Color(resolved.color(name))

        assertEquals(token("status.danger.solid"), data.error)
        assertEquals(token("status.danger.on-solid"), data.onError)
        assertEquals(token("status.success.solid"), data.success)
        assertEquals(token("status.success.on-solid"), data.onSuccess)
        assertEquals(token("status.warning.solid"), data.warning)
        assertEquals(token("status.info.solid"), data.info)
        assertEquals(token("scrim"), data.scrimColor)
        assertEquals(token("accent.ring"), data.focusRingColor)
    }

    @Test
    fun highContrastVariantKeepsTheFirstThemesGlass() {
        val file = theme("sea", "polyglass", ""","glass":60""")
        val normal = data(file.resolve())
        assertTrue(normal.isPolyGlass)

        data(file.resolve(true))

        assertTrue(normal.isPolyGlass)
        assertEquals(PolyGlassDark.cursorEffects, normal.cursorEffects)
        assertEquals(ThemeStyle.Glass, normal.style)
    }

    @Test
    fun editedVersionLeavesTheEarlierThemeAlone() {
        val blueTheme = theme("edit", "polyfrost", ""","seeds":{"accent":"#4C8DFF","danger":"#C2185B"},"shape":{"radius-scale":0.5}""").resolve()
        val blue = data(blueTheme)
        val redTheme = theme("edit", "polyfrost", ""","seeds":{"accent":"#FF3B30","danger":"#8E24AA"},"shape":{"radius-scale":0}""").resolve()
        val red = data(redTheme)

        assertEquals(Color(blueTheme.color("accent.solid")), blue.palette?.accents?.single()?.color)
        assertEquals(Color(redTheme.color("accent.solid")), red.palette?.accents?.single()?.color)
        assertEquals(blue.palette?.group, red.palette?.group)
        assertEquals(Color(blueTheme.color("status.danger.solid")), blue.error)
        assertEquals(RoundedCornerShape(2.dp), blue.modIconShape)
        assertEquals(RoundedCornerShape(0.dp), red.modIconShape)
    }

    @Test
    fun glassStyleStaysGlassWithoutGlassEffects() {
        val clear = data(theme("clear", "polyglass", ""","glass":0""").resolve())
        assertFalse(clear.isPolyGlass)
        assertEquals(ThemeStyle.Glass, clear.style)

        val high = data(theme("bright", "polyglass", ""","glass":60""").resolve(true))
        assertEquals(ThemeStyle.Glass, high.style)
    }

    @Test
    fun builtInStylesAndColorsAreUnchanged() {
        assertEquals(ThemeStyle.Flat, PolyfrostedDark.style)
        assertEquals(ThemeStyle.Flat, PolyfrostedLight.style)
        assertEquals(ThemeStyle.Glass, PolyGlassDark.style)
        assertEquals(ThemeStyle.Glass, PolyGlassLight.style)
        assertEquals(ThemeStyle.Pixel, MinecraftDark.style)
        assertEquals(ThemeStyle.Pixel, MinecraftLight.style)
        assertEquals(Color.Black.copy(alpha = 0.5f), PolyGlassDark.scrimColor)
        assertEquals(Color.White, MinecraftDark.focusRingColor)
    }

    @Test
    fun readableCustomAccentLabelIsKept() {
        val resolved = theme("night", "polyfrost", ""","seeds":{"accent":"#000000"},"tokens":{"accent.on-solid":"#FFEB3B"}""").resolve()
        val solid = Color(resolved.color("accent.solid"))

        assertEquals(Color(resolved.color("accent.on-solid")), data(resolved).accentTextOn(solid))
    }

    @Test
    fun highContrastCustomThemeKeepsItsFocusRing() {
        val resolved = theme("warm", "polyfrost", ""","seeds":{"accent":"#FF7A00","background":"#203040"}""").resolve(true)
        val ring = Color(resolved.color("accent.ring"))

        assertEquals(ring, resolved.toPolyThemeData().toUiTheme(UiContrast.High, Color(resolved.color("accent.solid"))).accent.ring)
    }

    @Test
    fun modThemeDerivedFromAResolvedThemeKeepsItsFocusRing() {
        val resolved = theme("warm", "polyfrost", ""","seeds":{"accent":"#FF7A00","background":"#203040"}""").resolve(true)
        val derived = PolyTheme.custom(resolved.toPolyThemeData(), "derived", "Derived") {}

        assertEquals(Color(resolved.color("accent.ring")), derived.toUiTheme(UiContrast.High, Color(resolved.color("accent.solid"))).accent.ring)
    }

    @Test
    fun adaptedCustomThemeKeepsTheResolvedRingWidth() {
        val high = theme("ring", "polyfrost").resolve(true)
        val highData = high.toPolyThemeData()
        assertEquals(high.toUiTheme().ringWidth, highData.toUiTheme(UiContrast.Normal).ringWidth)
        assertEquals(high.ringWidth.dp, highData.toUiTheme(UiContrast.Normal).ringWidth)
        assertEquals(maxOf(high.ringWidth.dp, FocusRingDefaults.HighContrastWidth), highData.toUiTheme(UiContrast.High).ringWidth)

        val normal = theme("ring", "polyfrost").resolve()
        val normalData = normal.toPolyThemeData()
        assertEquals(normal.ringWidth.dp, normalData.toUiTheme(UiContrast.Normal).ringWidth)
        assertEquals(maxOf(normal.ringWidth.dp, FocusRingDefaults.HighContrastWidth), normalData.toUiTheme(UiContrast.High).ringWidth)
    }

    @Test
    fun adaptedCustomThemeKeepsTheResolvedStatusTextColours() {
        val resolved = theme("contrast", "polyfrost").resolve(true)
        val adapted = resolved.toPolyThemeData().toUiTheme(UiContrast.High).status
        val direct = resolved.toUiTheme().status

        for ((name, pair) in listOf("danger" to (adapted.danger to direct.danger), "success" to (adapted.success to direct.success), "warning" to (adapted.warning to direct.warning), "info" to (adapted.info to direct.info))) {
            val (got, want) = pair
            assertEquals(Color(resolved.color("status.$name.text")), got.text, name)
            assertEquals(want.solid, got.solid, name)
            assertEquals(want.onSolid, got.onSolid, name)
            assertEquals(want.text, got.text, name)
            assertEquals(want.subtle, got.subtle, name)
            assertEquals(want.border, got.border, name)
        }
        assertEquals(Color(0xFFFF9289), adapted.danger.text)
    }

    @Test
    fun modThemeKeepsTheResolvedThemesMode() {
        val resolved = theme("dim", "polyfrost").resolve().toPolyThemeData()
        val custom = PolyTheme.custom(resolved, "dim-text", "Dim text") { textColor = Color(0xFF202020) }
        val builtIn = PolyTheme.custom(PolyfrostedDark, "dark-text", "Dark text") { textColor = Color(0xFF202020) }

        assertFalse(resolved.isLight)
        assertFalse(custom.isLight)
        assertTrue(builtIn.isLight)
        assertTrue(PolyTheme.custom(PolyfrostedLight, "light", "Light") {}.isLight)
    }
}
