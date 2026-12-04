package org.polyfrost.design.ui.internal.themes

internal class Rgba(val r: Double, val g: Double, val b: Double, val a: Double)

internal class ColorParams(val achromaticChroma: Double, val gamutTolerance: Double, val gamutSteps: Int, val readableStep: Double)

internal object ThemeColorMath {
    fun parseHex(hex: String): Rgba {
        val value = hex.replaceFirst("#", "")
        require(value.length == 6 || value.length == 8) { "Unsupported color \"$hex\"; use #RRGGBB or #RRGGBBAA." }
        return Rgba(
            value.substring(0, 2).toInt(16).toDouble(),
            value.substring(2, 4).toInt(16).toDouble(),
            value.substring(4, 6).toInt(16).toDouble(),
            if (value.length == 8) value.substring(6, 8).toInt(16) / 255.0 else 1.0,
        )
    }

    private fun byte(value: Double): String = Math.round(value).toString(16).padStart(2, '0').uppercase()

    fun toHex(color: Rgba): String = "#" + byte(color.r) + byte(color.g) + byte(color.b)

    fun toHex8(color: Rgba): String = if (color.a >= 1) toHex(color) else toHex(color) + byte(color.a * 255)

    fun withAlpha(hex: String, alpha: Double): String {
        val base = parseHex(hex)
        return toHex8(Rgba(base.r, base.g, base.b, base.a * alpha))
    }

    fun composite(top: Rgba, bottom: Rgba): Rgba {
        fun mix(t: Double, b: Double) = t * top.a + b * (1 - top.a)
        return Rgba(mix(top.r, bottom.r), mix(top.g, bottom.g), mix(top.b, bottom.b), 1.0)
    }

    fun flatten(hex: String, backdrop: String): String = toHex(composite(parseHex(hex), parseHex(backdrop)))

    private fun channel(value: Double): Double {
        val c = value / 255
        return if (c <= 0.04045) c / 12.92 else StrictMath.pow((c + 0.055) / 1.055, 2.4)
    }

    private fun unchannel(value: Double): Double {
        val v = Math.max(0.0, Math.min(1.0, value))
        return Math.round((if (v <= 0.0031308) 12.92 * v else 1.055 * StrictMath.pow(v, 1 / 2.4) - 0.055) * 255).toDouble()
    }

