@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.themes

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.theme.PolyTheme
import org.polyfrost.design.ui.theme.PolyTypography
import org.polyfrost.design.ui.theme.PolyThemeData
import org.polyfrost.design.ui.theme.ThemeStyle
import org.polyfrost.design.ui.theme.UiStateColors
import org.polyfrost.design.ui.theme.UiStatusPalette
import java.util.concurrent.ConcurrentHashMap

/** Sets a panel background color's alpha from an opacity percentage between 0 and 100 */
public fun Color.withOpacityPercent(percent: Float): Color =
    copy(alpha = (percent / 100f).coerceIn(0f, 1f))

@JvmField public val DEFAULT_PAGE_OPACITY: Float = 88f

@JvmField public val DEFAULT_SIDEBAR_OPACITY: Float = 80f

public fun Color.scaleOpacity(percent: Float, defaultPercent: Float): Color {
    val scaled = if (percent <= defaultPercent) {
        alpha * percent / defaultPercent
    } else {
        alpha + (1f - alpha) * (percent - defaultPercent) / (100f - defaultPercent)
    }
    return copy(alpha = scaled.coerceIn(0f, 1f))
}

public fun glassOpacity(percent: Float, defaultPercent: Float): Float =
    (percent / defaultPercent).coerceIn(0f, 1f)

public fun UITheme.surfaceOpacity(color: Color, percent: Float, defaultPercent: Float): Color =
    if (isPolyGlass) color.scaleOpacity(percent, defaultPercent) else color.withOpacityPercent(percent)

public val UITheme.isCustom: Boolean get() = previewImage.startsWith("custom-")

internal val PolyThemeData.resolvedStatus: UiStatusPalette? get() = (this as? UITheme)?.statusPalette

internal val PolyThemeData.resolvedStates: UiStateColors? get() = (this as? UITheme)?.stateColors

internal val PolyThemeData.resolvedRingWidth: Dp? get() = (this as? UITheme)?.ringWidth

public fun UITheme.accentTextOn(accent: Color): Color =
    if (contrastRatio(accentTextColor, accent) < 3f) readableOn(accent) else accentTextColor

public fun contrastRatio(foreground: Color, background: Color): Float {
    val bg = background.copy(alpha = 1f)
    val la = foreground.compositeOver(bg).luminance()
    val lb = bg.luminance()
    return (maxOf(la, lb) + 0.05f) / (minOf(la, lb) + 0.05f)
}

public fun readableOn(color: Color): Color =
    if (contrastRatio(Color.White, color) >= contrastRatio(Color.Black, color)) Color.White else Color.Black

