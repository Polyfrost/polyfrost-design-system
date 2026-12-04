@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.themes

import org.polyfrost.design.tokens.Contrast
import org.polyfrost.design.tokens.Focus
import org.polyfrost.design.tokens.PolyGlass
import org.polyfrost.design.tokens.Scheme
import org.polyfrost.design.tokens.Style
import org.polyfrost.design.tokens.Theme
import org.polyfrost.design.tokens.Themes
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.composite
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.contrast
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.normalizeHex
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.parseHex
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.toHex
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.toHex8
import org.polyfrost.design.ui.theme.ContrastFailure
import org.polyfrost.design.ui.theme.FontSlot
import org.polyfrost.design.ui.theme.FontSlotSpec
import org.polyfrost.design.ui.theme.InvalidThemeException
import org.polyfrost.design.ui.theme.ResolvedTheme
import org.polyfrost.design.ui.theme.ThemeFile
import org.polyfrost.design.ui.theme.ThemeStyle

internal object ThemeSpec {
    val TOKENS: List<String> = listOf(
        "bg.well", "bg.page", "bg.chrome", "bg.surface", "bg.control", "bg.overlay",
        "text.primary", "text.secondary", "text.link", "text.disabled",
        "border.subtle", "border.control", "border.selected",
        "accent.solid", "accent.on-solid", "accent.ring",
    ) + listOf("danger", "success", "warning", "info").flatMap { s ->
        listOf("solid", "on-solid", "text", "subtle", "border").map { "status.$s.$it" }
    } + listOf("state.hover", "state.pressed", "state.fill-hover", "state.fill-pressed", "scrim", "shadow.color")

    private val BACKGROUNDS = listOf("bg.well", "bg.page", "bg.chrome", "bg.surface", "bg.control", "bg.overlay")
    private val STATUSES = listOf("danger", "success", "warning", "info")

    private val schema: ThemeSchema by lazy {
        @Suppress("UNCHECKED_CAST")
        ThemeSchema(ThemeRules.resource("theme.schema.json") as Map<String, Any?>)
    }

    fun styleOf(name: String): ThemeStyle = when (name) {
        "polyglass" -> ThemeStyle.Glass
        "pixel" -> ThemeStyle.Pixel
        else -> ThemeStyle.Flat
    }

    fun validate(value: Any?): List<String> = schema.validate(value)

    @Suppress("UNCHECKED_CAST")
    fun load(value: Any?, heading: String): ThemeFile {
        val problems = validate(value)
        if (problems.isNotEmpty()) throw InvalidThemeException(heading + "\n" + problems.joinToString("\n") { "  $it" }, problems)
        return ThemeFile(value as Map<String, Any?>)
    }

    fun fontsOf(json: Map<String, Any?>): Map<FontSlot, FontSlotSpec> {
        val fonts = json["fonts"] as Map<*, *>? ?: return emptyMap()
        val out = LinkedHashMap<FontSlot, FontSlotSpec>()
        for ((key, raw) in fonts) {
            val slot = FontSlot.fromId(key as String) ?: continue
            val font = raw as Map<*, *>
            out[slot] = FontSlotSpec(
                family = font["family"] as String,
                files = (font["files"] as List<*>?)?.map { it as String } ?: emptyList(),
                fallback = (font["fallback"] as List<*>?)?.map { it as String } ?: emptyList(),
                sizeAdjust = (font["size-adjust"] as Double?)?.toFloat() ?: 1f,
                pixelSize = (font["pixel-size"] as Double?)?.toFloat(),
            )
        }
        return out
    }

    private fun themeId(theme: Theme): String = listOfNotNull(
        if (theme.scheme == Scheme.Light) "light" else "dark",
        when (theme.style) {
            Style.Flat -> null
            Style.Glass -> "glass"
            Style.Pixel -> "pixel"
        },
        if (theme.contrast == Contrast.High) "hc" else null,
    ).joinToString("-")

    private fun hex(argb: Int): String {
        val rgb = toHex(Rgba(((argb shr 16) and 0xFF).toDouble(), ((argb shr 8) and 0xFF).toDouble(), (argb and 0xFF).toDouble(), 1.0))
        val alpha = argb ushr 24
        return if (alpha == 0xFF) rgb else rgb + alpha.toString(16).padStart(2, '0').uppercase()
    }

    private fun argb(hex: String): Int = normalizeHex(hex).let {
        val rgb = it.substring(1, 7).toInt(16)
        val alpha = if (it.length == 9) it.substring(7, 9).toInt(16) else 0xFF
        (alpha shl 24) or rgb
    }

    private fun decimal(value: Float): Double = value.toString().toDouble()

