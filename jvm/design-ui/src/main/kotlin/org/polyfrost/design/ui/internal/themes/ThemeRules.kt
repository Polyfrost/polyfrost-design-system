package org.polyfrost.design.ui.internal.themes

import org.polyfrost.design.tokens.Scheme
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.blackOrWhite
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.fillForLabel
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.flatten
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.mixOklch
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.normalizeHex
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.parseHex
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.ratio
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.readable
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.toHex
import org.polyfrost.design.ui.internal.themes.ThemeColorMath.withAlpha
import java.nio.charset.StandardCharsets

internal sealed interface ColorExpr {
    class Literal(val hex: String) : ColorExpr
    class Seed(val name: String) : ColorExpr
    class Token(val name: String) : ColorExpr
    class Base(val name: String) : ColorExpr
    class Mode(val dark: ColorExpr, val light: ColorExpr) : ColorExpr
    class Mix(val from: ColorExpr, val to: ColorExpr, val amount: Double) : ColorExpr
    class Alpha(val color: ColorExpr, val amount: NumberExpr) : ColorExpr
    class BlackOrWhite(val on: List<ColorExpr>) : ColorExpr
    class Readable(val color: ColorExpr, val on: List<ColorExpr>, val target: NumberExpr, val fallback: ColorExpr) : ColorExpr
    class Flatten(val color: ColorExpr, val over: ColorExpr) : ColorExpr
    class FillForLabel(val fill: ColorExpr, val label: ColorExpr?, val overlays: List<ColorExpr>, val target: NumberExpr, val fallback: ColorExpr) : ColorExpr
}

internal sealed interface NumberExpr {
    class Constant(val value: Double) : NumberExpr
    class AlphaOf(val color: ColorExpr) : NumberExpr
}

internal sealed interface Condition {
    class HasSeed(val seed: String) : Condition
    class AnySeed(val any: List<String>, val none: List<String>) : Condition
    class Below(val color: ColorExpr, val on: ColorExpr, val target: NumberExpr) : Condition
}

internal class RuleStep(val condition: Condition?, val styles: List<String>?, val set: List<Pair<String, ColorExpr>>)

internal class GlassRules(
    val styles: List<String>,
    val reference: Double,
    val tokens: List<String>,
    val baseAlpha: List<Pair<String, List<String>>>,
)

internal class Oc1Color(val seed: String, val opaque: Boolean, val required: Boolean)

internal class Oc1Rules(
    val prefix: String,
    val maxLength: Int,
    val maxJsonBytes: Int,
    val version: Int,
    val styles: Map<String, String>,
    val modes: Map<String, String>,
    val colors: List<Pair<String, Oc1Color>>,
    val corners: Map<String, Double>,
    val defaultCorners: String,
    val fontNative: Map<String, String>,
    val fontFamilies: Map<String, String>,
    val fontSlots: Map<String, String>,
    val fontFamilyMaxLength: Int,
    val fontSizeAdjustMin: Double,
    val fontSizeAdjustMax: Double,
    val fontTextSlots: Map<String, String>,
    val fontKeepSlots: List<String>,
    val glassMin: Double,
    val glassMax: Double,
    val glassDefault: Double,
    val glassStyles: List<String>,
    val nameMaxLength: Int,
    val nameDefault: String,
    val nameRemove: List<String>,
    val nameRemoveControl: Boolean,
)