public data class UITheme(
    val previewImage: String,
    override val name: String,

    override val pageBackground: Color,
    override val sidebarBackground: Color,
    override val chipBackground: Color,
    override val modCardBackground: Color,
    override val componentBackground: Color,
    override val popupBackground: Color,

    override val borderColor: Color,
    override val textColor: Color,
    override val textColorSecondary: Color,
    override val accentTextColor: Color,

    override val shadowColor: Color,
    override val controlThumbColor: Color,
    override val favoriteColor: Color,

    override val shadowEnabled: Boolean,

    override val backgroundShape: Shape,
    override val sideBarNavigationEntryShape: Shape,
    override val modCardShape: Shape,
    override val checkBoxShape: Shape,
    override val buttonShape: Shape,
    override val popupShape: Shape,
    override val circleShape: Shape,

    val branding: UIBranding,
    override val typography: UITypography,
    val iconOverrides: Map<String, String> = emptyMap(),
) : PolyThemeData() {
    override val fontFamily: FontFamily get() = typography.family

    override val logoPath: String get() = brandedLogoPath(this)

    override var controlTrackColor: Color = DefaultControlTrackColor
        private set

    override val style: ThemeStyle
        get() = when {
            isMinecraftStyle -> ThemeStyle.Pixel
            previewImage in glassStyleThemes -> ThemeStyle.Glass
            else -> ThemeStyle.Flat
        }

    override val focusRingColor: Color
        get() = semanticColors[previewImage]?.focusRing ?: if (isMinecraftStyle) (if (isLight) Color.Black else Color.White) else Accent

    override val error: Color get() = semanticColors[previewImage]?.error ?: super.error

    override val onError: Color get() = semanticColors[previewImage]?.onError ?: super.onError

    override val warning: Color get() = semanticColors[previewImage]?.warning ?: super.warning

    override val success: Color get() = semanticColors[previewImage]?.success ?: super.success

    override val onSuccess: Color get() = semanticColors[previewImage]?.onSuccess ?: super.onSuccess

    override val info: Color get() = semanticColors[previewImage]?.info ?: super.info

    override val scrimColor: Color get() = semanticColors[previewImage]?.scrim ?: super.scrimColor

    internal val statusPalette: UiStatusPalette? get() = semanticColors[previewImage]?.status

    internal val stateColors: UiStateColors? get() = semanticColors[previewImage]?.states

    internal val ringWidth: Dp? get() = semanticColors[previewImage]?.ringWidth

    override val accentBrush: Brush get() = AccentBrush

    private var lightMode: Boolean? = null

    override val isLight: Boolean get() = lightMode ?: super.isLight

    internal val explicitLightMode: Boolean? get() = lightMode

    public fun withControlTrackColor(color: Color): UITheme =
        copy().also {
            it.controlTrackColor = color
            it.lightMode = lightMode
        }

    internal fun withLightMode(light: Boolean): UITheme =
        if (light == isLight) this else withExplicitLightMode(light)

    internal fun withLightModeOf(source: UITheme): UITheme =
        source.lightMode?.let { withExplicitLightMode(it) } ?: withLightMode(source.isLight)

    internal fun withExplicitLightMode(light: Boolean): UITheme =
        if (lightMode == light) this else copy().also {
            it.controlTrackColor = controlTrackColor
            it.lightMode = light
        }

    internal fun withAccentText(color: Color): UITheme =
        if (color == accentTextColor) this else copy(accentTextColor = color).also {
            it.controlTrackColor = controlTrackColor
            it.lightMode = lightMode
        }

    public fun withOpaqueSurfaces(): UITheme {
        val page = pageBackground.copy(alpha = 1f)
        return copy(
            pageBackground = page,
            sidebarBackground = sidebarBackground.compositeOver(page),
            chipBackground = chipBackground.compositeOver(page),
            modCardBackground = modCardBackground.compositeOver(page),
            componentBackground = componentBackground.compositeOver(page),
            popupBackground = popupBackground.compositeOver(page),
        ).also {
            it.controlTrackColor = controlTrackColor
            it.lightMode = lightMode
        }
    }

    // The shapes below are kept out of the constructor. PolyPlus calls the generated copy() with the
    // exact signature it was compiled against, so a new constructor parameter crashes every released
    // build of it on startup. They are looked up by theme id so they also survive that copy()
    val modIconShape: Shape get() = (extraShapes[previewImage] ?: DefaultExtraShapes).first

    val scrollBarShape: Shape get() = (extraShapes[previewImage] ?: DefaultExtraShapes).second

    public fun withShapes(modIconShape: Shape, scrollBarShape: Shape): UITheme =
        also { extraShapes[previewImage] = modIconShape to scrollBarShape }

    val glowEnabled: Boolean get() = previewImage !in glowlessThemes

    public fun withoutGlow(): UITheme =
        also { glowlessThemes += previewImage }

    val insetModFooter: Boolean get() = previewImage in insetFooterThemes

    public fun withInsetModFooter(): UITheme =
        also { insetFooterThemes += previewImage }

    override val translucentSelection: Boolean get() = previewImage in translucentSelectionThemes

    public fun withTranslucentSelection(): UITheme =
        also { translucentSelectionThemes += previewImage }

    val isPolyGlass: Boolean get() = previewImage in polyGlassThemes

    public fun withPolyGlass(): UITheme =
        also {
            polyGlassThemes += previewImage
            glassStyleThemes += previewImage
        }

    public fun withoutGlassEffects(): UITheme =
        also {
            polyGlassThemes -= previewImage
            cursorEffectThemes -= previewImage
        }

    val cursorEffects: Boolean get() = previewImage in cursorEffectThemes

    public fun withCursorEffects(): UITheme =
        also { cursorEffectThemes += previewImage }

    val isMinecraftStyle: Boolean get() = previewImage in minecraftStyleThemes

    val pixelFont: Boolean get() = typography.pixelText || typography.family == MinecraftTypography.family

    public fun withMinecraftStyle(): UITheme =
        also { minecraftStyleThemes += previewImage }

    internal fun withSemanticColors(colors: UISemanticColors): UITheme =
        also { semanticColors[previewImage] = colors }

    public companion object {
        public val DefaultControlTrackColor: Color = Color(0xFF74777F)

        private val DefaultExtraShapes: Pair<Shape, Shape> = RoundedCornerShape(4.dp) to RoundedCornerShape(8.dp)

        private val extraShapes = ConcurrentHashMap<String, Pair<Shape, Shape>>()

        private val glowlessThemes: MutableSet<String> = ConcurrentHashMap.newKeySet()

        private val insetFooterThemes: MutableSet<String> = ConcurrentHashMap.newKeySet()

        private val translucentSelectionThemes: MutableSet<String> = ConcurrentHashMap.newKeySet()

        private val polyGlassThemes: MutableSet<String> = ConcurrentHashMap.newKeySet()

        private val cursorEffectThemes: MutableSet<String> = ConcurrentHashMap.newKeySet()

        private val minecraftStyleThemes: MutableSet<String> = ConcurrentHashMap.newKeySet()

        private val glassStyleThemes: MutableSet<String> = ConcurrentHashMap.newKeySet()

        private val semanticColors = ConcurrentHashMap<String, UISemanticColors>()

        private val keyedFlags: List<MutableSet<String>>
            get() = listOf(glowlessThemes, insetFooterThemes, translucentSelectionThemes, polyGlassThemes, cursorEffectThemes, minecraftStyleThemes, glassStyleThemes)

        public fun copyExtras(from: String, to: String) {
            if (from == to) return
            for (set in keyedFlags) {
                if (from in set) set += to else set -= to
            }
            val shapes = extraShapes[from]
            if (shapes != null) extraShapes[to] = shapes else extraShapes.remove(to)
            val colors = semanticColors[from]
            if (colors != null) semanticColors[to] = colors else semanticColors.remove(to)
        }

        public fun clearExtras(id: String) {
            for (set in keyedFlags) set -= id
            extraShapes.remove(id)
            semanticColors.remove(id)
        }
    }
}

internal class UISemanticColors(
    val error: Color,
    val onError: Color,
    val warning: Color,
    val success: Color,
    val onSuccess: Color,
    val info: Color,
    val scrim: Color,
    val focusRing: Color,
    val status: UiStatusPalette? = null,
    val states: UiStateColors? = null,
    val ringWidth: Dp? = null,
)

public data class UIBranding(
    val logoPath: String
)

public data class UITypography @JvmOverloads constructor(
    val family: FontFamily,
    val styles: PolyTypography? = null,
) : PolyTypography(styles ?: PolyTypography(family)) {
    internal var pixelText: Boolean = false
        private set

    internal constructor(family: FontFamily, styles: PolyTypography?, pixelText: Boolean) : this(family, styles) {
        this.pixelText = pixelText
    }
}

private fun brandedLogoPath(theme: UITheme): String = PolyTheme.logoOverride ?: theme.branding.logoPath
