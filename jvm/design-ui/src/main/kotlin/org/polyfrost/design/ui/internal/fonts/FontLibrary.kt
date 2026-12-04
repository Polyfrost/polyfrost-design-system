@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.fonts

import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontListFontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import org.polyfrost.compose.backend.PolyFontSource
import org.polyfrost.compose.render.FontManager
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.themes.MinecraftTypography
import org.polyfrost.design.ui.internal.themes.PolyfrostedDark
import org.polyfrost.design.ui.theme.FontFace
import org.polyfrost.design.ui.theme.FontFamilyInfo
import org.polyfrost.design.ui.theme.FontInstall
import org.polyfrost.design.ui.theme.FontProblem
import org.polyfrost.design.ui.theme.FontProblemReason
import org.polyfrost.design.ui.theme.FontSlot
import org.polyfrost.design.ui.theme.FontSlotSpec
import org.polyfrost.design.ui.theme.FontSource
import org.polyfrost.design.ui.theme.LoadedFont
import org.polyfrost.design.ui.theme.LoadedFonts
import org.polyfrost.design.ui.theme.message
import java.io.IOException
import java.nio.ByteBuffer
import java.nio.channels.SeekableByteChannel
import java.nio.file.FileAlreadyExistsException
import java.nio.file.FileVisitOption
import java.nio.file.FileVisitResult
import java.nio.file.Files
import java.nio.file.InvalidPathException
import java.nio.file.LinkOption
import java.nio.file.Path
import java.nio.file.SimpleFileVisitor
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

internal data class FileKey(val path: String, val size: Long, val modified: Long) {
    fun registration(pixel: Boolean): String = "design-ui:$path|$size|$modified" + if (pixel) PIXEL_SUFFIX else ""

    companion object {
        const val PIXEL_SUFFIX = "|pixel"
    }
}

internal class ScannedFile(val path: Path, val label: String, val key: FileKey, val info: FaceInfo) {
    fun face(pixel: Boolean = false): FontFace =
        FontFace(path, info.family, info.renderWeight, info.italic, info.axis?.let { it.min..it.max }, key.registration(pixel))
}

