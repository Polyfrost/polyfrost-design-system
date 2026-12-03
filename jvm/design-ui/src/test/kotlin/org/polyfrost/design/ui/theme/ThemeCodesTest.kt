@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.theme

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import com.google.gson.JsonObject
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertNull
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import org.junit.jupiter.api.assertThrows
import org.polyfrost.design.tokens.Scheme
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.themes.MinecraftDark
import org.polyfrost.design.ui.internal.themes.MinecraftLight
import org.polyfrost.design.ui.internal.themes.PolyGlassDark
import org.polyfrost.design.ui.internal.themes.PolyGlassLight
import org.polyfrost.design.ui.internal.themes.PolyfrostedDark
import org.polyfrost.design.ui.internal.themes.PolyfrostedLight
import org.polyfrost.design.ui.internal.themes.UITheme
import org.polyfrost.design.ui.internal.themes.palette
import java.io.ByteArrayOutputStream
import java.nio.charset.StandardCharsets
import java.util.Base64
import java.util.Random
import java.util.zip.Deflater

class ThemeCodesTest {
    private fun oneConfigCode(json: JsonObject): String {
        val deflater = Deflater(Deflater.BEST_COMPRESSION)
        deflater.setInput(json.toString().toByteArray(StandardCharsets.UTF_8))
        deflater.finish()
        val out = ByteArrayOutputStream()
        val buf = ByteArray(256)
        while (!deflater.finished()) {
            val n = deflater.deflate(buf)
            out.write(buf, 0, n)
        }
        deflater.end()
        return "OC1." + Base64.getUrlEncoder().withoutPadding().encodeToString(out.toByteArray())
    }

    private fun oneConfigTheme(
        name: String,
        base: String,
        light: Boolean,
        colors: Map<String, Long>,
        corners: String,
        glass: Int,
    ): JsonObject = JsonObject().apply {
        addProperty("v", 1)
        addProperty("name", name)
        addProperty("base", base)
        addProperty("light", light)
        add("c", JsonObject().apply { colors.forEach { (key, argb) -> addProperty(key, "#%08X".format(argb.toInt())) } })
        addProperty("corners", corners)
        addProperty("glass", glass)
    }

    @Test
    fun oneConfigGlassCodeImportsWithItsSeedsCornersAndGlass() {
        val code = oneConfigCode(
            oneConfigTheme(
                "§bOcean",
                "polyglass",
                false,
                linkedMapOf(
                    "bg" to 0xFF0E1116L,
                    "surface" to 0xFF171B22L,
                    "text" to 0xFFE6E9EFL,
                    "text2" to 0xB3E6E9EFL,
                    "border" to 0x1FFFFFFFL,
                    "accent" to 0xFF4C8DFFL,
                ),
                "soft",
                40,
            ),
        )
        val theme = ThemeCodes.importOc1(code, "ocean")
        assertEquals("ocean", theme.id)
        assertEquals("bOcean", theme.name)
        assertEquals(ThemeStyle.Glass, theme.style)
        assertEquals(Scheme.Dark, theme.scheme)
        assertEquals(
            mapOf(
                "background" to "#0E1116",
                "surface" to "#171B22",
                "text" to "#E6E9EF",
                "text-secondary" to "#E6E9EFB3",
                "border" to "#FFFFFF1F",
                "accent" to "#4C8DFF",
            ),
            theme.seeds,
        )
        assertEquals(0.5f, theme.radiusScale)
        assertEquals(40f, theme.glass)
        assertEquals(theme, ThemeCodes.decode(ThemeCodes.encode(theme)))
    }

    @Test
    fun oneConfigCodeWithoutAccentKeepsTheBaseAccentAndDropsGlassOutsidePolyGlass() {
        val code = oneConfigCode(
            oneConfigTheme(
                "Blocky",
                "minecraft",
                true,
                linkedMapOf(
                    "bg" to 0xFFE8EDFFL,
                    "surface" to 0xFFFFFFFFL,
                    "text" to 0xFF000000L,
                    "text2" to 0xFF4E5661L,
                    "border" to 0x4DA3A3A3L,
                ),
                "square",
                70,
            ),
        )
        val theme = ThemeCodes.importOc1(code, "blocky")
        assertEquals(ThemeStyle.Pixel, theme.style)
        assertEquals(Scheme.Light, theme.scheme)
        assertFalse("accent" in theme.seeds)
        assertEquals("#4E5661", theme.seeds["text-secondary"])
        assertEquals(0f, theme.radiusScale)
        assertNull(theme.glass)
        val base = ThemeFile.parse("""{"format":1,"id":"plain","name":"Plain","style":"pixel","mode":"light"}""").resolve()
        assertEquals(base.color("accent.solid"), theme.resolve().color("accent.solid"))
    }

    @Test
    fun badOc1CodesAreRejected() {
        val future = oneConfigTheme("Next", "polyfrosted", false, linkedMapOf("bg" to 0xFF000000L), "rounded", 0)
        future.addProperty("v", 2)
        assertThrows<InvalidThemeException> { ThemeCodes.importOc1(oneConfigCode(future), "next") }
        assertThrows<InvalidThemeException> { ThemeCodes.importOc1("OC1." + "A".repeat(1100), "long") }
        assertThrows<InvalidThemeException> { ThemeCodes.importOc1("PT1.abc", "wrong") }
    }

