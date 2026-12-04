@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.theme

import org.junit.jupiter.api.Assertions.assertArrayEquals
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertNull
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Assumptions.assumeTrue
import org.junit.jupiter.api.Test
import org.junit.jupiter.api.io.TempDir
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.fonts.FontLibrary
import java.io.IOException
import java.nio.ByteBuffer
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.Paths
import java.nio.file.StandardCopyOption
import java.nio.file.StandardOpenOption
import java.nio.file.attribute.AclEntry
import java.nio.file.attribute.AclEntryPermission
import java.nio.file.attribute.AclEntryType
import java.nio.file.attribute.AclFileAttributeView
import java.nio.file.attribute.PosixFileAttributeView

class FontFilesTest {
    @TempDir
    lateinit var dir: Path

    private val repoFonts: Path = Paths.get("../../fonts")

    private val fontsFolder: Path get() = dir.resolve("fonts")

    private val themeFolder: Path get() = dir.resolve("theme")

    private fun copy(source: String, target: Path): Path {
        Files.createDirectories(target.parent)
        return Files.copy(repoFonts.resolve(source), target, StandardCopyOption.REPLACE_EXISTING)
    }

    private fun denyRead(path: Path): () -> Unit {
        val restore = denyAcl(path) ?: denyPosix(path)
        val blocked = try {
            if (Files.isDirectory(path)) {
                Files.list(path).use { it.count() }
            } else {
                Files.readAllBytes(path)
            }
            false
        } catch (_: IOException) {
            true
        }
        if (!blocked) restore()
        assumeTrue(blocked)
        return restore
    }

    private fun denyAcl(path: Path): (() -> Unit)? {
        val acl = Files.getFileAttributeView(path, AclFileAttributeView::class.java) ?: return null
        val original = acl.acl
        val deny = AclEntry.newBuilder()
            .setType(AclEntryType.DENY)
            .setPrincipal(acl.owner)
            .setPermissions(AclEntryPermission.READ_DATA)
            .build()
        acl.acl = listOf(deny) + original
        return { acl.acl = original }
    }

    private fun denyPosix(path: Path): () -> Unit {
        assumeTrue(Files.getFileAttributeView(path, PosixFileAttributeView::class.java) != null)
        val original = Files.getPosixFilePermissions(path)
        Files.setPosixFilePermissions(path, emptySet())
        return { Files.setPosixFilePermissions(path, original) }
    }

    @Test
    fun readingStopsAtTheSizeCap() {
        val big = dir.resolve("Big.ttf")
        Files.newByteChannel(big, StandardOpenOption.CREATE_NEW, StandardOpenOption.WRITE, StandardOpenOption.SPARSE).use {
            it.position(3L * 1024 * 1024 * 1024).write(ByteBuffer.wrap(byteArrayOf(0)))
        }
        val small = copy("Minecraft/Minecraft-Regular.otf", dir.resolve("small.otf"))

        assertNull(FontLibrary.readCapped(big))
        assertArrayEquals(Files.readAllBytes(small), FontLibrary.readCapped(small))
    }

    @Test
    fun unreadableSubfolderIsSkippedAndTheRestIsScanned() {
        copy("Minecraft/Minecraft-Regular.otf", fontsFolder.resolve("a/m1.otf"))
        copy("Poppins/Poppins-Regular.ttf", fontsFolder.resolve("b/p.ttf"))
        copy("JetBrainsMono/JetBrainsMonoVariable.ttf", fontsFolder.resolve("c/mono.ttf"))
        val restore = denyRead(fontsFolder.resolve("b"))
        try {
            val loader = FontLoader(fontsFolder)

            assertEquals(listOf("JetBrains Mono", "Minecraft"), loader.families().map { it.name })
            assertEquals("Minecraft", loader.load(mapOf(FontSlot.Sans to FontSlotSpec("Minecraft"))).slots.getValue(FontSlot.Sans).familyName)
        } finally {
            restore()
        }
    }

    @Test
    fun fileThatCouldNotBeReadIsTriedAgainOnTheNextLoad() {
        val file = copy("Minecraft/Minecraft-Regular.otf", themeFolder.resolve("fonts/Theme.otf"))
        val loader = FontLoader(fontsFolder)
        val spec = mapOf(FontSlot.Sans to FontSlotSpec("Theme", files = listOf("fonts/Theme.otf")))

        val restore = denyRead(file)
        val blocked = try {
            loader.load(spec, themeFolder = themeFolder)
        } finally {
            restore()
        }
        assertNull(blocked.family(FontSlot.Sans))
        assertEquals(FontProblemReason.Unreadable, blocked.problems.first().reason)

        val retried = loader.load(spec, themeFolder = themeFolder)
        assertEquals(emptyList<FontProblem>(), retried.problems)
        assertEquals("Theme", retried.slots.getValue(FontSlot.Sans).familyName)
    }

    @Test
    fun containmentFailsClosedWhenTheRealPathCannotBeRead() {
        val base = Files.createDirectories(themeFolder)
        val file = copy("Minecraft/Minecraft-Regular.otf", base.resolve("fonts/Theme.otf"))

        assertTrue(FontLibrary.inside(base, file))
        assertFalse(FontLibrary.inside(base, file) { throw IOException("blocked") })
        assertFalse(FontLibrary.inside(base, base.resolve("fonts/Gone.otf")))
    }

    @Test
    fun missingThemeFileIsReportedAsMissing() {
        Files.createDirectories(themeFolder)

        val fonts = FontLoader(fontsFolder).load(mapOf(FontSlot.Sans to FontSlotSpec("Gone", files = listOf("fonts/Gone.otf"))), themeFolder = themeFolder)

        assertEquals(FontProblemReason.Missing to "fonts/Gone.otf", fonts.problems.first().let { it.reason to it.file })
    }
}
