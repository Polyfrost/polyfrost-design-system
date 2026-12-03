package org.polyfrost.design.ui.internal.themes

import java.util.concurrent.ConcurrentHashMap
import java.util.regex.Pattern

internal class ThemeSchema(private val schema: Map<String, Any?>) {
    private val patterns = ConcurrentHashMap<String, Pattern>()

    fun validate(value: Any?): List<String> {
        val problems = ArrayList<String>()
        check(schema, value, emptyList(), problems)
        return problems
    }

    private fun where(path: List<String>): String = if (path.isEmpty()) "(root)" else path.joinToString(".")

    private fun typeOf(value: Any?): String = when (value) {
        null -> "null"
        is List<*> -> "array"
        is Map<*, *> -> "object"
        is String -> "string"
        is Double -> "number"
        is Boolean -> "boolean"
        else -> "undefined"
    }

    private fun hasType(value: Any?, type: String): Boolean = when (type) {
        "integer" -> value is Double && value.isFinite() && value == Math.floor(value)
        "number" -> value is Double && value.isFinite()
        else -> typeOf(value) == type
    }

    private fun same(a: Any?, b: Any?): Boolean = ThemeJson.stringify(a) == ThemeJson.stringify(b)

    private fun json(value: Any?): String = ThemeJson.stringify(value)

    private fun num(value: Double): String = ThemeJson.number(value)

    @Suppress("UNCHECKED_CAST")
    private fun lookup(ref: String): Map<String, Any?> {
        require(ref.startsWith("#/")) { "Only local references are supported, not \"$ref\"." }
        var node: Any? = schema
        for (part in ref.substring(2).split("/")) node = (node as? Map<String, Any?>)?.get(part)
        return node as? Map<String, Any?> ?: throw IllegalArgumentException("Reference \"$ref\" points at nothing.")
    }

    private fun compiled(source: String): Pattern = patterns.computeIfAbsent(source) {
        Pattern.compile(if (it.endsWith("$") && !it.endsWith("\\$")) it.dropLast(1) + "\\z" else it)
    }

    @Suppress("UNCHECKED_CAST")
    private fun check(node: Map<String, Any?>, value: Any?, path: List<String>, out: MutableList<String>) {
        val at = where(path)
        val ref = node["\$ref"]
        if (ref is String) check(lookup(ref), value, path, out)
        val type = node["type"]
        if (type is String && !hasType(value, type)) {
            val article = if (type == "integer" || type == "object" || type == "array") "an" else "a"
            out += "$at: must be $article $type, not ${typeOf(value)}."
            return
        }
        if ("const" in node && !same(node["const"], value)) out += "$at: must be ${json(node["const"])}."
        val options = node["enum"]
        if (options is List<*> && options.none { same(it, value) }) out += "$at: ${json(value)} is not one of ${options.joinToString(", ") { json(it) }}."
        val negated = node["not"]
        if (negated is Map<*, *>) {
            val inner = ArrayList<String>()
            check(negated as Map<String, Any?>, value, path, inner)
            if (inner.isEmpty()) out += "$at: ${json(value)} is not allowed."
        }
        if (value is String) {
            val pattern = node["pattern"]
            if (pattern is String && !compiled(pattern).matcher(value).find()) out += "$at: ${json(value)} must match $pattern."
            val minLength = node["minLength"]
            if (minLength is Double && value.codePointCount(0, value.length) < minLength) {
                out += "$at: must have at least ${num(minLength)} character${if (minLength == 1.0) "" else "s"}."
            }
        }
        if (value is Double) {
            val minimum = node["minimum"]
            val maximum = node["maximum"]
            val exclusiveMinimum = node["exclusiveMinimum"]
            if (minimum is Double && value < minimum) out += "$at: ${num(value)} is below the minimum of ${num(minimum)}."
            if (maximum is Double && value > maximum) out += "$at: ${num(value)} is above the maximum of ${num(maximum)}."
            if (exclusiveMinimum is Double && value <= exclusiveMinimum) out += "$at: ${num(value)} must be above ${num(exclusiveMinimum)}."
        }
        val items = node["items"]
        if (value is List<*> && items is Map<*, *>) {
            value.forEachIndexed { i, item -> check(items as Map<String, Any?>, item, path + i.toString(), out) }
        }
        if (value is Map<*, *>) {
            val properties = node["properties"] as? Map<String, Any?> ?: emptyMap()
            val required = node["required"]
            if (required is List<*>) {
                for (key in required) if (!value.containsKey(key)) out += "${where(path + (key as String))}: is required."
            }
            val names = node["propertyNames"]
            val additional = node["additionalProperties"]
            for ((rawKey, item) in value) {
                val key = rawKey as String
                if (names is Map<*, *>) {
                    val inner = ArrayList<String>()
                    check(names as Map<String, Any?>, key, path, inner)
                    if (inner.isNotEmpty()) {
                        out += "$at: \"$key\" is not an allowed name."
                        continue
                    }
                }
                when {
                    key in properties -> check(properties[key] as Map<String, Any?>, item, path + key, out)
                    additional == false -> out += "$at: \"$key\" is not allowed."
                    additional is Map<*, *> -> check(additional as Map<String, Any?>, item, path + key, out)
                }
            }
        }
    }
}