    fun colorsOf(theme: Theme): Map<String, String> {
        val values = listOf(
            theme.bgWell, theme.bgPage, theme.bgChrome, theme.bgSurface, theme.bgControl, theme.bgOverlay,
            theme.textPrimary, theme.textSecondary, theme.textLink, theme.textDisabled,
            theme.borderSubtle, theme.borderControl, theme.borderSelected,
            theme.accentSolid, theme.accentOnSolid, theme.accentRing,
            theme.statusDangerSolid, theme.statusDangerOnSolid, theme.statusDangerText, theme.statusDangerSubtle, theme.statusDangerBorder,
            theme.statusSuccessSolid, theme.statusSuccessOnSolid, theme.statusSuccessText, theme.statusSuccessSubtle, theme.statusSuccessBorder,
            theme.statusWarningSolid, theme.statusWarningOnSolid, theme.statusWarningText, theme.statusWarningSubtle, theme.statusWarningBorder,
            theme.statusInfoSolid, theme.statusInfoOnSolid, theme.statusInfoText, theme.statusInfoSubtle, theme.statusInfoBorder,
            theme.stateHover, theme.statePressed, theme.stateFillHover, theme.stateFillPressed, theme.scrim, theme.shadowColor,
        )
        val out = LinkedHashMap<String, String>()
        TOKENS.forEachIndexed { i, token -> out[token] = hex(values[i]) }
        return out
    }

    fun baseOf(style: String, mode: Scheme, rules: ThemeRules): Theme {
        val id = rules.base[style]?.get(if (mode == Scheme.Light) "light" else "dark")
            ?: throw IllegalStateException("The theme rules have no base theme for $style.")
        return Themes.ALL.firstOrNull { themeId(it) == id } ?: throw IllegalStateException("The base theme $id is not built in.")
    }

    private fun dimension(path: String): Double = when (path) {
        "focus.ring" -> decimal(Focus.RING)
        "focus.gap" -> decimal(Focus.GAP)
        "focus.ring-high-contrast" -> decimal(Focus.RING_HIGH_CONTRAST)
        else -> throw IllegalStateException("The theme rules refer to the unknown dimension token \"$path\".")
    }

    private fun glassed(hex: String, glass: Double, reference: Double): String {
        val color = parseHex(hex)
        val alpha = Math.round(color.a * 255)
        if (alpha >= 255) return hex
        return toHex8(Rgba(color.r, color.g, color.b, Math.round(255 - ((255 - alpha) * glass) / reference) / 255.0))
    }

    @Suppress("UNCHECKED_CAST")
    private fun strings(json: Map<String, Any?>, key: String): Map<String, String> = (json[key] as Map<String, String>?) ?: emptyMap()

    fun resolve(file: ThemeFile, highContrast: Boolean): ResolvedTheme {
        val json = file.json
        val rules = ThemeRules.current
        val style = json["style"] as String
        val mode = file.scheme
        val base = baseOf(style, mode, rules)
        val baseColors = colorsOf(base)
        val scale = rules.glass
        val glassStyle = style in scale.styles
        val rgbSeeds = if (glassStyle) scale.baseAlpha.map { it.first }.toSet() else emptySet()
        val env = RuleEnv(strings(json, "seeds"), baseColors, LinkedHashMap(baseColors), mode, style, rules, rgbSeeds)
        env.apply(rules.rules)
        if (glassStyle) {
            for ((seed, keys) in scale.baseAlpha) {
                val value = env.seeds[seed] ?: continue
                for (key in keys) {
                    val color = parseHex(env.tokens.getValue(key))
                    val alpha = parseHex(if (value.length == 9) value else baseColors.getValue(key)).a
                    env.tokens[key] = toHex8(Rgba(color.r, color.g, color.b, alpha))
                }
            }
        }
        for ((key, value) in strings(json, "tokens")) env.tokens[key] = normalizeHex(value)

        var glass: Double? = if (style == "polyglass") json["glass"] as Double? else 0.0
        if (glassStyle) {
            val amount = if (highContrast) rules.highContrastGlass else (json["glass"] as Double? ?: scale.reference)
            for (key in scale.tokens) env.tokens[key] = glassed(env.tokens.getValue(key), amount, scale.reference)
        }
        var ringWidth = decimal(base.ringWidth)
        if (highContrast) {
            env.apply(rules.highContrastAccent)
            env.apply(rules.highContrastDerive)
            for ((key, value) in strings(json, "high-contrast")) env.tokens[key] = normalizeHex(value)
            ringWidth = dimension(rules.highContrastRingWidth)
            glass = rules.highContrastGlass
        }

        val colors = LinkedHashMap<String, String>()
        for (token in TOKENS) colors[token] = env.tokens.getValue(token)
        val translucent = style == "polyglass" && glass != 0.0
        val radiusScale = ((json["shape"] as Map<*, *>?)?.get("radius-scale") as Double?) ?: decimal(base.radiusScale)
        val failing = checks(colors, mode, highContrast, translucent).filter { it.ratio + 1e-9 < it.minimum }.map {
            ContrastFailure(it.foreground, it.background, it.ratio.toFloat(), it.minimum.toFloat())
        }

        return ResolvedTheme(
            id = file.id,
            name = file.name,
            style = file.style,
            scheme = mode,
            highContrast = highContrast,
            colors = colors.mapValues { argb(it.value) },
            radiusScale = radiusScale.toFloat(),
            glass = glass?.toFloat(),
            ringWidth = ringWidth.toFloat(),
            translucent = translucent,
            fonts = fontsOf(json),
            failing = failing,
        )
    }

