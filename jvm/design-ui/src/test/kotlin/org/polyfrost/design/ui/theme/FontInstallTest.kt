@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.theme

import org.junit.jupiter.api.Assertions.assertArrayEquals
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertNotNull
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import org.junit.jupiter.api.io.TempDir
import org.polyfrost.compose.render.FontManager
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.fonts.FontLibrary
import org.polyfrost.design.ui.internal.fonts.FontManagerRegistrar
import java.net.URI
import java.nio.ByteBuffer
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.Paths
import java.nio.file.StandardCopyOption
import java.nio.file.StandardOpenOption
import kotlin.random.Random

class FontInstallTest {
    @TempDir
    lateinit var dir: Path

    private val repoFonts: Path = Paths.get("../../fonts")

    private val fontsFolder: Path get() = dir.resolve("fonts")

    private val drops: Path get() = dir.resolve("drops")

    private fun copy(source: String, target: Path): Path {
        Files.createDirectories(target.parent)
        return Files.copy(repoFonts.resolve(source), target, StandardCopyOption.REPLACE_EXISTING)
    }

    private fun folderFiles(): List<String> =
        if (!Files.isDirectory(fontsFolder)) emptyList() else Files.list(fontsFolder).use { files -> files.map { it.fileName.toString() }.sorted().toList() }

    private fun installed(result: FontInstall): FontInstall.Installed {
        assertTrue(result is FontInstall.Installed, (result as? FontInstall.Failed)?.message)
        return result as FontInstall.Installed
    }

    private fun failed(result: FontInstall): FontInstall.Failed {
        assertTrue(result is FontInstall.Failed, "Expected a failure but the font was installed")
        return result as FontInstall.Failed
    }

    @Test
    fun installCopiesTheFontAndListsItsFamily() {
        val source = copy("Minecraft/Minecraft-Regular.otf", drops.resolve("Minecraft-Regular.otf"))
        val loader = FontLoader(fontsFolder)
        assertEquals(emptyList<String>(), loader.families().map { it.name })

        val result = installed(loader.install(source))

        assertEquals(fontsFolder.resolve("Minecraft-Regular.otf"), result.file)
        assertEquals("Minecraft", result.family)
        assertArrayEquals(Files.readAllBytes(source), Files.readAllBytes(result.file))
        assertEquals(listOf("Minecraft-Regular.otf"), folderFiles())
        assertEquals(listOf("Minecraft"), loader.families().map { it.name })
        assertEquals("Minecraft", loader.load(mapOf(FontSlot.Sans to FontSlotSpec("Minecraft"))).slots.getValue(FontSlot.Sans).familyName)
    }

    @Test
    fun extensionCaseDoesNotMatter() {
        val source = copy("Minecraft/Minecraft-Regular.otf", drops.resolve("MC.OTF"))

        val result = installed(FontLoader(fontsFolder).install(source))

        assertEquals(fontsFolder.resolve("MC.OTF"), result.file)
    }

    @Test
    fun sameContentIsNotCopiedAgain() {
        val loader = FontLoader(fontsFolder)
        val first = installed(loader.install(copy("Poppins/Poppins-Regular.ttf", drops.resolve("Poppins-Regular.ttf"))))

        val again = installed(loader.install(copy("Poppins/Poppins-Regular.ttf", drops.resolve("Renamed.ttf"))))
        val itself = installed(loader.install(first.file))

        assertEquals(first.file, again.file)
        assertEquals(first.file, itself.file)
        assertEquals(listOf("Poppins-Regular.ttf"), folderFiles())
    }

    @Test
    fun nameTakenByDifferentContentGetsANumber() {
        copy("Poppins/Poppins-Regular.ttf", fontsFolder.resolve("Font.ttf"))
        val loader = FontLoader(fontsFolder)

        val second = installed(loader.install(copy("Poppins/Poppins-Bold.ttf", drops.resolve("a/Font.ttf"))))
        val third = installed(loader.install(copy("Poppins/Poppins-Italic.ttf", drops.resolve("b/Font.ttf"))))

        assertEquals(fontsFolder.resolve("Font (2).ttf"), second.file)
        assertEquals(fontsFolder.resolve("Font (3).ttf"), third.file)
        assertEquals(listOf("Font (2).ttf", "Font (3).ttf", "Font.ttf"), folderFiles())
        assertEquals(3, loader.families().single { it.name == "Poppins" }.faces.size)
    }

    @Test
    fun otherFileTypesAreRefused() {
        val source = copy("Poppins/Poppins-Regular.ttf", drops.resolve("Poppins.woff2"))

        val result = failed(FontLoader(fontsFolder).install(source))

        assertEquals(FontProblemReason.UnsupportedType, result.reason)
        assertEquals("Poppins.woff2 isn't a TTF, OTF or TTC font.", result.message)
        assertEquals(emptyList<String>(), folderFiles())
    }

