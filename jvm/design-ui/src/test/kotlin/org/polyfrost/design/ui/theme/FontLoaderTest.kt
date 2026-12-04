@file:OptIn(ExperimentalDesignUiApi::class, InternalDesignUiApi::class)

package org.polyfrost.design.ui.theme

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.sp
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertNotNull
import org.junit.jupiter.api.Assertions.assertNotSame
import org.junit.jupiter.api.Assertions.assertNull
import org.junit.jupiter.api.Assertions.assertSame
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import org.junit.jupiter.api.io.TempDir
import org.polyfrost.compose.render.FontManager
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.InternalDesignUiApi
import org.polyfrost.design.ui.host.DesignUi
import org.polyfrost.design.ui.host.PolyHost
import org.polyfrost.design.ui.internal.fonts.FontLibrary
import org.polyfrost.design.ui.internal.fonts.FontManagerRegistrar
import org.polyfrost.design.ui.internal.fonts.FontSizing
import org.polyfrost.design.ui.internal.fonts.SlotSizing
import org.polyfrost.design.ui.internal.themes.MinecraftTypography
import org.polyfrost.design.ui.internal.themes.UITheme
import org.polyfrost.design.ui.internal.themes.UITypography
import java.nio.ByteBuffer
import java.nio.charset.StandardCharsets
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.Paths
import java.nio.file.StandardCopyOption
import java.nio.file.StandardOpenOption
import java.nio.file.attribute.FileTime
import kotlin.math.roundToInt
import kotlin.random.Random

class FontLoaderTest {
    @TempDir
    lateinit var dir: Path

    private val repoFonts: Path = Paths.get("../../fonts")

    private val fontsFolder: Path get() = dir.resolve("fonts")

    private val themeFolder: Path get() = dir.resolve("theme")

    private val unit = Density(1f)

    private fun copy(source: String, target: Path): Path {
        Files.createDirectories(target.parent)
        return Files.copy(repoFonts.resolve(source), target, StandardCopyOption.REPLACE_EXISTING)
    }

    private fun poppinsInto(folder: Path) {
        val faces = Files.list(repoFonts.resolve("Poppins")).use { files ->
            files.filter { it.fileName.toString().endsWith(".ttf") }.sorted().toList()
        }
        faces.forEachIndexed { index, face -> copy("Poppins/${face.fileName}", folder.resolve("face$index.ttf")) }
    }

    private fun tableOffset(bytes: ByteArray, tag: String): Int {
        val buffer = ByteBuffer.wrap(bytes)
        val count = buffer.getShort(4).toInt() and 0xFFFF
        for (i in 0 until count) {
            val record = 12 + i * 16
            if (String(bytes, record, 4, StandardCharsets.ISO_8859_1) == tag) return buffer.getInt(record + 8)
        }
        error("The font has no $tag table")
    }

    private fun styles(typography: PolyTypography): List<TextStyle> = with(typography) {
        listOf(
            title, heading, body, label, small, caption, eyebrow, mono, titleSmall, titleLarge, display,
            bodyMedium, smallMedium, headingMedium, captionMedium, titleMedium, labelRegular,
        )
    }

    @Test
    fun familyIsFoundByTheNameInsideTheFileNotTheFileName() {
        copy("JetBrainsMono/JetBrainsMonoVariable.ttf", fontsFolder.resolve("a1.ttf"))
        poppinsInto(fontsFolder.resolve("nested"))
        val loader = FontLoader(fontsFolder)

        val fonts = loader.load(mapOf(FontSlot.Mono to FontSlotSpec("JetBrains Mono"), FontSlot.Sans to FontSlotSpec("Poppins")))

        assertEquals(emptyList<String>(), fonts.problems.map { it.toString() })
        val mono = fonts.slots.getValue(FontSlot.Mono)
        assertEquals(FontSource.FontsFolder, mono.source)
        assertEquals("JetBrains Mono", mono.familyName)
        assertEquals(1, mono.faces.size)
        assertEquals(400, mono.faces[0].weight)
        assertEquals(100..800, mono.faces[0].weights)
        val sans = fonts.slots.getValue(FontSlot.Sans)
        val expected = setOf(400 to false, 400 to true, 500 to false, 500 to true, 600 to false, 600 to true, 700 to false, 700 to true)
        assertEquals(expected, sans.faces.map { it.weight to it.italic }.toSet())

        val families = loader.families()
        assertEquals(listOf("JetBrains Mono", "Poppins"), families.map { it.name })
        assertEquals(8, families[1].faces.size)
    }