internal class ThemeRules(
    val base: Map<String, Map<String, String>>,
    val seeds: Map<String, String>,
    val rules: List<RuleStep>,
    val highContrastAccent: List<RuleStep>,
    val highContrastDerive: List<RuleStep>,
    val highContrastRingWidth: String,
    val highContrastGlass: Double,
    val color: ColorParams,
    val glass: GlassRules,
    val sharePrefix: String,
    val shareMaxLength: Int,
    val shareMaxJsonBytes: Int,
    val oc1: Oc1Rules,
) {
    companion object {
        val current: ThemeRules by lazy { load(resource("theme-rules.json")) }

        fun resource(name: String): Any? {
            val stream = ThemeRules::class.java.getResourceAsStream("/org/polyfrost/design/ui/theme/$name")
                ?: throw IllegalStateException("The design system resource $name is missing.")
            return ThemeJson.parse(stream.use { String(it.readBytes(), StandardCharsets.UTF_8) })
        }

        @Suppress("UNCHECKED_CAST")
        private fun obj(value: Any?): Map<String, Any?> = value as Map<String, Any?>

        private fun list(value: Any?): List<Any?> = value as List<*>

        private fun strings(value: Any?): List<String> = list(value).map { it as String }

        private fun num(value: Any?): Double = value as Double

        fun load(json: Any?): ThemeRules {
            val root = obj(json)
            require(num(root["format"]) == 1.0) { "Only theme rules format 1 is supported." }
            val hc = obj(root["highContrast"])
            val color = obj(root["color"])
            val share = obj(root["shareCode"])
            val oc1 = obj(root["oc1"])
            val glass = obj(oc1["glass"])
            val name = obj(oc1["name"])
            val font = obj(oc1["font"])
            val fonts = obj(oc1["fonts"])
            val sizeAdjust = obj(fonts["sizeAdjust"])
            val glassRules = obj(root["glass"])
            return ThemeRules(
                base = obj(root["base"]).mapValues { (_, modes) -> obj(modes).mapValues { it.value as String } },
                seeds = obj(root["seeds"]).mapValues { it.value as String },
                rules = steps(root["rules"]),
                highContrastAccent = steps(hc["accent"]),
                highContrastDerive = steps(hc["derive"]),
                highContrastRingWidth = hc["ringWidth"] as String,
                highContrastGlass = num(hc["glass"]),
                color = ColorParams(
                    num(color["achromaticChroma"]),
                    num(color["gamutTolerance"]),
                    num(color["gamutSteps"]).toInt(),
                    num(color["readableStep"]),
                ),
                glass = GlassRules(
                    styles = strings(glassRules["styles"]),
                    reference = num(glassRules["reference"]),
                    tokens = strings(glassRules["tokens"]),
                    baseAlpha = obj(glassRules["baseAlpha"]).map { (seed, tokens) -> seed to strings(tokens) },
                ),
                sharePrefix = share["prefix"] as String,
                shareMaxLength = num(share["maxLength"]).toInt(),
                shareMaxJsonBytes = num(share["maxJsonBytes"]).toInt(),
                oc1 = Oc1Rules(
                    prefix = oc1["prefix"] as String,
                    maxLength = num(oc1["maxLength"]).toInt(),
                    maxJsonBytes = num(oc1["maxJsonBytes"]).toInt(),
                    version = num(oc1["version"]).toInt(),
                    styles = obj(oc1["styles"]).mapValues { it.value as String },
                    modes = obj(oc1["modes"]).mapValues { it.value as String },
                    colors = obj(oc1["colors"]).map { (key, value) ->
                        val c = obj(value)
                        key to Oc1Color(c["seed"] as String, c["opaque"] as Boolean, c["required"] as Boolean)
                    },
                    corners = obj(oc1["corners"]).mapValues { num(it.value) },
                    defaultCorners = oc1["defaultCorners"] as String,
                    fontNative = obj(font["native"]).mapValues { it.value as String },
                    fontFamilies = obj(font["families"]).mapValues { it.value as String },
                    fontSlots = obj(font["slots"]).mapValues { it.value as String },
                    fontFamilyMaxLength = num(fonts["familyMaxLength"]).toInt(),
                    fontSizeAdjustMin = num(sizeAdjust["min"]),
                    fontSizeAdjustMax = num(sizeAdjust["max"]),
                    fontTextSlots = obj(fonts["textSlots"]).mapValues { it.value as String },
                    fontKeepSlots = strings(fonts["slots"]),
                    glassMin = num(glass["min"]),
                    glassMax = num(glass["max"]),
                    glassDefault = num(glass["default"]),
                    glassStyles = strings(glass["styles"]),
                    nameMaxLength = num(name["maxLength"]).toInt(),
                    nameDefault = name["default"] as String,
                    nameRemove = strings(name["remove"]),
                    nameRemoveControl = name["removeControl"] as Boolean,
                ),
            )
        }

        private fun steps(value: Any?): List<RuleStep> = list(value).map { raw ->
            val step = obj(raw)
            RuleStep(
                step["if"]?.let(::condition),
                step["styles"]?.let(::strings),
                obj(step["set"]).map { (key, expr) -> key to color(expr) },
            )
        }

        private fun condition(value: Any?): Condition {
            val cond = obj(value)
            return when {
                "hasSeed" in cond -> Condition.HasSeed(cond["hasSeed"] as String)
                "anySeed" in cond -> Condition.AnySeed(strings(cond["anySeed"]), cond["noSeed"]?.let(::strings) ?: emptyList())
                cond["op"] == "below" -> Condition.Below(color(cond["color"]), color(cond["on"]), number(cond["target"]))
                else -> throw IllegalArgumentException("Unknown rule condition ${ThemeJson.stringify(value)}.")
            }
        }

        private fun number(value: Any?): NumberExpr =
            if (value is Double) NumberExpr.Constant(value) else NumberExpr.AlphaOf(color(obj(value)["alphaOf"]))

        private fun color(value: Any?): ColorExpr {
            if (value is String) return ColorExpr.Literal(value)
            val expr = obj(value)
            return when {
                "seed" in expr -> ColorExpr.Seed(expr["seed"] as String)
                "token" in expr -> ColorExpr.Token(expr["token"] as String)
                "base" in expr -> ColorExpr.Base(expr["base"] as String)
                "mode" in expr -> obj(expr["mode"]).let { ColorExpr.Mode(color(it["dark"]), color(it["light"])) }
                else -> when (expr["op"]) {
                    "mix" -> ColorExpr.Mix(color(expr["from"]), color(expr["to"]), num(expr["amount"]))
                    "alpha" -> ColorExpr.Alpha(color(expr["color"]), number(expr["amount"]))
                    "blackOrWhite" -> ColorExpr.BlackOrWhite(list(expr["on"]).map(::color))
                    "readable" -> ColorExpr.Readable(color(expr["color"]), list(expr["on"]).map(::color), number(expr["target"]), color(expr["fallback"]))
                    "flatten" -> ColorExpr.Flatten(color(expr["color"]), color(expr["over"]))
                    "fillForLabel" -> ColorExpr.FillForLabel(
                        color(expr["fill"]),
                        expr["label"]?.let(::color),
                        list(expr["overlays"]).map(::color),
                        number(expr["target"]),
                        color(expr["fallback"]),
                    )
                    else -> throw IllegalArgumentException("Unknown rule operation ${ThemeJson.stringify(expr["op"])}.")
                }
            }
        }
    }
}

