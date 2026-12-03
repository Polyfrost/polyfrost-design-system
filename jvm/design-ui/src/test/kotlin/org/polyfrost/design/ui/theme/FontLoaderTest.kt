@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.theme

import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.sp
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertNull
import org.junit.jupiter.api.Assertions.assertSame
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import org.junit.jupiter.api.io.TempDir
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.fonts.FontLibrary
import org.polyfrost.design.ui.internal.fonts.FontManagerRegistrar
import org.polyfrost.design.ui.internal.fonts.FontSizing
import org.polyfrost.design.ui.internal.fonts.SlotSizing
import org.polyfrost.design.ui.internal.themes.MinecraftTypography
import org.polyfrost.design.ui.internal.themes.UITheme
import java.nio.ByteBuffer
import java.nio.charset.StandardCharsets
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.Paths
import java.nio.file.StandardCopyOption
import java.nio.file.StandardOpenOption
import java.nio.file.attribute.FileTime
import kotlin.random.Random

class FontLoaderTest {
    @TempDir
    lateinit var dir: Path

    private val repoFonts: Path = Paths.get("../../fonts")

    private val fontsFolder: Path get() = dir.resolve("fonts")

    private val themeFolder: Path get() = dir.resolve("theme")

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

        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Poppins", fallback = listOf("Minecraft"))))

        assertEquals("Minecraft", fonts.slots.getValue(FontSlot.Sans).familyName)
        assertEquals(listOf(FontProblemReason.Unreadable to "Damaged.ttf"), fonts.problems.map { it.reason to it.file })
    }

    @Test
    fun unsupportedExtensionsAreIgnored() {
        copy("Poppins/Poppins-Regular.ttf", fontsFolder.resolve("Poppins.woff2"))
        copy("Poppins/Poppins-Regular.ttf", themeFolder.resolve("fonts/Poppins.woff"))
        val loader = FontLoader(fontsFolder)

        val fonts = loader.load(mapOf(FontSlot.Sans to FontSlotSpec("Poppins", files = listOf("fonts/Poppins.woff"))), themeFolder = themeFolder)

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

        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Poppins", files = listOf("../escape.ttf"))), themeFolder = themeFolder)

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
        assertEquals(17.5.sp, FontSizing.apply(typography.body).fontSize)
        assertEquals(22.5.sp, FontSizing.apply(typography.title).fontSize)
        assertEquals(16.25.sp, FontSizing.apply(typography.body.copy(fontSize = 13.sp)).fontSize)
        assertEquals(12.sp, FontSizing.apply(typography.mono).fontSize)
        assertEquals(10.5.sp, FontSizing.apply(small.applyTo(PolyTheme.POLYFROSTED_DARK).typography.body).fontSize)
    }

    @Test
    fun pixelSizeSnapsToWholeMultiples() {
        val sizing = SlotSizing(1f, 8f)
        assertEquals(16f, sizing.size(13f))
        assertEquals(8f, sizing.size(4f))
        assertEquals(8f, sizing.size(1f))
        assertEquals(24f, sizing.size(20f))
        assertNull(FontSizing.pixelSize(0f))

        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        copy("Minecraft/Minecraft-Bold.otf", fontsFolder.resolve("m2.otf"))
        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Pixel to FontSlotSpec("Minecraft", pixelSize = 8f)))

        val typography = fonts.applyTo(PolyTheme.MINECRAFT_DARK).typography
        assertEquals(16.sp, FontSizing.apply(typography.body).fontSize)
        assertEquals(8.sp, FontSizing.apply(typography.body.copy(fontSize = 4.sp)).fontSize)
        assertSame(PolyTheme.POLYFROSTED_DARK, fonts.applyTo(PolyTheme.POLYFROSTED_DARK))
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
        assertFalse((pixel.applyTo(minecraft) as UITheme).pixelFont)
    }

    @Test
    fun builtInThemesAreUnchangedWithoutFonts() {
        val missing = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Not Installed")))
        for (theme in PolyTheme.builtIn()) {
            assertSame(theme, LoadedFonts.None.applyTo(theme), theme.name)
            assertSame(theme, missing.applyTo(theme), theme.name)
            assertEquals(styles(PolyTypography(theme.fontFamily)), styles(theme.typography), theme.name)
            for (style in styles(theme.typography)) assertSame(style, FontSizing.apply(style), theme.name)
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
}
