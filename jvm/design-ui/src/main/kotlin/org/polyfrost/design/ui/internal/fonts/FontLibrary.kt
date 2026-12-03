@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.fonts

import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import org.polyfrost.compose.backend.PolyFontSource
import org.polyfrost.compose.render.FontManager
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.theme.FontFace
import org.polyfrost.design.ui.theme.FontFamilyInfo
import org.polyfrost.design.ui.theme.FontProblem
import org.polyfrost.design.ui.theme.FontProblemReason
import org.polyfrost.design.ui.theme.FontSlot
import org.polyfrost.design.ui.theme.FontSlotSpec
import org.polyfrost.design.ui.theme.FontSource
import org.polyfrost.design.ui.theme.LoadedFont
import org.polyfrost.design.ui.theme.LoadedFonts
import java.io.IOException
import java.io.UncheckedIOException
import java.nio.ByteBuffer
import java.nio.channels.SeekableByteChannel
import java.nio.file.Files
import java.nio.file.InvalidPathException
import java.nio.file.Path
import java.nio.file.StandardOpenOption
import java.nio.file.attribute.BasicFileAttributes
import java.util.Locale
import java.util.concurrent.ConcurrentHashMap

internal fun interface FontRegistrar {
    fun register(key: String, bytes: ByteArray, pixelAligned: Boolean): Boolean
}

internal object FontManagerRegistrar : FontRegistrar {
    override fun register(key: String, bytes: ByteArray, pixelAligned: Boolean): Boolean {
        if (FontManager.fontData(key) != null) return true
        return try {
            FontManager.register(key, bytes, pixelAligned)
            true
        } catch (_: RuntimeException) {
            false
        }
    }
}

internal data class FileKey(val path: String, val size: Long, val modified: Long)

internal class ScannedFile(val path: Path, val label: String, val key: FileKey, val info: FaceInfo) {
    fun face(): FontFace = FontFace(path, info.family, info.renderWeight, info.italic, info.axis?.let { it.min..it.max })
}

internal class FontLibrary(private val registrar: FontRegistrar = FontManagerRegistrar) {
    private val parsed = ConcurrentHashMap<FileKey, Parsed>()
    private val validated = ConcurrentHashMap<String, Boolean>()

    fun load(
        theme: Map<FontSlot, FontSlotSpec>,
        overrides: Map<FontSlot, FontSlotSpec>,
        themeFolder: Path?,
        fontsFolder: Path?,
        systemFolders: List<Path>,
    ): LoadedFonts {
        val problems = ArrayList<FontProblem>()
        val loaded = LinkedHashMap<FontSlot, LoadedFont>()
        val folders = Folders(lazy { scan(fontsFolder) }, lazy { systemFolders.flatMap { scan(it) } })
        for (slot in FontSlot.entries) {
            val picked = overrides[slot]?.let { resolve(slot, it, fontsFolder, folders, true, problems) }
            val font = picked ?: theme[slot]?.let { resolve(slot, it, themeFolder, folders, false, problems) }
            if (font != null) loaded[slot] = font
        }
        return LoadedFonts(loaded, problems)
    }

    fun families(folders: List<Path>): List<FontFamilyInfo> =
        folders.flatMap { scan(it) }
            .groupBy { normalize(it.info.family) }
            .values
            .map { group -> FontFamilyInfo(group.first().info.family, group.map { it.face() }.sortedWith(compareBy<FontFace> { it.weight }.thenBy { it.italic })) }
            .sortedBy { it.name.lowercase(Locale.ROOT) }

    private class Folders(val fonts: Lazy<List<ScannedFile>>, val system: Lazy<List<ScannedFile>>)

    private sealed interface Examined {
        class Found(val file: ScannedFile) : Examined

        class Failed(val reason: FontProblemReason) : Examined
    }

    private class Parsed(val info: FaceInfo?)

    private fun resolve(
        slot: FontSlot,
        spec: FontSlotSpec,
        base: Path?,
        folders: Folders,
        userPick: Boolean,
        problems: MutableList<FontProblem>,
    ): LoadedFont? {
        val sizing = FontSizing.sizing(spec)
        if (spec.files.isNotEmpty()) {
            val files = spec.files.mapNotNull { file(slot, spec.family, it, base, problems) }
            val source = if (userPick) FontSource.FontsFolder else FontSource.ThemeFolder
            build(slot, spec.family, files, sizing, source, false, userPick, problems)?.let { return it }
        }
        val names = (listOf(spec.family) + spec.fallback).filter { it.isNotBlank() }.distinctBy { normalize(it) }
        for ((index, name) in names.withIndex()) {
            var matched = false
            for ((source, files) in listOf(FontSource.FontsFolder to folders.fonts, FontSource.SystemFonts to folders.system)) {
                val matches = match(files.value, name)
                if (matches.isEmpty()) continue
                matched = true
                build(slot, name, matches, sizing, source, index > 0, userPick, problems)?.let { return it }
            }
            if (!matched) problems += FontProblem(slot, FontProblemReason.FamilyNotFound, name, null)
        }
        return null
    }

    private fun file(slot: FontSlot, family: String, relative: String, base: Path?, problems: MutableList<FontProblem>): ScannedFile? {
        fun fail(reason: FontProblemReason): ScannedFile? {
            problems += FontProblem(slot, reason, family, relative)
            return null
        }
        if (!isFontName(relative)) return fail(FontProblemReason.UnsupportedType)
        if (base == null) return fail(FontProblemReason.Missing)
        val path = try {
            base.resolve(relative).normalize()
        } catch (_: InvalidPathException) {
            return fail(FontProblemReason.Missing)
        }
        if (!inside(base, path)) return fail(FontProblemReason.OutsideFolder)
        return when (val examined = examine(path, relative)) {
            is Examined.Found -> examined.file
            is Examined.Failed -> fail(examined.reason)
        }
    }