    @Test
    fun shareCodesOverTheLimitAreRejected() {
        val random = Random(7)
        val author = String(CharArray(6000) { 'a' + random.nextInt(26) })
        val theme = ThemeFile.parse("""{"format":1,"id":"long","name":"Long","author":"$author","style":"polyfrost","mode":"dark"}""")
        val error = assertThrows<InvalidThemeException> { ThemeCodes.encode(theme) }
        assertTrue(error.message!!.contains("4096"), error.message)
        assertThrows<InvalidThemeException> { ThemeCodes.decode("PT1." + "A".repeat(4093)) }
    }

    @Test
    fun shareCodesDropFontFiles() {
        val theme = ThemeFile.parse(
            """{"format":1,"id":"fonts","name":"Fonts","style":"polyfrost","mode":"dark","fonts":{"sans":{"family":"Inter","files":["fonts/Inter.ttf"],"size-adjust":1.1}}}""",
        )
        val decoded = ThemeCodes.decode(ThemeCodes.encode(theme))
        assertEquals(FontSlotSpec("Inter", sizeAdjust = 1.1f), decoded.fonts[FontSlot.Sans])
        assertEquals(listOf("fonts/Inter.ttf"), theme.fonts[FontSlot.Sans]?.files)
    }

    @Test
    fun resolvedThemeBecomesKitThemeData() {
        val resolved = ThemeFile.parse(
            """{"format":1,"id":"sea","name":"Sea","style":"polyglass","mode":"dark","seeds":{"background":"#0E1116","surface":"#171B22","text":"#E6E9EF","accent":"#4C8DFF"},"shape":{"radius-scale":0.5},"glass":60}""",
        ).resolve()
        val data = resolved.toPolyThemeData()
        assertEquals("Sea", data.name)
        assertEquals(ThemeStyle.Glass, data.style)
        assertFalse(data.isLight)
        assertEquals(Color(resolved.color("bg.page")), data.pageBackground)
        assertEquals(Color(resolved.color("bg.chrome")), data.sidebarBackground)
        assertEquals(Color(resolved.color("bg.surface")), data.modCardBackground)
        assertEquals(Color(resolved.color("bg.control")), data.componentBackground)
        assertEquals(Color(resolved.color("bg.overlay")), data.popupBackground)
        assertEquals(Color(resolved.color("text.primary")), data.textColor)
        assertEquals(Color(resolved.color("text.secondary")), data.textColorSecondary)
        assertEquals(Color(resolved.color("border.subtle")), data.borderColor)
        assertEquals(Color(resolved.color("accent.on-solid")), data.accentTextColor)
        assertEquals(Color(resolved.color("accent.solid")), (data as UITheme).palette?.accents?.single()?.color)
        assertEquals(PolyGlassDark.typography, data.typography)
        assertTrue(data.isPolyGlass)
        assertEquals(PolyGlassDark.cursorEffects, data.cursorEffects)
    }

    @Test
    fun glassOffAndPixelStyleCarryOver() {
        val clear = ThemeFile.parse("""{"format":1,"id":"clear","name":"Clear","style":"polyglass","mode":"light","glass":0}""").resolve()
        val flat = clear.toPolyThemeData() as UITheme
        assertFalse(flat.isPolyGlass)
        assertEquals(1f, flat.pageBackground.alpha)
        assertEquals(Color(clear.color("bg.page")), flat.pageBackground)
        assertEquals(Color(clear.color("bg.chrome")), flat.sidebarBackground)
        assertEquals(Color(clear.color("bg.surface")), flat.modCardBackground)
        assertEquals(Color(clear.color("bg.overlay")), flat.popupBackground)
        assertTrue(flat.isLight)

        val pixel = ThemeFile.parse("""{"format":1,"id":"blocks","name":"Blocks","style":"pixel","mode":"dark"}""").resolve().toPolyThemeData() as UITheme
        assertEquals(ThemeStyle.Pixel, pixel.style)
        assertEquals(MinecraftDark.iconOverrides, pixel.iconOverrides)
    }

    @Test
    fun customThemesLeaveBuiltInsAlone() {
        val builtIns = listOf(PolyfrostedDark, PolyfrostedLight, PolyGlassDark, PolyGlassLight, MinecraftDark, MinecraftLight)
        val before = builtIns.map { listOf(it.toString(), it.style, it.isPolyGlass, it.cursorEffects, it.palette, it.controlTrackColor) }
        for (style in listOf("polyfrost", "polyglass", "pixel")) {
            for (mode in listOf("dark", "light")) {
                ThemeFile.parse("""{"format":1,"id":"$style-$mode","name":"X","style":"$style","mode":"$mode","glass":0}""").resolve(true).toPolyThemeData()
            }
        }
        assertEquals(before, builtIns.map { listOf(it.toString(), it.style, it.isPolyGlass, it.cursorEffects, it.palette, it.controlTrackColor) })
    }

    @Test
    fun resolvedThemeBecomesUiTheme() {
        val resolved = ThemeFile.parse(
            """{"format":1,"id":"hc","name":"High","style":"polyfrost","mode":"light","seeds":{"accent":"#2F6BFF"},"shape":{"radius-scale":0.25}}""",
        ).resolve(true)
        val ui = resolved.toUiTheme()
        assertEquals("High", ui.name)
        assertTrue(ui.isLight)
        assertEquals(ThemeStyle.Flat, ui.style)
        assertEquals(UiContrast.High, ui.contrast)
        assertEquals(Color(resolved.color("accent.solid")), ui.accent.solid)
        assertEquals(Color(resolved.color("text.link")), ui.text.link)
        assertEquals(Color(resolved.color("status.danger.text")), ui.status.danger.text)
        assertEquals(3.dp, ui.ringWidth)
        assertEquals(0.25f, ui.radiusScale)
    }
}