    private class Check(val foreground: String, val background: String, val ratio: Double, val minimum: Double)

    private fun pairs(high: Boolean): List<Triple<String, String, Double>> {
        val text = if (high) 7.0 else 4.5
        val list = ArrayList<Triple<String, String, Double>>()
        for (bg in BACKGROUNDS) {
            list += Triple("text.primary", bg, 7.0)
            list += Triple("text.secondary", bg, text)
            list += Triple("text.link", bg, text)
            list += Triple("border.control", bg, 3.0)
            for (s in STATUSES) list += Triple("status.$s.text", bg, text)
        }
        for (s in STATUSES) {
            list += Triple("status.$s.text", "status.$s.subtle", text)
            list += Triple("status.$s.on-solid", "status.$s.solid", text)
            list += Triple("status.$s.on-solid", "status.$s.solid+fill-hover", 4.5)
            list += Triple("status.$s.on-solid", "status.$s.solid+fill-pressed", 4.5)
        }
        list += Triple("accent.on-solid", "accent.solid", text)
        list += Triple("accent.on-solid", "accent.solid+fill-hover", 4.5)
        list += Triple("accent.on-solid", "accent.solid+fill-pressed", 4.5)
        list += Triple("accent.ring", "bg.page", 3.0)
        if (high) {
            list += Triple("border.subtle", "bg.surface", 3.0)
            list += Triple("border.subtle", "bg.control", 3.0)
            list += Triple("accent.ring", "bg.surface", 3.0)
        }
        return list
    }

    private fun floor(colors: Map<String, String>, key: String, minimum: Double): Rgba {
        val c = parseHex(colors.getValue(key))
        return Rgba(c.r, c.g, c.b, Math.max(c.a, minimum))
    }

    private fun backdrops(colors: Map<String, String>, mode: Scheme, translucent: Boolean): List<Map<String, String>> {
        if (!translucent) return listOf(BACKGROUNDS.associateWith { toHex(parseHex(colors.getValue(it))) })
        val window = decimal(if (mode == Scheme.Light) PolyGlass.Light.FLOOR_WINDOW else PolyGlass.Dark.FLOOR_WINDOW)
        val sidebar = decimal(if (mode == Scheme.Light) PolyGlass.Light.FLOOR_SIDEBAR else PolyGlass.Dark.FLOOR_SIDEBAR)
        val popup = decimal(if (mode == Scheme.Light) PolyGlass.Light.FLOOR_POPUP else PolyGlass.Dark.FLOOR_POPUP)
        return listOf("#000000", "#FFFFFF").map { world ->
            val back = parseHex(world)
            val page = composite(floor(colors, "bg.page", window), back)
            fun on(key: String) = toHex(composite(parseHex(colors.getValue(key)), page))
            mapOf(
                "bg.well" to toHex(composite(floor(colors, "bg.well", window), back)),
                "bg.page" to toHex(page),
                "bg.chrome" to toHex(composite(floor(colors, "bg.chrome", sidebar), page)),
                "bg.surface" to on("bg.surface"),
                "bg.control" to on("bg.control"),
                "bg.overlay" to toHex(composite(floor(colors, "bg.overlay", popup), back)),
            )
        }
    }

    private fun backgrounds(colors: Map<String, String>, key: String, surfaces: Map<String, String>): List<String> {
        surfaces[key]?.let { return listOf(it) }
        val base = key.substringBefore('+')
        val overlay = if ('+' in key) key.substringAfter('+') else null
        val color = parseHex(colors.getValue(base))
        val unders = if (key.endsWith(".subtle")) listOf("bg.surface") else BACKGROUNDS
        val fills = if (color.a < 1) unders.map { composite(color, parseHex(surfaces.getValue(it))) } else listOf(color)
        return fills.map { fill -> toHex(if (overlay != null) composite(parseHex(colors.getValue("state.$overlay")), fill) else fill) }
    }

    private fun checks(colors: Map<String, String>, mode: Scheme, high: Boolean, translucent: Boolean): List<Check> {
        val worlds = backdrops(colors, mode, translucent)
        return pairs(high).map { (fg, bg, minimum) ->
            val ratio = worlds.minOf { surfaces ->
                backgrounds(colors, bg, surfaces).minOf { contrast(parseHex(colors.getValue(fg)), parseHex(it)) }
            }
            Check(fg, bg, ratio, minimum)
        }
    }
}
