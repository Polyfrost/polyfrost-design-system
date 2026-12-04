@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.themes

import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.theme.FontSlot
import org.polyfrost.design.ui.theme.InvalidThemeException
import org.polyfrost.design.ui.theme.ThemeFile
import java.io.ByteArrayOutputStream
import java.nio.charset.StandardCharsets
import java.util.Base64
import java.util.zip.DataFormatException
import java.util.zip.Deflater
import java.util.zip.Inflater

internal object ThemeCodec {
    private val BASE64URL = Regex("^[A-Za-z0-9_-]*\\z")
    private val ARGB = Regex("^#[0-9A-Fa-f]{8}\\z")

    private fun fail(message: String): Nothing = throw InvalidThemeException(message)

    private fun unpack(code: String, prefix: String, maxLength: Int, maxJsonBytes: Int): Any? {
        val trimmed = ThemeJson.trim(code)
        if (!trimmed.startsWith(prefix)) fail("The code must start with \"$prefix\".")
        if (trimmed.length > maxLength) fail("The code is ${trimmed.length} characters long. The limit is $maxLength.")
        var body = trimmed.substring(prefix.length)
        if (!BASE64URL.matches(body)) fail("The code is not valid base64url.")
        if (body.length % 4 == 1) body = body.dropLast(1)
        val compressed = try {
            Base64.getUrlDecoder().decode(body)
        } catch (_: IllegalArgumentException) {
            fail("The code is not valid base64url.")
        }
        val bytes = inflate(compressed, maxJsonBytes)
        return try {
            ThemeJson.parse(String(bytes, StandardCharsets.UTF_8))
        } catch (_: InvalidThemeException) {
            fail("The code does not hold valid JSON.")
        }
    }

    private fun inflate(data: ByteArray, maxBytes: Int): ByteArray {
        val inflater = Inflater()
        return try {
            inflater.setInput(data)
            val out = ByteArrayOutputStream()
            val buf = ByteArray(512)
            while (!inflater.finished()) {
                val n = inflater.inflate(buf)
                if (n == 0 && (inflater.needsInput() || inflater.needsDictionary())) fail("The code is not valid deflate data: unexpected end of file.")
                out.write(buf, 0, n)
                if (out.size() > maxBytes) fail("The theme in the code is too large. The limit is $maxBytes bytes.")
            }
            out.toByteArray()
        } catch (e: DataFormatException) {
            fail("The code is not valid deflate data: ${e.message}")
        } finally {
            inflater.end()
        }
    }

    private fun deflate(bytes: ByteArray): ByteArray {
        val deflater = Deflater(9)
        return try {
            deflater.setInput(bytes)
            deflater.finish()
            val out = ByteArrayOutputStream()
            val buf = ByteArray(512)
            while (!deflater.finished()) {
                val n = deflater.deflate(buf)
                out.write(buf, 0, n)
            }
            out.toByteArray()
        } finally {
            deflater.end()
        }
    }

    private fun withoutFontFiles(value: Any?): Any? {
        if (value !is Map<*, *>) return value
        val fonts = value["fonts"] as? Map<*, *> ?: return value
        val stripped = LinkedHashMap<String, Any?>()
        for ((slot, font) in fonts) {
            stripped[slot as String] = if (font is Map<*, *>) font.filterKeys { it != "files" } else font
        }
        val out = LinkedHashMap<String, Any?>()
        for ((key, item) in value) out[key as String] = if (key == "fonts") stripped else item
        return out
    }

    fun encode(theme: ThemeFile): String {
        val rules = ThemeRules.current
        ThemeSpec.load(theme.json, "The theme is invalid:")
        val bytes = ThemeJson.stringify(withoutFontFiles(theme.json)).toByteArray(StandardCharsets.UTF_8)
        if (bytes.size > rules.shareMaxJsonBytes) fail("The theme is too large to share. The limit is ${rules.shareMaxJsonBytes} bytes.")
        val code = rules.sharePrefix + Base64.getUrlEncoder().withoutPadding().encodeToString(deflate(bytes))
        if (code.length > rules.shareMaxLength) fail("The code is ${code.length} characters long. The limit is ${rules.shareMaxLength}.")
        return code
    }

    fun decode(code: String): ThemeFile {
        val rules = ThemeRules.current
        val theme = withoutFontFiles(unpack(code, rules.sharePrefix, rules.shareMaxLength, rules.shareMaxJsonBytes))
        return ThemeSpec.load(theme, "The code holds an invalid theme:")
    }

    private fun isControl(code: Int): Boolean = code <= 0x1F || code in 0x7F..0x9F

    private fun cleanFamily(raw: String, rule: Oc1Rules): String {
        val trimmed = ThemeJson.trim(raw.filterNot { isControl(it.code) })
        return ThemeJson.trim(trimmed.take(rule.fontFamilyMaxLength))
    }