    fun luminance(color: Rgba): Double = 0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)

    fun contrast(foreground: Rgba, background: Rgba): Double {
        val fg = if (foreground.a < 1) composite(foreground, background) else foreground
        val x = luminance(fg)
        val y = luminance(background)
        val hi = if (x >= y) x else y
        val lo = if (x >= y) y else x
        return (hi + 0.05) / (lo + 0.05)
    }

    fun ratio(foreground: String, background: String): Double = contrast(parseHex(foreground), parseHex(background))

    fun hypot(vararg values: Double): Double {
        var max = 0.0
        for (v in values) if (Math.abs(v) > max) max = Math.abs(v)
        if (max == 0.0) return 0.0
        var sum = 0.0
        var compensation = 0.0
        for (v in values) {
            val n = Math.abs(v) / max
            val summand = n * n - compensation
            val preliminary = sum + summand
            compensation = (preliminary - sum) - summand
            sum = preliminary
        }
        return Math.sqrt(sum) * max
    }

    private fun oklab(color: Rgba): DoubleArray {
        val lr = channel(color.r)
        val lg = channel(color.g)
        val lb = channel(color.b)
        val l = StrictMath.cbrt(0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb)
        val m = StrictMath.cbrt(0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb)
        val s = StrictMath.cbrt(0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb)
        return doubleArrayOf(
            0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
            1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
            0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
        )
    }

    fun oklch(color: Rgba): DoubleArray {
        val lab = oklab(color)
        return doubleArrayOf(lab[0], hypot(lab[1], lab[2]), ((StrictMath.atan2(lab[2], lab[1]) * 180) / Math.PI + 360) % 360)
    }

    private fun oklchToLinear(l: Double, c: Double, h: Double): DoubleArray {
        val rad = (h * Math.PI) / 180
        val a = c * StrictMath.cos(rad)
        val b = c * StrictMath.sin(rad)
        val l1 = StrictMath.pow(l + 0.3963377774 * a + 0.2158037573 * b, 3.0)
        val m1 = StrictMath.pow(l - 0.1055613458 * a - 0.0638541728 * b, 3.0)
        val s1 = StrictMath.pow(l - 0.0894841775 * a - 1.291485548 * b, 3.0)
        return doubleArrayOf(
            4.0767416621 * l1 - 3.3077115913 * m1 + 0.2309699292 * s1,
            -1.2684380046 * l1 + 2.6097574011 * m1 - 0.3413193965 * s1,
            -0.0041960863 * l1 - 0.7034186147 * m1 + 1.707614701 * s1,
        )
    }

    private fun inGamut(l: Double, c: Double, h: Double, params: ColorParams): Boolean =
        oklchToLinear(l, c, h).all { it >= -params.gamutTolerance && it <= 1 + params.gamutTolerance }

    private fun fromOklch(l: Double, c: Double, h: Double): String {
        val linear = oklchToLinear(l, c, h)
        return toHex(Rgba(unchannel(linear[0]), unchannel(linear[1]), unchannel(linear[2]), 1.0))
    }

    fun tone(l: Double, c: Double, h: Double, params: ColorParams): String {
        if (inGamut(l, c, h, params)) return fromOklch(l, c, h)
        var lo = 0.0
        var hi = c
        repeat(params.gamutSteps) {
            val mid = (lo + hi) / 2
            if (inGamut(l, mid, h, params)) lo = mid else hi = mid
        }
        return fromOklch(l, lo, h)
    }

    fun normalizeHex(hex: String): String = toHex8(parseHex(hex))

    fun mixOklch(from: String, to: String, amount: Double, params: ColorParams): String {
        val a = parseHex(from)
        val b = parseHex(to)
        val (l1, c1, h1) = oklch(a)
        val (l2, c2, h2) = oklch(b)
        val achromatic = params.achromaticChroma
        var hue = 0.0
        if (c1 < achromatic && c2 >= achromatic) {
            hue = h2
        } else if (c2 < achromatic && c1 >= achromatic) {
            hue = h1
        } else if (c1 >= achromatic && c2 >= achromatic) {
            var delta = h2 - h1
            if (delta > 180) delta -= 360 else if (delta < -180) delta += 360
            hue = (((h1 + delta * amount) % 360) + 360) % 360
        }
        val rgb = parseHex(tone(l1 + (l2 - l1) * amount, c1 + (c2 - c1) * amount, hue, params))
        return toHex8(Rgba(rgb.r, rgb.g, rgb.b, a.a + (b.a - a.a) * amount))
    }

    fun blackOrWhite(fills: List<String>): String {
        fun worst(label: String) = fills.minOf { ratio(label, it) }
        return if (worst("#FFFFFF") >= worst("#000000")) "#FFFFFF" else "#000000"
    }

    fun readable(hex: String, backgrounds: List<String>, target: Double, params: ColorParams): String? {
        fun passes(color: String) = backgrounds.all { ratio(color, it) >= target }
        val source = parseHex(hex)
        if (passes(hex)) return toHex8(source)
        val failing = backgrounds.first { ratio(hex, it) < target }
        val up = ratio("#FFFFFF", failing) > ratio("#000000", failing)
        return search(source, up, params, ::passes) ?: search(source, !up, params, ::passes)
    }

    private fun search(source: Rgba, up: Boolean, params: ColorParams, accept: (String) -> Boolean): String? {
        val (l, c, h) = oklch(source)
        val step = params.readableStep
        var i = 1
        while (true) {
            val next = Math.max(0.0, Math.min(1.0, if (up) l + i * step else l - i * step))
            val rgb = parseHex(tone(next, c, h, params))
            val candidate = toHex8(Rgba(rgb.r, rgb.g, rgb.b, source.a))
            if (accept(candidate)) return candidate
            if (next == 0.0 || next == 1.0) return null
            i++
        }
    }

    fun fillForLabel(fill: String, overlays: List<String>, target: Double, params: ColorParams, label: String? = null): String? {
        fun states(f: String) = listOf(f) + overlays.map { flatten(it, f) }
        fun worst(label: String, f: String) = states(f).minOf { ratio(label, it) }
        val source = parseHex(fill)
        if (label != null) {
            fun fits(f: String) = worst(label, f) >= target
            if (fits(fill)) return toHex8(source)
            val up = ratio("#FFFFFF", label) > ratio("#000000", label)
            return search(source, up, params, ::fits) ?: search(source, !up, params, ::fits)
        }
        fun reads(f: String) = Math.max(worst("#FFFFFF", f), worst("#000000", f)) >= target
        if (reads(fill)) return toHex8(source)
        val darken = blackOrWhite(states(fill)) == "#FFFFFF"
        return search(source, !darken, params, ::reads)
    }
}