internal class FontLibrary(private val registrar: FontRegistrar = FontManagerRegistrar) {
    private val parsed = ConcurrentHashMap<FileKey, Parsed>()
    private val validated = ConcurrentHashMap<String, Boolean>()
    private val families = ConcurrentHashMap<List<Font>, SizedFamily>()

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
            val picked = overrides[slot]?.let { contained(slot, it, problems) { resolve(slot, it, fontsFolder, folders, true, problems) } }
            val font = picked ?: theme[slot]?.let { contained(slot, it, problems) { resolve(slot, it, themeFolder, folders, false, problems) } }
            if (font != null) loaded[slot] = font
        }
        return LoadedFonts(loaded, problems)
    }

    private inline fun contained(slot: FontSlot, spec: FontSlotSpec, problems: MutableList<FontProblem>, block: () -> LoadedFont?): LoadedFont? =
        try {
            block()
        } catch (_: RuntimeException) {
            problems += FontProblem(slot, FontProblemReason.Unreadable, spec.family, spec.family)
            null
        }

    fun families(folders: List<Path>): List<FontFamilyInfo> =
        folders.flatMap { scan(it) }
            .groupBy { normalize(it.info.family) }
            .values
            .map { group -> FontFamilyInfo(group.first().info.family, group.map { it.face() }.sortedWith(compareBy<FontFace> { it.weight }.thenBy { it.italic })) }
            .sortedBy { it.name.lowercase(Locale.ROOT) }

    fun register(face: FontFace): Boolean {
        val pixel = face.key.endsWith(FileKey.PIXEL_SUFFIX)
        val found = (examine(face.file, face.file.toString()) as? Examined.Found)?.file ?: return false
        if (found.key.registration(pixel) != face.key) return false
        return validate(face.key, pixel) { readCapped(face.file) }
    }

    fun install(source: Path, folder: Path?): FontInstall {
        val name = source.fileName?.toString() ?: source.toString()
        fun fail(reason: FontProblemReason): FontInstall = FontInstall.Failed(reason, reason.message(name, null))
        if (folder == null) return FontInstall.Failed(FontProblemReason.CannotSave, FontProblemReason.CannotSave.message(null, null))
        if (!isFontName(name)) return fail(FontProblemReason.UnsupportedType)
        val bytes = try {
            if (!Files.isRegularFile(source)) return fail(FontProblemReason.Missing)
            if (Files.size(source) > MAX_FILE_BYTES) return fail(FontProblemReason.TooLarge)
            readCapped(source) ?: return fail(FontProblemReason.TooLarge)
        } catch (_: IOException) {
            return fail(FontProblemReason.Unreadable)
        } catch (_: SecurityException) {
            return fail(FontProblemReason.Unreadable)
        }
        val info = FontFileReader.parse { offset, length -> slice(bytes, offset, length) } ?: return fail(FontProblemReason.Unreadable)
        return synchronized(this) {
            try {
                copyInto(folder, name, bytes, info)
            } catch (_: IOException) {
                fail(FontProblemReason.CannotSave)
            } catch (_: SecurityException) {
                fail(FontProblemReason.CannotSave)
            }
        }
    }

    private fun copyInto(folder: Path, name: String, bytes: ByteArray, info: FaceInfo): FontInstall {
        fun refused(): FontInstall = FontInstall.Failed(FontProblemReason.Unreadable, FontProblemReason.Unreadable.message(name, null))
        Files.createDirectories(folder)
        identical(folder, bytes)?.let { existing ->
            val found = (examine(existing, existing.fileName.toString()) as? Examined.Found)?.file ?: return refused()
            if (!validate(found.key.registration(false), false) { bytes }) return refused()
            return FontInstall.Installed(existing, found.info.family)
        }
        val temp = Files.createTempFile(folder, ".install-", ".tmp")
        try {
            Files.write(temp, bytes)
            val size = Files.size(temp)
            val modified = Files.getLastModifiedTime(temp).toMillis()
            for (target in candidates(folder, name)) {
                if (Files.exists(target, LinkOption.NOFOLLOW_LINKS)) continue
                if (!validate(FileKey(fileId(target), size, modified).registration(false), false) { bytes }) return refused()
                if (publish(temp, target)) return FontInstall.Installed(target, info.family)
            }
        } finally {
            Files.deleteIfExists(temp)
        }
        return FontInstall.Failed(FontProblemReason.CannotSave, FontProblemReason.CannotSave.message(name, null))
    }

    private fun publish(temp: Path, target: Path): Boolean {
        try {
            Files.createLink(target, temp)
            return true
        } catch (_: FileAlreadyExistsException) {
            return false
        } catch (_: UnsupportedOperationException) {
        } catch (_: IOException) {
        }
        return try {
            Files.move(temp, target)
            true
        } catch (_: FileAlreadyExistsException) {
            false
        }
    }

    private fun identical(folder: Path, bytes: ByteArray): Path? {
        val paths = ArrayList<Path>()
        Files.walkFileTree(folder, emptySet<FileVisitOption>(), MAX_DEPTH, FontFileCollector(paths))
        paths.sort()
        return paths.firstOrNull { path ->
            try {
                Files.size(path) == bytes.size.toLong() && readCapped(path)?.contentEquals(bytes) == true
            } catch (_: IOException) {
                false
            } catch (_: SecurityException) {
                false
            }
        }
    }

    private fun candidates(folder: Path, name: String): Sequence<Path> {
        val dot = name.lastIndexOf('.')
        val base = name.substring(0, dot)
        val extension = name.substring(dot)
        return (1..MAX_NAME_TRIES).asSequence().map { index -> folder.resolve(if (index == 1) name else "$base ($index)$extension") }
    }

    private fun slice(bytes: ByteArray, offset: Long, length: Int): ByteArray? {
        if (offset < 0 || length < 0 || offset + length > bytes.size) return null
        return bytes.copyOfRange(offset.toInt(), offset.toInt() + length)
    }

    private class Folders(val fonts: Lazy<List<ScannedFile>>, val system: Lazy<List<ScannedFile>>)

    private sealed interface Examined {
        class Found(val file: ScannedFile) : Examined

        class Failed(val reason: FontProblemReason) : Examined
    }

    private class Parsed(val info: FaceInfo?)

    private class SizedFamily(val sizing: SlotSizing, val family: FontFamily)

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
            bundled(slot, name, sizing, index > 0, userPick)?.let { return it }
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
        if (!path.toAbsolutePath().normalize().startsWith(base.toAbsolutePath().normalize())) return fail(FontProblemReason.OutsideFolder)
        if (!exists(path)) return fail(FontProblemReason.Missing)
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
        val pixel = slot == FontSlot.Pixel || sizing.pixelSize != null
        val seen = HashSet<Pair<Int, Boolean>>()
        val fonts = ArrayList<Font>()
        val faces = ArrayList<FontFace>()
        for (file in files) {
            val info = file.info
            val face = info.renderWeight to info.italic
            if (face in seen) continue
            val key = file.key.registration(pixel)
            if (!validate(key, pixel) { readCapped(file.path) }) {
                problems += FontProblem(slot, FontProblemReason.Unreadable, name, file.label)
                continue
            }
            seen += face
            val path = file.path
            val style = if (info.italic) FontStyle.Italic else FontStyle.Normal
            fonts += PolyFontSource(key, { readCapped(path) ?: throw IOException("$path is over 10 MB.") }, FontWeight(info.renderWeight), style)
            faces += file.face(pixel)
        }
        if (fonts.isEmpty()) return null
        val family = family(fonts, sizing)
        FontSizing.register(family, sizing)
        return LoadedFont(slot, family, name, source, fallback, userPick, faces, sizing.adjust, sizing.pixelSize)
    }

    private fun bundled(slot: FontSlot, name: String, sizing: SlotSizing, fallback: Boolean, userPick: Boolean): LoadedFont? {
        val wanted = normalize(name)
        val (bundledName, fonts) = bundledFamilies.entries.firstOrNull { normalize(it.key) == wanted } ?: return null
        val family = family(fonts, sizing)
        FontSizing.register(family, sizing)
        return LoadedFont(slot, family, bundledName, FontSource.Bundled, fallback, userPick, emptyList(), sizing.adjust, sizing.pixelSize)
    }

    private fun family(fonts: List<Font>, sizing: SlotSizing): FontFamily {
        families[fonts]?.takeIf { it.sizing == sizing }?.let { return it.family }
        val created = SizedFamily(sizing, FontFamily(fonts))
        families[fonts] = created
        return created.family
    }

    private inline fun validate(key: String, pixel: Boolean, read: () -> ByteArray?): Boolean {
        validated[key]?.let { return it }
        val bytes = try {
            read()
        } catch (_: IOException) {
            null
        } catch (_: SecurityException) {
            null
        } ?: return false
        val valid = registrar.register(key, bytes, pixel)
        validated[key] = valid
        return valid
    }

    private fun match(files: List<ScannedFile>, family: String): List<ScannedFile> {
        val wanted = normalize(family)
        val byName = files.filter { file -> file.info.names.any { normalize(it) == wanted } }
        if (byName.isNotEmpty()) return byName
        return files.filter { normalize(it.path.fileName.toString().substringBeforeLast('.')) == wanted }
    }

    private fun scan(folder: Path?): List<ScannedFile> {
        if (folder == null) return emptyList()
        val paths = ArrayList<Path>()
        try {
            if (!Files.isDirectory(folder)) return emptyList()
            Files.walkFileTree(folder, emptySet<FileVisitOption>(), MAX_DEPTH, FontFileCollector(paths))
        } catch (_: IOException) {
            return emptyList()
        } catch (_: SecurityException) {
            return emptyList()
        }
        paths.sort()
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
        val key = FileKey(fileId(path), size, attributes.lastModifiedTime().toMillis())
        val known = parsed[key] ?: try {
            Parsed(readInfo(path, size)).let { parsed.putIfAbsent(key, it) ?: it }
        } catch (_: IOException) {
            return Examined.Failed(FontProblemReason.Unreadable)
        } catch (_: SecurityException) {
            return Examined.Failed(FontProblemReason.Unreadable)
        }
        val info = known.info ?: return Examined.Failed(FontProblemReason.Unreadable)
        return Examined.Found(ScannedFile(path, label, key, info))
    }

    private fun readInfo(path: Path, size: Long): FaceInfo? =
        Files.newByteChannel(path, StandardOpenOption.READ).use { channel ->
            FontFileReader.parse { offset, length -> readAt(channel, size, offset, length) }
        }

    private fun fileId(path: Path): String = try {
        path.toAbsolutePath().toUri().toString()
    } catch (_: RuntimeException) {
        path.toAbsolutePath().toString()
    }

    private fun exists(path: Path): Boolean = try {
        Files.exists(path)
    } catch (_: SecurityException) {
        false
    }

    private class FontFileCollector(private val paths: MutableList<Path>) : SimpleFileVisitor<Path>() {
        override fun visitFile(file: Path, attrs: BasicFileAttributes): FileVisitResult {
            if (isFontName(file.fileName?.toString() ?: "")) paths.add(file)
            return FileVisitResult.CONTINUE
        }

        override fun visitFileFailed(file: Path, exc: IOException): FileVisitResult = FileVisitResult.CONTINUE

        override fun postVisitDirectory(dir: Path, exc: IOException?): FileVisitResult = FileVisitResult.CONTINUE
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

    companion object {
        private val bundledFamilies: Map<String, List<Font>> by lazy {
            mapOf("Poppins" to PolyfrostedDark.typography.family, "Minecraft" to MinecraftTypography.family)
                .mapNotNull { (name, family) -> (family as? FontListFontFamily)?.let { name to it.fonts } }
                .toMap()
        }

        const val MAX_FILE_BYTES: Long = 10L * 1024 * 1024
        private const val MAX_DEPTH = 4
        private const val MAX_NAME_TRIES = 1000

        fun isFontName(name: String): Boolean {
            val lower = name.lowercase(Locale.ROOT)
            return lower.endsWith(".ttf") || lower.endsWith(".otf") || lower.endsWith(".ttc")
        }

        fun normalize(name: String): String = name.lowercase(Locale.ROOT).filter { it.isLetterOrDigit() }

        fun readCapped(path: Path): ByteArray? =
            Files.newInputStream(path).use { it.readNBytes(MAX_FILE_BYTES.toInt() + 1) }.takeIf { it.size <= MAX_FILE_BYTES }

        fun inside(base: Path, path: Path, realPath: (Path) -> Path = { it.toRealPath() }): Boolean {
            if (!path.toAbsolutePath().normalize().startsWith(base.toAbsolutePath().normalize())) return false
            return try {
                realPath(path).startsWith(realPath(base))
            } catch (_: IOException) {
                false
            } catch (_: SecurityException) {
                false
            }
        }
    }
}