    @Test
    fun fileOverTenMegabytesIsRefusedBeforeItIsRead() {
        val big = themeFolder.resolve("fonts/Big.ttf")
        Files.createDirectories(big.parent)
        Files.newByteChannel(big, StandardOpenOption.CREATE_NEW, StandardOpenOption.WRITE, StandardOpenOption.SPARSE).use {
            it.position(11L * 1024 * 1024 - 1).write(ByteBuffer.wrap(byteArrayOf(0)))
        }

        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Big", files = listOf("fonts/Big.ttf"))), themeFolder = themeFolder)

        assertNull(fonts.family(FontSlot.Sans))
        assertEquals(
            listOf(FontProblemReason.TooLarge to "fonts/Big.ttf", FontProblemReason.FamilyNotFound to null),
            fonts.problems.map { it.reason to it.file },
        )
    }

    @Test
    fun corruptFileIsSkippedAndTheFallbackIsUsed() {
        val broken = themeFolder.resolve("fonts/Broken.ttf")
        Files.createDirectories(broken.parent)
        Files.write(broken, Random(7).nextBytes(4096))
        poppinsInto(fontsFolder)

        val spec = FontSlotSpec("Broken", files = listOf("fonts/Broken.ttf"), fallback = listOf("Poppins"))
        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to spec), themeFolder = themeFolder)

        val sans = fonts.slots.getValue(FontSlot.Sans)
        assertEquals("Poppins", sans.familyName)
        assertTrue(sans.isFallback)
        assertEquals(
            listOf(FontProblemReason.Unreadable to "fonts/Broken.ttf", FontProblemReason.FamilyNotFound to null),
            fonts.problems.map { it.reason to it.file },
        )
    }

    @Test
    fun fontWithBrokenMetricsIsFoundByNameButSkippedWhenParsed() {
        val bytes = Files.readAllBytes(repoFonts.resolve("Poppins/Poppins-Regular.ttf"))
        val hhea = tableOffset(bytes, "hhea")
        bytes[hhea + 34] = 0
        bytes[hhea + 35] = 0
        Files.createDirectories(fontsFolder)
        Files.write(fontsFolder.resolve("Damaged.ttf"), bytes)
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("mc.otf"))

        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Damaged", fallback = listOf("Minecraft"))))

        assertEquals("Minecraft", fonts.slots.getValue(FontSlot.Sans).familyName)
        assertEquals(listOf(FontProblemReason.Unreadable to "Damaged.ttf"), fonts.problems.map { it.reason to it.file })
    }

    @Test
    fun unsupportedExtensionsAreIgnored() {
        copy("Poppins/Poppins-Regular.ttf", fontsFolder.resolve("Poppins.woff2"))
        copy("Poppins/Poppins-Regular.ttf", themeFolder.resolve("fonts/Poppins.woff"))
        val loader = FontLoader(fontsFolder)

        val fonts = loader.load(mapOf(FontSlot.Sans to FontSlotSpec("Webfont", files = listOf("fonts/Poppins.woff"))), themeFolder = themeFolder)

        assertNull(fonts.family(FontSlot.Sans))
        assertEquals(
            listOf(FontProblemReason.UnsupportedType to "fonts/Poppins.woff", FontProblemReason.FamilyNotFound to null),
            fonts.problems.map { it.reason to it.file },
        )
        assertEquals(emptyList<String>(), loader.families().map { it.name })
    }

    @Test
    fun themeFilesCannotPointOutsideTheThemeFolder() {
        copy("Poppins/Poppins-Regular.ttf", dir.resolve("escape.ttf"))
        Files.createDirectories(themeFolder)

        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Escape", files = listOf("../escape.ttf"))), themeFolder = themeFolder)

        assertNull(fonts.family(FontSlot.Sans))
        assertEquals(FontProblemReason.OutsideFolder, fonts.problems.first().reason)
    }

    @Test
    fun fallbacksAreTriedInOrderThenTheBuiltInFont() {
        poppinsInto(fontsFolder)
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        copy("Minecraft/Minecraft-Bold.otf", fontsFolder.resolve("m2.otf"))

        val fonts = FontLoader(fontsFolder).load(
            mapOf(
                FontSlot.Sans to FontSlotSpec("Nope", fallback = listOf("Also Nope", "Minecraft", "Poppins")),
                FontSlot.Mono to FontSlotSpec("Missing Mono", fallback = listOf("Gone")),
            ),
        )

        val sans = fonts.slots.getValue(FontSlot.Sans)
        assertEquals("Minecraft", sans.familyName)
        assertTrue(sans.isFallback)
        assertEquals(setOf(400, 700), sans.faces.map { it.weight }.toSet())
        assertNull(fonts.family(FontSlot.Mono))
        assertEquals(listOf("Nope", "Also Nope", "Missing Mono", "Gone"), fonts.problems.map { it.family })

        val typography = fonts.applyTo(PolyTheme.POLYFROSTED_DARK).typography
        assertEquals(sans.family, typography.body.fontFamily)
        assertEquals(sans.family, typography.title.fontFamily)
        assertEquals(FontFamily.Monospace, typography.mono.fontFamily)
    }

    @Test
    fun sizeAdjustIsClampedAndScalesEveryStyleUsingTheFamily() {
        poppinsInto(fontsFolder)
        val loader = FontLoader(fontsFolder)

        val large = loader.load(mapOf(FontSlot.Sans to FontSlotSpec("Poppins", sizeAdjust = 2f)))
        val small = loader.load(mapOf(FontSlot.Sans to FontSlotSpec("Poppins", sizeAdjust = 0.1f)))

        assertEquals(1.25f, large.slots.getValue(FontSlot.Sans).sizeAdjust)
        assertEquals(0.75f, small.slots.getValue(FontSlot.Sans).sizeAdjust)
        assertEquals(1f, FontSizing.adjust(Float.NaN))
        val typography = large.applyTo(PolyTheme.POLYFROSTED_DARK).typography
        assertEquals(17.5.sp, FontSizing.apply(typography.body, unit).fontSize)
        assertEquals(22.5.sp, FontSizing.apply(typography.title, unit).fontSize)
        assertEquals(16.25.sp, FontSizing.apply(typography.body.copy(fontSize = 13.sp), unit).fontSize)
        assertEquals(12.sp, FontSizing.apply(typography.mono, unit).fontSize)
        assertEquals(10.5.sp, FontSizing.apply(small.applyTo(PolyTheme.POLYFROSTED_DARK).typography.body, unit).fontSize)
    }

    @Test
    fun themeTypographyKeepsRawSizesAndPlainTextIsAdjustedOnce() {
        poppinsInto(fontsFolder)
        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Poppins", sizeAdjust = 1.25f), FontSlot.Display to FontSlotSpec("Poppins", sizeAdjust = 1.25f)))
        val typography = fonts.applyTo(PolyTheme.POLYFROSTED_DARK).typography

        assertEquals(14.sp, typography.body.fontSize)
        assertEquals(17.5.sp, typography.body.fontSized(unit).fontSize)
        assertEquals(22.5.sp, typography.title.fontSized(unit).fontSize)
        assertEquals(30.sp, typography.display.fontSized(unit).fontSize)
        assertEquals(12.sp, typography.mono.fontSized(unit).fontSize)
        assertEquals(17.5.sp, FontSizing.apply(typography.body, unit).fontSize)
        assertEquals(17.5.sp, TextStyle(fontFamily = fonts.family(FontSlot.Sans), fontSize = 14.sp).fontSized(unit).fontSize)

        val resolved = ThemeFile.parse("""{"format":1,"id":"sized","name":"Sized","style":"polyfrost","mode":"dark"}""").resolve()
        val resolvedBody = resolved.toPolyThemeData(fonts).typography.body
        assertEquals(14.sp, resolvedBody.fontSize)
        assertEquals(17.5.sp, resolvedBody.fontSized(unit).fontSize)
    }

    @Test
    fun literalSizeEqualToAnAdjustedSizeIsAdjustedOnce() {
        poppinsInto(fontsFolder)
        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Poppins", sizeAdjust = 1.25f)))
        val typography = fonts.applyTo(PolyTheme.POLYFROSTED_DARK).typography
        val literal = TextStyle(fontFamily = fonts.family(FontSlot.Sans), fontSize = 17.5.sp)

        assertEquals(21.875.sp, literal.fontSized(unit).fontSize)
        assertEquals(21.875.sp, FontSizing.apply(literal, unit).fontSize)
        assertEquals(21.875.sp, typography.body.copy(fontSize = 17.5.sp).fontSized(unit).fontSize)
        assertEquals(17.5.sp, typography.body.copy(fontWeight = FontWeight.Bold).fontSized(unit).fontSize)
        val builtIn = PolyTheme.POLYFROSTED_DARK.typography.body
        assertSame(builtIn, builtIn.fontSized(unit))
    }

    @Test
    fun pixelSizeSnapsToWholeMultiples() {
        val sizing = SlotSizing(1f, 8f)
        assertEquals(16f, sizing.size(13f, unit))
        assertEquals(8f, sizing.size(4f, unit))
        assertEquals(8f, sizing.size(1f, unit))
        assertEquals(24f, sizing.size(20f, unit))
        assertNull(FontSizing.pixelSize(0f))

        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        copy("Minecraft/Minecraft-Bold.otf", fontsFolder.resolve("m2.otf"))
        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Pixel to FontSlotSpec("Minecraft", pixelSize = 8f)))

        val typography = fonts.applyTo(PolyTheme.MINECRAFT_DARK).typography
        assertEquals(16.sp, FontSizing.apply(typography.body, unit).fontSize)
        assertEquals(8.sp, FontSizing.apply(typography.body.copy(fontSize = 4.sp), unit).fontSize)
        assertSame(PolyTheme.POLYFROSTED_DARK, fonts.applyTo(PolyTheme.POLYFROSTED_DARK))
    }

    @Test
    fun pixelSizeSnapsTheRenderedPixelsAtEveryDensity() {
        val sizing = SlotSizing(1f, 8f)
        val adjusted = SlotSizing(1.25f, null)
        val densities = listOf(Density(1f), Density(1.25f), Density(2f), Density(1f, 1.5f), Density(1.5f, 1.25f))
        for (density in densities) {
            for (size in listOf(1f, 4f, 13f, 14f, 20f, 33f)) {
                val cells = with(density) { sizing.size(size, density).sp.toPx() } / 8f
                assertEquals(cells.roundToInt().toFloat(), cells, 0.001f, "$size at $density")
                assertTrue(cells > 0.999f, "$size at $density")
            }
            assertEquals(17.5f, adjusted.size(14f, density))
        }
        val scaled = Density(1.25f)
        assertEquals(16f, with(scaled) { sizing.size(14f, scaled).sp.toPx() }, 0.001f)

        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        copy("Minecraft/Minecraft-Bold.otf", fontsFolder.resolve("m2.otf"))
        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Pixel to FontSlotSpec("Minecraft", pixelSize = 8f)))
        val body = fonts.applyTo(PolyTheme.MINECRAFT_DARK).typography.body.copy(fontSize = 14.sp)
        assertEquals(16f, with(scaled) { body.fontSized(scaled).fontSize.toPx() }, 0.001f)
        assertEquals(16f, with(scaled) { FontSizing.apply(body, scaled).fontSize.toPx() }, 0.001f)
        assertEquals(16.sp, body.fontSized(unit).fontSize)
    }

    @Test
    fun pixelSizeSnapsTheFramebufferPixelsOnAScaledSurface() {
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Pixel to FontSlotSpec("Minecraft", pixelSize = 8f)))
        val body = fonts.applyTo(PolyTheme.MINECRAFT_DARK).typography.body
        val ratio = 1.25f
        DesignUi.host = object : PolyHost {
            override val surfaceRatio: Float get() = ratio
        }
        try {
            assertEquals(24f, FontSizing.apply(body.copy(fontSize = 16.sp), unit).fontSize.value * ratio, 0.001f)
            for (density in listOf(Density(1f), Density(1.25f), Density(2f), Density(1.5f, 1.25f))) {
                for (size in listOf(1f, 4f, 13f, 14f, 16f, 20f, 33f)) {
                    val framebuffer = with(density) { FontSizing.apply(body.copy(fontSize = size.sp), density).fontSize.toPx() } * ratio
                    val cells = framebuffer / 8f
                    assertEquals(cells.roundToInt().toFloat(), cells, 0.001f, "$size at $density")
                    assertTrue(cells > 0.999f, "$size at $density")
                }
            }
        } finally {
            DesignUi.host = PolyHost.Default
        }
    }

    @Test
    fun textWithoutASizeIsSizedAtTheDefaultTextSize() {
        poppinsInto(fontsFolder)
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        val fonts = FontLoader(fontsFolder).load(
            mapOf(FontSlot.Sans to FontSlotSpec("Poppins", sizeAdjust = 1.25f), FontSlot.Pixel to FontSlotSpec("Minecraft", pixelSize = 8f)),
        )

        val bold = TextStyle(fontFamily = fonts.family(FontSlot.Sans), fontWeight = FontWeight.Bold)
        assertEquals(17.5.sp, FontSizing.apply(bold, unit).fontSize)
        assertEquals(17.5.sp, bold.fontSized(unit).fontSize)
        assertEquals(16.sp, FontSizing.apply(TextStyle(fontFamily = fonts.family(FontSlot.Pixel)), unit).fontSize)
    }

    @Test
    fun fontsKeepTheThemesOwnTypographySizes() {
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        copy("JetBrainsMono/JetBrainsMonoVariable.ttf", fontsFolder.resolve("mono.ttf"))
        val base = PolyTheme.POLYFROSTED_DARK as UITheme
        val family = base.typography.family
        val plain = PolyTypography(family)
        val custom = PolyTypography(
            title = plain.title.copy(fontSize = 30.sp),
            heading = plain.heading.copy(fontSize = 21.sp),
            body = plain.body.copy(fontSize = 20.sp, fontWeight = FontWeight.Light, letterSpacing = 0.5.sp),
            label = plain.label.copy(fontSize = 17.sp),
            small = plain.small,
            caption = plain.caption,
            eyebrow = plain.eyebrow,
            mono = plain.mono.copy(fontSize = 9.sp),
            labelRegular = plain.label.copy(fontSize = 19.sp, fontWeight = FontWeight.Normal),
        )
        val theme = base.copy(typography = UITypography(family, custom))
        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Minecraft"), FontSlot.Mono to FontSlotSpec("JetBrains Mono")))
        val text = fonts.family(FontSlot.Sans)
        val mono = fonts.family(FontSlot.Mono)

        val typography = fonts.applyTo(theme).typography

        val before = styles(custom)
        val after = styles(typography)
        val families = listOf(text, text, text, text, text, text, text, mono, text, text, text, text, text, text, text, text, text)
        for (i in before.indices) assertEquals(before[i].copy(fontFamily = families[i]), after[i], "style $i")
        assertEquals(20.sp, typography.body.fontSize)
        assertEquals(FontWeight.Light, typography.body.fontWeight)
        assertEquals(19.sp, typography.labelRegular.fontSize)
        assertEquals(9.sp, typography.mono.fontSize)
    }

    @Test
    fun fontsKeepTheThemesExplicitMode() {
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Minecraft")))
        for (mode in listOf("dark", "light")) {
            val resolved = ThemeFile.parse("""{"format":1,"id":"moded","name":"Moded","style":"polyfrost","mode":"$mode"}""").resolve()
            val plain = resolved.toPolyThemeData() as UITheme
            val themed = resolved.toPolyThemeData(fonts) as UITheme
            assertNotSame(plain.typography.family, themed.typography.family)
            assertEquals(plain.explicitLightMode, themed.explicitLightMode, mode)
            val flipped = if (plain.isLight) Color.White else Color(0xFF202020)
            assertEquals(plain.isLight, PolyTheme.custom(themed, "moded-text", "Moded text") { textColor = flipped }.isLight, mode)
        }
    }

    @Test
    fun userPickBeatsTheThemeFontForThatSlot() {
        copy("Minecraft/Minecraft-Regular.otf", themeFolder.resolve("fonts/Theme.otf"))
        poppinsInto(fontsFolder)
        val loader = FontLoader(fontsFolder)
        val theme = mapOf(FontSlot.Sans to FontSlotSpec("Minecraft", files = listOf("fonts/Theme.otf")))

        val picked = loader.load(theme, mapOf(FontSlot.Sans to FontSlotSpec("Poppins")), themeFolder)
        val pick = picked.slots.getValue(FontSlot.Sans)
        assertEquals("Poppins", pick.familyName)
        assertTrue(pick.isOverride)
        assertEquals(FontSource.FontsFolder, pick.source)

        val missing = loader.load(theme, mapOf(FontSlot.Sans to FontSlotSpec("Not Installed")), themeFolder)
        val own = missing.slots.getValue(FontSlot.Sans)
        assertEquals("Minecraft", own.familyName)
        assertFalse(own.isOverride)
        assertEquals(FontSource.ThemeFolder, own.source)
        assertEquals(listOf("Not Installed"), missing.problems.map { it.family })
    }

    @Test
    fun textSlotFollowsTheThemeFont() {
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        poppinsInto(fontsFolder)
        val loader = FontLoader(fontsFolder)
        val sans = loader.load(mapOf(FontSlot.Sans to FontSlotSpec("Poppins")))
        val pixel = loader.load(mapOf(FontSlot.Pixel to FontSlotSpec("Minecraft")))
        val flatWithMinecraft = (PolyTheme.POLYFROSTED_DARK as UITheme).copy(typography = MinecraftTypography)
        val pixelWithPoppins = (PolyTheme.MINECRAFT_DARK as UITheme).copy(typography = (PolyTheme.POLYFROSTED_DARK as UITheme).typography)

        assertTrue(flatWithMinecraft.pixelFont)
        assertFalse(pixelWithPoppins.pixelFont)
        assertSame(flatWithMinecraft, sans.applyTo(flatWithMinecraft))
        assertEquals(pixel.family(FontSlot.Pixel), pixel.applyTo(flatWithMinecraft).fontFamily)
        assertSame(pixelWithPoppins, pixel.applyTo(pixelWithPoppins))
        assertEquals(sans.family(FontSlot.Sans), sans.applyTo(pixelWithPoppins).fontFamily)
    }

    @Test
    fun pixelFontFollowsTheDrawnText() {
        poppinsInto(fontsFolder)
        val loader = FontLoader(fontsFolder)
        val display = loader.load(mapOf(FontSlot.Display to FontSlotSpec("Poppins")))
        val pixel = loader.load(mapOf(FontSlot.Pixel to FontSlotSpec("Poppins")))
        val minecraft = PolyTheme.MINECRAFT_DARK as UITheme

        assertTrue(minecraft.pixelFont)
        assertFalse((PolyTheme.POLYFROSTED_DARK as UITheme).pixelFont)
        assertTrue((display.applyTo(minecraft) as UITheme).pixelFont)
        assertTrue((pixel.applyTo(minecraft) as UITheme).pixelFont)
    }

    @Test
    fun applyingFontsTwiceKeepsThePixelSlot() {
        poppinsInto(fontsFolder)
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Poppins"), FontSlot.Pixel to FontSlotSpec("Minecraft")))
        val pixel = fonts.family(FontSlot.Pixel)

        val once = fonts.applyTo(PolyTheme.MINECRAFT_DARK) as UITheme
        val twice = fonts.applyTo(once) as UITheme

        assertSame(pixel, once.fontFamily)
        assertTrue(once.pixelFont)
        assertSame(pixel, twice.fontFamily)
        assertTrue(twice.pixelFont)
        assertEquals(styles(once.typography), styles(twice.typography))
    }

    @Test
    fun sizeAdjustDoesNotRegisterTheFileAgain() {
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        val registered = ArrayList<String>()
        val library = FontLibrary { key, bytes, pixel ->
            registered += key
            FontManagerRegistrar.register(key, bytes, pixel)
        }
        val loader = FontLoader(fontsFolder, emptyList(), library)

        val adjusts = listOf(0.8f, 0.9f, 1.1f, 1.2f, 0.9f, 0.9f)
        val loads = adjusts.map { loader.load(mapOf(FontSlot.Sans to FontSlotSpec("Minecraft", sizeAdjust = it))) }

        assertEquals(1, registered.size)
        assertSame(loads[4].family(FontSlot.Sans), loads[5].family(FontSlot.Sans))
        val body = PolyTypography(FontFamily.Default).body
        val sizes = loads.map { FontSizing.apply(body.copy(fontFamily = it.family(FontSlot.Sans)), unit).fontSize }
        assertEquals(adjusts.map { (body.fontSize.value * it).sp }, sizes)
    }

    @Test
    fun pixelSlotIsPixelAlignedWithoutAPixelSize() {
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        poppinsInto(fontsFolder)
        val aligned = HashMap<String, Boolean>()
        val library = FontLibrary { key, bytes, pixel ->
            aligned[key] = pixel
            FontManagerRegistrar.register(key, bytes, pixel)
        }

        val fonts = FontLoader(fontsFolder, emptyList(), library)
            .load(mapOf(FontSlot.Pixel to FontSlotSpec("Minecraft"), FontSlot.Sans to FontSlotSpec("Poppins")))

        assertEquals(null, fonts.slots.getValue(FontSlot.Pixel).pixelSize)
        assertEquals(listOf(true), aligned.filterKeys { it.contains("m1.otf") }.values.toList())
        assertEquals(setOf(false), aligned.filterKeys { !it.contains("m1.otf") }.values.toSet())
    }

    @Test
    fun oneBrokenSlotKeepsTheOtherSlotsAndProblems() {
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        poppinsInto(fontsFolder)
        val library = FontLibrary { key, bytes, pixel ->
            check(!key.contains("m1.otf"))
            FontManagerRegistrar.register(key, bytes, pixel)
        }

        val fonts = FontLoader(fontsFolder, emptyList(), library).load(
            mapOf(
                FontSlot.Pixel to FontSlotSpec("Minecraft"),
                FontSlot.Sans to FontSlotSpec("Poppins"),
                FontSlot.Mono to FontSlotSpec("Missing Mono"),
            ),
        )

        assertEquals("Poppins", fonts.slots.getValue(FontSlot.Sans).familyName)
        assertNull(fonts.family(FontSlot.Pixel))
        assertEquals(
            listOf(FontSlot.Mono to FontProblemReason.FamilyNotFound, FontSlot.Pixel to FontProblemReason.Unreadable),
            fonts.problems.map { it.slot to it.reason }.sortedBy { it.first.ordinal },
        )
    }

    @Test
    fun builtInThemesAreUnchangedWithoutFonts() {
        val missing = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Not Installed")))
        for (theme in PolyTheme.builtIn()) {
            assertSame(theme, LoadedFonts.None.applyTo(theme), theme.name)
            assertSame(theme, missing.applyTo(theme), theme.name)
            assertEquals(styles(PolyTypography(theme.fontFamily)), styles(theme.typography), theme.name)
            for (style in styles(theme.typography)) assertSame(style, FontSizing.apply(style, unit), theme.name)
        }

        val resolved = ThemeFile.parse("""{"format":1,"id":"plain","name":"Plain","style":"polyfrost","mode":"dark"}""").resolve()
        assertEquals(styles(resolved.toPolyThemeData().typography), styles(resolved.toPolyThemeData(LoadedFonts.None).typography))
        assertEquals(resolved.toUiTheme().fontFamily, resolved.toUiTheme(LoadedFonts.None).fontFamily)
    }

    @Test
    fun resolvedThemesUseTheLoadedFamilies() {
        poppinsInto(fontsFolder)
        copy("JetBrainsMono/JetBrainsMonoVariable.ttf", fontsFolder.resolve("mono.ttf"))
        val resolved = ThemeFile.parse("""{"format":1,"id":"fonts","name":"Fonts","style":"polyfrost","mode":"dark"}""").resolve()
        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Display to FontSlotSpec("Poppins"), FontSlot.Mono to FontSlotSpec("JetBrains Mono")))

        val typography = resolved.toPolyThemeData(fonts).typography
        assertEquals(fonts.family(FontSlot.Display), typography.title.fontFamily)
        assertEquals(fonts.family(FontSlot.Display), typography.display.fontFamily)
        assertEquals(fonts.family(FontSlot.Mono), typography.mono.fontFamily)
        assertEquals(resolved.toPolyThemeData().typography.body, typography.body)
    }

    @Test
    fun reloadingUnchangedFilesDoesNotParseThemAgain() {
        poppinsInto(fontsFolder)
        val registered = ArrayList<String>()
        val library = FontLibrary { key, bytes, pixel ->
            registered += key
            FontManagerRegistrar.register(key, bytes, pixel)
        }
        val loader = FontLoader(fontsFolder, emptyList(), library)
        val spec = mapOf(FontSlot.Sans to FontSlotSpec("Poppins"))

        val first = loader.load(spec)
        assertEquals(8, registered.size)
        val second = loader.load(spec)
        assertEquals(8, registered.size)
        assertEquals(first.family(FontSlot.Sans), second.family(FontSlot.Sans))

        val touched = fontsFolder.resolve("face0.ttf")
        Files.setLastModifiedTime(touched, FileTime.fromMillis(Files.getLastModifiedTime(touched).toMillis() + 60_000))
        loader.load(spec)
        assertEquals(9, registered.size)
    }

    @Test
    fun displayFontCoversTitlesAndHeadings() {
        poppinsInto(fontsFolder)
        val resolved = ThemeFile.parse("""{"format":1,"id":"headings","name":"Headings","style":"polyfrost","mode":"dark"}""").resolve()
        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Display to FontSlotSpec("Poppins")))
        val display = fonts.family(FontSlot.Display)

        val typography = resolved.toPolyThemeData(fonts).typography

        assertNotNull(display)
        assertEquals(display, typography.title.fontFamily)
        assertEquals(display, typography.heading.fontFamily)
        assertEquals(display, typography.headingMedium.fontFamily)
        assertEquals(resolved.toPolyThemeData().typography.body, typography.body)
    }

    @Test
    fun listedFacesCanBeRegisteredByKey() {
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("listed.otf"))
        val registered = ArrayList<String>()
        val library = FontLibrary { key, bytes, pixel ->
            registered += key
            FontManagerRegistrar.register(key, bytes, pixel)
        }
        val loader = FontLoader(fontsFolder, emptyList(), library)
        val face = loader.families().single().faces.single()
        assertEquals(emptyList<String>(), registered)

        assertTrue(loader.register(face))
        assertTrue(loader.register(face))

        assertEquals(listOf(face.key), registered)
        assertNotNull(FontManager.fontData(face.key))
    }

    @Test
    fun changedRefusedOrMissingFacesAreNotRegistered() {
        val file = copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("listed.otf"))
        val refused = FontLoader(fontsFolder, emptyList(), FontLibrary { _, _, _ -> false })
        assertFalse(refused.register(refused.families().single().faces.single()))

        val loader = FontLoader(fontsFolder, emptyList(), FontLibrary { _, _, _ -> true })
        val face = loader.families().single().faces.single()
        Files.setLastModifiedTime(file, FileTime.fromMillis(Files.getLastModifiedTime(file).toMillis() + 60_000))
        assertFalse(loader.register(face))

        Files.delete(file)
        assertFalse(loader.register(face))
    }

    @Test
    fun bundledFamiliesAreFoundByNameWithoutChangingBuiltInThemes() {
        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Minecraft", sizeAdjust = 1.25f), FontSlot.Display to FontSlotSpec("poppins")))
        val sans = fonts.slots.getValue(FontSlot.Sans)
        val display = fonts.slots.getValue(FontSlot.Display)

        assertEquals(emptyList<String?>(), fonts.problems.map { it.family })
        assertEquals("Minecraft", sans.familyName)
        assertEquals(FontSource.Bundled, sans.source)
        assertEquals(MinecraftTypography.family, sans.family)
        assertNotSame(MinecraftTypography.family, sans.family)
        assertEquals("Poppins", display.familyName)
        assertEquals((PolyTheme.POLYFROSTED_DARK as UITheme).typography.family, display.family)
        assertEquals(17.5.sp, fonts.applyTo(PolyTheme.POLYFROSTED_DARK).typography.body.fontSized(unit).fontSize)
        for (theme in PolyTheme.builtIn()) {
            assertSame(theme, LoadedFonts.None.applyTo(theme), theme.name)
            for (style in styles(theme.typography)) assertSame(style, FontSizing.apply(style, unit), theme.name)
        }
    }
}
