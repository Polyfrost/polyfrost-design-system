package org.polyfrost.design.ui.internal.fonts

import java.nio.charset.Charset
import java.nio.charset.StandardCharsets
import kotlin.math.min
import kotlin.math.roundToInt

internal class WeightAxis(val min: Int, val normal: Int, val max: Int)

internal class FaceInfo(
    val names: List<String>,
    val weight: Int,
    val italic: Boolean,
    val axis: WeightAxis?,
) {
    val family: String get() = names.first()

    val renderWeight: Int get() = axis?.normal ?: weight
}

internal fun interface ByteReader {
    fun read(offset: Long, length: Int): ByteArray?
}

internal object FontFileReader {
    private const val FAMILY = 1
    private const val TYPOGRAPHIC_FAMILY = 16
    private const val MAX_TABLES = 512
    private const val MAX_NAME_TABLE = 1 shl 20
    private const val MAX_FVAR_TABLE = 1 shl 16
    private const val OS2_BYTES = 64
    private const val HEAD_BYTES = 54
    private const val DEFAULT_WEIGHT = 400
    private val MAC_ROMAN: Charset = if (Charset.isSupported("x-MacRoman")) Charset.forName("x-MacRoman") else StandardCharsets.ISO_8859_1
    private val SFNT_TAGS = setOf("\u0000\u0001\u0000\u0000", "OTTO", "true")

    fun parse(reader: ByteReader): FaceInfo? = try {
        parseOrNull(reader)
    } catch (_: RuntimeException) {
        null
    }

    private fun parseOrNull(reader: ByteReader): FaceInfo? {
        var start = 0L
        var header = reader.read(0, 12) ?: return null
        if (tag(header, 0) == "ttcf") {
            start = u32(reader.read(0, 16) ?: return null, 12)
            header = reader.read(start, 12) ?: return null
        }
        if (tag(header, 0) !in SFNT_TAGS) return null
        val count = u16(header, 4)
        if (count == 0 || count > MAX_TABLES) return null
        val directory = reader.read(start + 12, count * 16) ?: return null
        val tables = HashMap<String, LongArray>()
        for (i in 0 until count) {
            val record = i * 16
            tables[tag(directory, record)] = longArrayOf(u32(directory, record + 8), u32(directory, record + 12))
        }

        fun table(name: String, limit: Int): ByteArray? {
            val entry = tables[name] ?: return null
            return reader.read(entry[0], min(entry[1], limit.toLong()).toInt())
        }

        val nameTable = tables["name"] ?: return null
        if (nameTable[1] > MAX_NAME_TABLE) return null
        val names = names(table("name", MAX_NAME_TABLE) ?: return null)
        val families = listOfNotNull(names[TYPOGRAPHIC_FAMILY], names[FAMILY]).distinct()
        if (families.isEmpty()) return null
        val os2 = table("OS/2", OS2_BYTES)
        val head = table("head", HEAD_BYTES)
        val weight = os2?.takeIf { it.size >= 6 }?.let { u16(it, 4) }?.takeIf { it in 1..1000 } ?: DEFAULT_WEIGHT
        val italicSelection = os2 != null && os2.size >= OS2_BYTES && (u16(os2, 62) and 1) != 0
        val italicStyle = head != null && head.size >= 46 && (u16(head, 44) and 2) != 0
        val axis = table("fvar", MAX_FVAR_TABLE)?.let { weightAxis(it) }
        return FaceInfo(families, weight, italicSelection || italicStyle, axis)
    }

    private fun names(table: ByteArray): Map<Int, String> {
        if (table.size < 6) return emptyMap()
        val count = u16(table, 2)
        val strings = u16(table, 4)
        val best = HashMap<Int, Pair<Int, String>>()
        for (i in 0 until count) {
            val record = 6 + i * 12
            if (record + 12 > table.size) break
            val nameId = u16(table, record + 6)
            if (nameId != FAMILY && nameId != TYPOGRAPHIC_FAMILY) continue
            val platform = u16(table, record)
            val encoding = u16(table, record + 2)
            val language = u16(table, record + 4)
            val rank = when {
                platform == 3 && language == 0x409 -> 0
                platform == 3 -> 1
                platform == 0 -> 2
                platform == 1 && encoding == 0 -> 3
                else -> continue
            }
            val previous = best[nameId]
            if (previous != null && previous.first <= rank) continue
            val length = u16(table, record + 8)
            val at = strings + u16(table, record + 10)
            if (at + length > table.size) continue
            val charset = if (platform == 1) MAC_ROMAN else StandardCharsets.UTF_16BE
            val text = String(table, at, length, charset).trim()
            if (text.isNotEmpty()) best[nameId] = rank to text
        }
        return best.mapValues { it.value.second }
    }

    private fun weightAxis(fvar: ByteArray): WeightAxis? {
        if (fvar.size < 16) return null
        val axesAt = u16(fvar, 4)
        val count = u16(fvar, 8)
        val size = u16(fvar, 10)
        if (size < 20) return null
        for (i in 0 until count) {
            val at = axesAt + i * size
            if (at + 20 > fvar.size) return null
            if (tag(fvar, at) != "wght") continue
            return WeightAxis(weightOf(fixed(fvar, at + 4)), weightOf(fixed(fvar, at + 8)), weightOf(fixed(fvar, at + 12)))
        }
        return null
    }

    private fun weightOf(value: Float): Int = value.roundToInt().coerceIn(1, 1000)

    private fun fixed(bytes: ByteArray, at: Int): Float = i32(bytes, at) / 65536f

    private fun tag(bytes: ByteArray, at: Int): String = String(bytes, at, 4, StandardCharsets.ISO_8859_1)

    private fun u16(bytes: ByteArray, at: Int): Int = ((bytes[at].toInt() and 0xFF) shl 8) or (bytes[at + 1].toInt() and 0xFF)

    private fun i32(bytes: ByteArray, at: Int): Int = (u16(bytes, at) shl 16) or u16(bytes, at + 2)

    private fun u32(bytes: ByteArray, at: Int): Long = i32(bytes, at).toLong() and 0xFFFFFFFFL
}