    @Test
    fun fileOverTheCapIsRefused() {
        val big = drops.resolve("Big.ttf")
        Files.createDirectories(drops)
        Files.newByteChannel(big, StandardOpenOption.CREATE_NEW, StandardOpenOption.WRITE, StandardOpenOption.SPARSE).use {
            it.position(11L * 1024 * 1024 - 1).write(ByteBuffer.wrap(byteArrayOf(0)))
        }

        val result = failed(FontLoader(fontsFolder).install(big))

        assertEquals(FontProblemReason.TooLarge, result.reason)
        assertEquals("Big.ttf is over 10 MB.", result.message)
        assertEquals(emptyList<String>(), folderFiles())
    }

    @Test
    fun bytesThatAreNotAFontAreRefused() {
        val broken = drops.resolve("Broken.ttf")
        Files.createDirectories(drops)
        Files.write(broken, Random(7).nextBytes(4096))

        val result = failed(FontLoader(fontsFolder).install(broken))

        assertEquals(FontProblemReason.Unreadable, result.reason)
        assertEquals("Broken.ttf isn't a working font.", result.message)
        assertEquals(emptyList<String>(), folderFiles())
    }

    @Test
    fun fontTheRendererRefusesIsNotKept() {
        val source = copy("Minecraft/Minecraft-Regular.otf", drops.resolve("Minecraft-Regular.otf"))
        val loader = FontLoader(fontsFolder, emptyList(), FontLibrary { _, _, _ -> false })

        val result = failed(loader.install(source))

        assertEquals(FontProblemReason.Unreadable, result.reason)
        assertEquals(emptyList<String>(), folderFiles())
    }

    @Test
    fun missingSourceIsReported() {
        val result = failed(FontLoader(fontsFolder).install(drops.resolve("Gone.ttf")))

        assertEquals(FontProblemReason.Missing, result.reason)
        assertEquals("Can't find Gone.ttf.", result.message)
    }

    @Test
    fun noFontsFolderFails() {
        val source = copy("Minecraft/Minecraft-Regular.otf", drops.resolve("Minecraft-Regular.otf"))

        val result = failed(FontLoader(null).install(source))

        assertEquals(FontProblemReason.CannotSave, result.reason)
        assertEquals("There's no fonts folder.", result.message)
    }

    @Test
    fun loadedFacesAreRegisteredUnderTheirKey() {
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("m1.otf"))
        copy("Poppins/Poppins-Regular.ttf", fontsFolder.resolve("p.ttf"))
        val registered = HashSet<String>()
        val library = FontLibrary { key, bytes, pixel ->
            registered += key
            FontManagerRegistrar.register(key, bytes, pixel)
        }

        val fonts = FontLoader(fontsFolder, emptyList(), library)
            .load(mapOf(FontSlot.Pixel to FontSlotSpec("Minecraft"), FontSlot.Sans to FontSlotSpec("Poppins")))

        val faces = fonts.slots.values.flatMap { it.faces }
        assertEquals(2, faces.size)
        for (face in faces) {
            assertFalse(face.key.isEmpty())
            assertTrue(face.key in registered, face.key)
            assertNotNull(FontManager.fontData(face.key))
        }
        val pixel = fonts.slots.getValue(FontSlot.Pixel).faces.single().key
        val sans = fonts.slots.getValue(FontSlot.Sans).faces.single().key
        assertTrue(pixel != sans)
    }

    @Test
    fun fileThatAppearsDuringInstallIsNotReplaced() {
        val source = copy("Minecraft/Minecraft-Regular.otf", drops.resolve("Minecraft-Regular.otf"))
        val planted = byteArrayOf(1, 2, 3)
        var plantedAt: Path? = null
        val library = FontLibrary { key, bytes, pixel ->
            if (plantedAt == null) {
                val target = Paths.get(URI(key.removePrefix("design-ui:").substringBefore('|')))
                Files.write(target, planted, StandardOpenOption.CREATE_NEW)
                plantedAt = target
            }
            FontManagerRegistrar.register(key, bytes, pixel)
        }

        val result = installed(FontLoader(fontsFolder, emptyList(), library).install(source))

        assertEquals(fontsFolder.resolve("Minecraft-Regular.otf"), plantedAt)
        assertArrayEquals(planted, Files.readAllBytes(fontsFolder.resolve("Minecraft-Regular.otf")))
        assertEquals(fontsFolder.resolve("Minecraft-Regular (2).otf"), result.file)
        assertArrayEquals(Files.readAllBytes(source), Files.readAllBytes(result.file))
        assertEquals(listOf("Minecraft-Regular (2).otf", "Minecraft-Regular.otf"), folderFiles())
    }
}