internal class RuleEnv(
    val seeds: Map<String, String>,
    val base: Map<String, String>,
    val tokens: MutableMap<String, String>,
    val mode: Scheme,
    val style: String,
    val rules: ThemeRules,
    val rgbSeeds: Set<String>,
) {
    fun number(expr: NumberExpr): Double = when (expr) {
        is NumberExpr.Constant -> expr.value
        is NumberExpr.AlphaOf -> parseHex(color(expr.color)).a
    }

    fun color(expr: ColorExpr): String = when (expr) {
        is ColorExpr.Literal -> normalizeHex(expr.hex)
        is ColorExpr.Seed -> {
            val value = seeds[expr.name]?.let { normalizeHex(it) } ?: lookup(base, rules.seeds[expr.name] ?: expr.name)
            if (expr.name in rgbSeeds) toHex(parseHex(value)) else value
        }
        is ColorExpr.Token -> lookup(tokens, expr.name)
        is ColorExpr.Base -> lookup(base, expr.name)
        is ColorExpr.Mode -> color(if (mode == Scheme.Light) expr.light else expr.dark)
        is ColorExpr.Mix -> mixOklch(color(expr.from), color(expr.to), expr.amount, rules.color)
        is ColorExpr.Alpha -> withAlpha(color(expr.color), number(expr.amount))
        is ColorExpr.BlackOrWhite -> blackOrWhite(expr.on.map(::color))
        is ColorExpr.Readable -> readable(color(expr.color), expr.on.map(::color), number(expr.target), rules.color) ?: color(expr.fallback)
        is ColorExpr.Flatten -> flatten(color(expr.color), color(expr.over))
        is ColorExpr.FillForLabel ->
            fillForLabel(color(expr.fill), expr.overlays.map(::color), number(expr.target), rules.color, expr.label?.let(::color)) ?: color(expr.fallback)
    }

    private fun lookup(map: Map<String, String>, key: String): String =
        map[key] ?: throw IllegalStateException("The theme rules refer to the unknown color token \"$key\".")

    private fun holds(condition: Condition): Boolean = when (condition) {
        is Condition.HasSeed -> condition.seed in seeds
        is Condition.AnySeed -> condition.any.any { it in seeds } && condition.none.none { it in seeds }
        is Condition.Below -> ratio(color(condition.color), color(condition.on)) < number(condition.target)
    }

    fun apply(steps: List<RuleStep>) {
        for (step in steps) {
            if (step.styles != null && style !in step.styles) continue
            if (step.condition != null && !holds(step.condition)) continue
            val values = step.set.map { (key, expr) -> key to color(expr) }
            for ((key, value) in values) tokens[key] = value
        }
    }
}
