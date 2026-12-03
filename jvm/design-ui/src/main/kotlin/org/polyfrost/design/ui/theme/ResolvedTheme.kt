package org.polyfrost.design.ui.theme

import org.polyfrost.design.tokens.Scheme
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.themes.ResolvedThemes

@ExperimentalDesignUiApi
public class ContrastFailure internal constructor(
    public val foreground: String,
    public val background: String,
    public val ratio: Float,
    public val minimum: Float,
) {
    override fun toString(): String = "$foreground on $background: $ratio, needs $minimum"
}

@ExperimentalDesignUiApi
public class ResolvedTheme internal constructor(
    public val id: String,
    public val name: String,
    public val style: ThemeStyle,
    public val scheme: Scheme,
    public val highContrast: Boolean,
    public val colors: Map<String, Int>,
    public val radiusScale: Float,
    public val glass: Float?,
    public val ringWidth: Float,
    public val translucent: Boolean,
    public val fonts: Map<FontSlot, FontSlotSpec>,
    public val failing: List<ContrastFailure>,
) {
    public fun color(token: String): Int = colors[token] ?: throw IllegalArgumentException("Unknown color token \"$token\".")

    public fun toPolyThemeData(): PolyThemeData = ResolvedThemes.polyThemeData(this)

    public fun toPolyThemeData(fonts: LoadedFonts): PolyThemeData = fonts.applyTo(ResolvedThemes.polyThemeData(this))

    public fun toUiTheme(): UiTheme = ResolvedThemes.uiTheme(this)

    public fun toUiTheme(fonts: LoadedFonts): UiTheme = ResolvedThemes.uiTheme(this, fonts)
}