    private fun build(
        slot: FontSlot,
        name: String,
        files: List<ScannedFile>,
        sizing: SlotSizing,
        source: FontSource,
        fallback: Boolean,
        userPick: Boolean,
        problems: MutableList<FontProblem>,
    ): LoadedFont? {
        val suffix = if (sizing.isIdentity) "" else "|adjust=${sizing.adjust}|pixel=${sizing.pixelSize}"
        val pixel = sizing.pixelSize != null
        val seen = HashSet<Pair<Int, Boolean>>()
        val fonts = ArrayList<Font>()
        val faces = ArrayList<FontFace>()
        for (file in files) {
            val info = file.info
            val face = info.renderWeight to info.italic
            if (face in seen) continue
            val key = "design-ui:${file.key.path}|${file.key.size}|${file.key.modified}$suffix"
            if (!validate(file.path, key, pixel)) {
                problems += FontProblem(slot, FontProblemReason.Unreadable, name, file.label)
                continue
            }
            seen += face
            val path = file.path
            val style = if (info.italic) FontStyle.Italic else FontStyle.Normal
            fonts += PolyFontSource(key, { Files.readAllBytes(path) }, FontWeight(info.renderWeight), style)
            faces += file.face()
        }
        if (fonts.isEmpty()) return null
        val family = FontFamily(fonts)
        FontSizing.register(family, sizing)
        return LoadedFont(slot, family, name, source, fallback, userPick, faces, sizing.adjust, sizing.pixelSize)
    }

    private fun validate(path: Path, key: String, pixel: Boolean): Boolean = validated.getOrPut(key) {
        val bytes = try {
            Files.readAllBytes(path)
        } catch (_: IOException) {
            null
        } catch (_: SecurityException) {
            null
        }
        bytes != null && bytes.size <= MAX_FILE_BYTES && registrar.register(key, bytes, pixel)
    }

    private fun match(files: List<ScannedFile>, family: String): List<ScannedFile> {
        val wanted = normalize(family)
        val byName = files.filter { file -> file.info.names.any { normalize(it) == wanted } }
        if (byName.isNotEmpty()) return byName
        return files.filter { normalize(it.path.fileName.toString().substringBeforeLast('.')) == wanted }
    }

    private fun scan(folder: Path?): List<ScannedFile> {
        if (folder == null) return emptyList()
        val paths = try {
            if (!Files.isDirectory(folder)) return emptyList()
            Files.walk(folder, MAX_DEPTH).use { stream ->
                stream.filter { isFontName(it.fileName?.toString() ?: "") }.sorted().toList()
            }
        } catch (_: IOException) {
            return emptyList()
        } catch (_: UncheckedIOException) {
            return emptyList()
        } catch (_: SecurityException) {
            return emptyList()
        }
        return paths.mapNotNull { path -> (examine(path, folder.relativize(path).toString()) as? Examined.Found)?.file }
    }

    private fun examine(path: Path, label: String): Examined {
        val attributes = try {
            Files.readAttributes(path, BasicFileAttributes::class.java)
        } catch (_: IOException) {
            return Examined.Failed(FontProblemReason.Missing)
        } catch (_: SecurityException) {
            return Examined.Failed(FontProblemReason.Missing)
        }
        if (!attributes.isRegularFile) return Examined.Failed(FontProblemReason.Missing)
        val size = attributes.size()
        if (size > MAX_FILE_BYTES) return Examined.Failed(FontProblemReason.TooLarge)
        val id = try {
            path.toAbsolutePath().toUri().toString()
        } catch (_: RuntimeException) {
            path.toAbsolutePath().toString()
        }
        val key = FileKey(id, size, attributes.lastModifiedTime().toMillis())
        val info = parsed.getOrPut(key) { Parsed(readInfo(path, size)) }.info ?: return Examined.Failed(FontProblemReason.Unreadable)
        return Examined.Found(ScannedFile(path, label, key, info))
    }

    private fun readInfo(path: Path, size: Long): FaceInfo? = try {
        Files.newByteChannel(path, StandardOpenOption.READ).use { channel ->
            FontFileReader.parse { offset, length -> readAt(channel, size, offset, length) }
        }
    } catch (_: IOException) {
        null
    } catch (_: SecurityException) {
        null
    }

    private fun readAt(channel: SeekableByteChannel, size: Long, offset: Long, length: Int): ByteArray? {
        if (offset < 0 || length < 0 || offset + length > size) return null
        val buffer = ByteBuffer.allocate(length)
        channel.position(offset)
        while (buffer.hasRemaining()) {
            if (channel.read(buffer) < 0) return null
        }
        return buffer.array()
    }

    private fun inside(base: Path, path: Path): Boolean {
        if (!path.toAbsolutePath().normalize().startsWith(base.toAbsolutePath().normalize())) return false
        return try {
            path.toRealPath().startsWith(base.toRealPath())
        } catch (_: IOException) {
            true
        }
    }

    companion object {
        const val MAX_FILE_BYTES: Long = 10L * 1024 * 1024
        private const val MAX_DEPTH = 4

        fun isFontName(name: String): Boolean {
            val lower = name.lowercase(Locale.ROOT)
            return lower.endsWith(".ttf") || lower.endsWith(".otf")
        }

        fun normalize(name: String): String = name.lowercase(Locale.ROOT).filter { it.isLetterOrDigit() }
    }
}