    private fun oc1Fonts(raw: Any?, rule: Oc1Rules): Map<FontSlot, Map<String, Any?>> {
        val picks = LinkedHashMap<FontSlot, Map<String, Any?>>()
        if (raw !is Map<*, *>) return picks
        for (slot in FontSlot.entries) {
            val entry = raw[slot.id] as? Map<*, *> ?: continue
            val family = cleanFamily(entry["family"] as? String ?: continue, rule)
            if (family.isEmpty()) continue
            val pick = linkedMapOf<String, Any?>("family" to family)
            val size = entry["size-adjust"]
            if (size is Double && size.isFinite()) pick["size-adjust"] = Math.max(rule.fontSizeAdjustMin, Math.min(rule.fontSizeAdjustMax, size))
            picks[slot] = pick
        }
        return picks
    }

    private fun cleanName(raw: String, rule: Oc1Rules): String {
        val kept = StringBuilder()
        var i = 0
        while (i < raw.length) {
            val cp = raw.codePointAt(i)
            val ch = String(Character.toChars(cp))
            val first = ch[0].code
            val control = isControl(first)
            if (ch !in rule.nameRemove && !(rule.nameRemoveControl && control)) kept.append(ch)
            i += Character.charCount(cp)
        }
        val trimmed = ThemeJson.trim(kept.toString())
        return ThemeJson.trim(trimmed.take(rule.nameMaxLength)).ifEmpty { rule.nameDefault }
    }

    fun importOc1(code: String, id: String): ThemeFile {
        val rule = ThemeRules.current.oc1
        val root = unpack(code, rule.prefix, rule.maxLength, rule.maxJsonBytes) as? Map<*, *> ?: fail("The OC1 code does not hold an object.")
        val version = root["v"]
        if (version !is Double || !version.isFinite() || version.toLong() != rule.version.toLong()) fail("Only OC1 version ${rule.version} can be imported.")
        val rawBase = root["base"]
        val base = (rawBase as? String)?.lowercase()
        if (base == null || base !in rule.styles) fail("The OC1 base ${ThemeJson.stringify(rawBase)} is not one of ${rule.styles.keys.joinToString(", ")}.")
        val light = root["light"] as? Boolean ?: fail("The OC1 light flag must be true or false.")
        val c = root["c"] as? Map<*, *> ?: fail("The OC1 colors (c) are missing.")

        val seeds = LinkedHashMap<String, Any?>()
        for ((key, target) in rule.colors) {
            val raw = c[key]
            if (raw == null) {
                if (target.required) fail("The OC1 color $key is missing.")
                continue
            }
            if (raw !is String || !ARGB.matches(raw)) fail("The OC1 color $key must be #AARRGGBB.")
            seeds[target.seed] = ThemeColorMath.normalizeHex("#" + raw.substring(3) + if (target.opaque) "FF" else raw.substring(1, 3))
        }

        var corners = rule.defaultCorners
        val rawCorners = root["corners"]
        if (rawCorners is String) {
            val value = rawCorners.lowercase()
            if (value !in rule.corners) fail("The OC1 corners ${ThemeJson.stringify(rawCorners)} are not one of ${rule.corners.keys.joinToString(", ")}.")
            corners = value
        }

        val style = rule.styles.getValue(base)
        val theme = LinkedHashMap<String, Any?>()
        theme["format"] = 1.0
        theme["id"] = id
        theme["name"] = cleanName(root["name"] as? String ?: "", rule)
        theme["style"] = style
        theme["mode"] = rule.modes.getValue(light.toString())
        theme["seeds"] = seeds
        theme["shape"] = linkedMapOf<String, Any?>("radius-scale" to rule.corners.getValue(corners))
        if (style in rule.glassStyles) {
            val glass = root["glass"]
            val raw = if (glass is Double && glass.isFinite()) glass.toLong().toDouble() else rule.glassDefault
            theme["glass"] = Math.max(rule.glassMin, Math.min(rule.glassMax, raw))
        }
        val native = rule.fontNative.getValue(base)
        val font = (root["font"] as? String)?.lowercase()?.takeIf { it in rule.fontFamilies } ?: native
        val picked = oc1Fonts(root["fonts"], rule).mapKeys { it.key.id }
        val chosen = HashMap<String, Map<String, Any?>>()
        for (slot in rule.fontKeepSlots) picked[slot]?.let { chosen[slot] = it }
        val legacy = if (font != native) linkedMapOf<String, Any?>("family" to rule.fontFamilies.getValue(font)) else null
        (picked[rule.fontTextSlots[font]] ?: legacy)?.let { chosen[rule.fontSlots.getValue(style)] = it }
        val fonts = LinkedHashMap<String, Any?>()
        for (slot in FontSlot.entries) chosen[slot.id]?.let { fonts[slot.id] = it }
        if (fonts.isNotEmpty()) theme["fonts"] = fonts
        return ThemeSpec.load(theme, "The imported theme is invalid:")
    }
}
