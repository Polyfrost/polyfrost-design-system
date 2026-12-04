@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.themes

import com.google.gson.Gson
import com.google.gson.JsonElement
import com.google.gson.stream.JsonReader
import com.google.gson.stream.JsonToken
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.theme.InvalidThemeException
import java.io.StringReader
import java.math.BigDecimal

internal object ThemeJson {
    private val adapter by lazy { Gson().getAdapter(JsonElement::class.java) }

    private const val MAX_DEPTH = 64
    private const val LENIENT_HINT = "Use JsonReader.setLenient(true) to accept malformed JSON"

    fun parse(text: String): Any? {
        if (nestsTooDeep(text)) throw InvalidThemeException("The text nests objects or lists more than $MAX_DEPTH levels deep.")
        val element = try {
            val reader = JsonReader(StringReader(text))
            reader.isLenient = false
            val read = adapter.read(reader)
            if (reader.peek() != JsonToken.END_DOCUMENT) throw InvalidThemeException("The text holds more than one JSON value.")
            read
        } catch (e: InvalidThemeException) {
            throw e
        } catch (e: Exception) {
            throw InvalidThemeException(invalidJson(e.message))
        }
        return convert(element)
    }

    private fun invalidJson(message: String?): String {
        val detail = message.orEmpty().removePrefix(LENIENT_HINT).trim()
        return when {
            detail.isEmpty() -> "The text is not valid JSON."
            detail.startsWith("at line") -> "The text is not valid JSON $detail."
            else -> "The text is not valid JSON: $detail"
        }
    }

    private fun nestsTooDeep(text: String): Boolean {
        var depth = 0
        var inString = false
        var escaped = false
        for (c in text) {
            if (inString) {
                when {
                    escaped -> escaped = false
                    c == '\\' -> escaped = true
                    c == '"' -> inString = false
                }
                continue
            }
            when (c) {
                '"' -> inString = true
                '{', '[' -> if (++depth > MAX_DEPTH) return true
                '}', ']' -> depth--
            }
        }
        return false
    }

    private fun convert(element: JsonElement?): Any? = when {
        element == null || element.isJsonNull -> null
        element.isJsonObject -> ordered(element.asJsonObject.entrySet().map { it.key to convert(it.value) })
        element.isJsonArray -> element.asJsonArray.map { convert(it) }
        else -> {
            val primitive = element.asJsonPrimitive
            when {
                primitive.isBoolean -> primitive.asBoolean
                primitive.isNumber -> primitive.asString.toDouble()
                else -> primitive.asString
            }
        }
    }

    fun ordered(entries: List<Pair<String, Any?>>): Map<String, Any?> {
        val indices = entries.filter { isIndex(it.first) }.sortedBy { it.first.toLong() }
        val rest = entries.filterNot { isIndex(it.first) }
        val out = LinkedHashMap<String, Any?>()
        for ((key, value) in indices + rest) out[key] = value
        return out
    }

    private fun isIndex(key: String): Boolean {
        if (key.isEmpty() || key.length > 10 || !key.all { it in '0'..'9' }) return false
        if (key.length > 1 && key[0] == '0') return false
        return key.toLong() < 4294967295L
    }

    fun stringify(value: Any?): String = StringBuilder().also { write(it, value) }.toString()

    private fun write(out: StringBuilder, value: Any?) {
        when (value) {
            null -> out.append("null")
            is Boolean -> out.append(value)
            is Double -> out.append(if (value.isFinite()) number(value) else "null")
            is String -> quote(out, value)
            is Map<*, *> -> {
                out.append('{')
                var first = true
                for ((key, item) in value) {
                    if (!first) out.append(',')
                    first = false
                    quote(out, key as String)
                    out.append(':')
                    write(out, item)
                }
                out.append('}')
            }
            is List<*> -> {
                out.append('[')
                value.forEachIndexed { i, item ->
                    if (i > 0) out.append(',')
                    write(out, item)
                }
                out.append(']')
            }
            else -> throw IllegalArgumentException("Cannot write ${value::class.java.name} as JSON.")
        }
    }

    private fun quote(out: StringBuilder, text: String) {
        out.append('"')
        var i = 0
        while (i < text.length) {
            val c = text[i]
            when {
                c == '"' -> out.append("\\\"")
                c == '\\' -> out.append("\\\\")
                c == '\b' -> out.append("\\b")
                c == '\u000C' -> out.append("\\f")
                c == '\n' -> out.append("\\n")
                c == '\r' -> out.append("\\r")
                c == '\t' -> out.append("\\t")
                c < ' ' -> out.append("\\u").append(c.code.toString(16).padStart(4, '0'))
                c.isHighSurrogate() && i + 1 < text.length && text[i + 1].isLowSurrogate() -> {
                    out.append(c).append(text[i + 1])
                    i++
                }
                c.isSurrogate() -> out.append("\\u").append(c.code.toString(16))
                else -> out.append(c)
            }
            i++
        }
        out.append('"')
    }

    fun number(value: Double): String {
        if (value == 0.0) return "0"
        if (value < 0) return "-" + number(-value)
        val decimal = BigDecimal(value.toString()).stripTrailingZeros()
        val digits = decimal.unscaledValue().toString()
        val k = digits.length
        val n = k - decimal.scale()
        return when {
            n in k..21 -> digits + "0".repeat(n - k)
            n in 1..21 -> digits.substring(0, n) + "." + digits.substring(n)
            n in -5..0 -> "0." + "0".repeat(-n) + digits
            else -> {
                val e = n - 1
                val exponent = if (e >= 0) "e+$e" else "e$e"
                if (k == 1) digits + exponent else digits[0] + "." + digits.substring(1) + exponent
            }
        }
    }

    fun trim(text: String): String {
        var start = 0
        var end = text.length
        while (start < end && isJsSpace(text[start])) start++
        while (end > start && isJsSpace(text[end - 1])) end--
        return text.substring(start, end)
    }

    private fun isJsSpace(c: Char): Boolean =
        c == '\t' || c == '\n' || c == '\u000B' || c == '\u000C' || c == '\r' || c == ' ' || c == ' ' || c == ' ' ||
            c in ' '..' ' || c == ' ' || c == ' ' || c == ' ' || c == ' ' || c == '　' || c == '﻿'
}
