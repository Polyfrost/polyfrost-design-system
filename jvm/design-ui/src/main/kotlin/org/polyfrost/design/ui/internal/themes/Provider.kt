@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.themes

import androidx.compose.foundation.LocalScrollbarStyle
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import org.polyfrost.compose.host.LocalMaxDensity
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.components.themedScrollbarStyle
import org.polyfrost.design.ui.host.DesignUi
import kotlin.math.floor
import kotlin.math.round

@JvmField public val DESIGN_WIDTH_DP: Float = 1391f

@JvmField public val DESIGN_HEIGHT_DP: Float = 700f

@JvmField public val EDGE_MARGIN_FRACTION: Float = 0.9f

private var _accent by mutableStateOf(DesignUi.host.accent.color)

private var _chroma by mutableStateOf(DesignUi.host.accent.chroma)

private var _accentEnd by mutableStateOf<Color?>(null)

private fun paletteAccent(): Color? = DesignUi.host.activeTheme?.palette?.let(PaletteAccent::resolve)

public val Accent: Color get() = paletteAccent() ?: _accent

public val PlayerAccent: Color get() = _accent

public val AccentEnd: Color get() = paletteAccent() ?: _accentEnd ?: _accent

public val AccentGradient: Boolean get() = paletteAccent() == null && _accentEnd != null

public val AccentBrush: Brush get() = accentHorizontalBrush()

private val SheenBrush = Brush.verticalGradient(listOf(Color.White.copy(alpha = 0.2f), Color.White.copy(alpha = 0.04f)))

public val AccentSheen: Brush? get() = if (DesignUi.host.activeTheme?.isPolyGlass == true) SheenBrush else null

public fun accentHorizontalBrush(startX: Float = 0f, endX: Float = Float.POSITIVE_INFINITY): Brush =
    paletteAccent()?.let { SolidColor(it) } ?: _accentEnd?.let { Brush.horizontalGradient(listOf(_accent, it), startX, endX) } ?: SolidColor(_accent)

public fun updateAccent() {
    val accent = DesignUi.host.accent
    _accent = accent.color
    _chroma = accent.chroma
    _accentEnd = if (accent.chroma) null else accent.end
}

public val LocalTheme: ProvidableCompositionLocal<UITheme> = compositionLocalOf<UITheme> {
    runCatching { DesignUi.host.activeTheme }.getOrNull()
        ?: error("No theme is active yet. Install a PolyHost with an active theme before composing kit UI.")
}

internal val LocalThemeTarget = compositionLocalOf<UITheme?> { null }

private val GRID_ANCHOR_SP = 14f

private val EM_STEP_PX = 5f

private val MIN_EM_PX = 10f

private val UI_SCALE_SETTLE_MS = 400L

public var uiScalePercent: Float by mutableStateOf(100f)

public var pixelGridMode: Int by mutableStateOf(0)

private val UITheme.isMinecraft get() = isMinecraftStyle || pixelFont

private fun scrollbarStyle(theme: UITheme) = themedScrollbarStyle(theme.textColorSecondary, theme.scrollBarShape)

internal fun surfaceRatio(): Float = runCatching { DesignUi.host.surfaceRatio }.getOrNull()?.takeIf { it > 0f } ?: 1f

@Composable
private fun gridAnchorPx(scale: Float, anchorSp: Float = GRID_ANCHOR_SP): Float {
    val density = LocalDensity.current
    return anchorSp * density.fontScale * density.density * scale * surfaceRatio()
}

@Composable
public fun pixelGridScale(scale: Float, max: Float, anchorSp: Float = GRID_ANCHOR_SP): Float {
    if (scale <= 0f) return scale
    return scale * snapScaleToPixelGrid(gridAnchorPx(scale, anchorSp), max / scale)
}

@Composable
private fun pixelGridDensity(designWidth: Dp, designHeight: Dp, theme: UITheme): Density {
    val density = LocalDensity.current
    val window = LocalWindowInfo.current.containerSize
    val maxDensity = LocalMaxDensity.current
    val headroom = with(density) {
        minOf(
            (window.width  * EDGE_MARGIN_FRACTION) / designWidth.toPx(),
            (window.height * EDGE_MARGIN_FRACTION) / designHeight.toPx(),
        )
    }.coerceAtMost(maxDensity / density.density)
    var percent by remember { mutableStateOf(uiScalePercent) }
    LaunchedEffect(uiScalePercent) {
        if (percent != uiScalePercent) {
            delay(UI_SCALE_SETTLE_MS)
            percent = uiScalePercent
        }
    }
    val scale = pixelGridUiScale(gridAnchorPx(1f), headroom, percent, pixelGridMode, theme.isMinecraft)
    return remember(density, scale) {
        if (scale == 1f) density else Density(density.density * scale, density.fontScale)
    }
}

/**
 * Every theme starts from the grid-snapped fit so 100% is the same size whichever theme is active.
 * Only themes that snap (pixel fonts, or Pixel Grid set to Always) round the chosen percent too, so the
 * others keep smooth per-percent scaling. Pixel Grid set to Never uses the exact fit.
 * The window can cap the 100% size between two steps, so rounding never crosses the 100% size. When the window
 * can't fit even the smallest step, sizes below that step scale smoothly. A lower percent is never bigger.
 */
internal fun pixelGridUiScale(anchorPx: Float, headroom: Float, percent: Float, mode: Int, minecraftTheme: Boolean): Float {
    val base = if (mode == 2) headroom else snapScaleToPixelGrid(anchorPx, headroom)
    if (percent == 100f) return base
    val user = base * percent.coerceIn(50f, 200f) / 100f
    val snap = mode == 1 || (mode == 0 && minecraftTheme)
    if (!snap || maxOf(headroom, user) < MIN_EM_PX / anchorPx) return user
    val snapped = snapScaleToNearestStep(anchorPx, user)
    return if (percent < 100f) minOf(snapped, base) else maxOf(snapped, base)
}

internal fun snapScaleToPixelGrid(anchorPx: Float, max: Float): Float {
    if (anchorPx <= 0f) return 1f
    val fits = floor(anchorPx * max / EM_STEP_PX) * EM_STEP_PX
    val nearest = round(anchorPx / EM_STEP_PX) * EM_STEP_PX
    val em = maxOf(nearest, fits)
    val scale = em.coerceAtLeast(MIN_EM_PX) / anchorPx
    return if (scale <= max) scale else max
}

internal fun snapScaleToNearestStep(anchorPx: Float, scale: Float): Float {
    if (anchorPx <= 0f) return scale
    return (round(anchorPx * scale / EM_STEP_PX) * EM_STEP_PX).coerceAtLeast(MIN_EM_PX) / anchorPx
}

@Composable
public fun Theme(content: @Composable () -> Unit): Unit = Theme(pixelGrid = false, content = content)

@Composable
public fun Theme(
    pixelGrid: Boolean,
    designWidth: Dp = DESIGN_WIDTH_DP.dp,
    designHeight: Dp = DESIGN_HEIGHT_DP.dp,
    content: @Composable () -> Unit,
): Unit = ThemeWith(null, pixelGrid, designWidth, designHeight, content)

@Composable
public fun ThemeWith(
    theme: UITheme?,
    pixelGrid: Boolean,
    designWidth: Dp = DESIGN_WIDTH_DP.dp,
    designHeight: Dp = DESIGN_HEIGHT_DP.dp,
    content: @Composable () -> Unit,
) {
    SideEffect { updateAccent() }

    LaunchedEffect(_chroma) {
        while (_chroma) {
            withFrameNanos { }
            updateAccent()
        }
    }

    val target = theme ?: DesignUi.host.activeTheme ?: error("No active theme provided")
    val accent = Accent
    val opaque = ReduceTransparency.enabled
    val shown = target.withAccentText(target.accentTextOn(accent)).let { if (opaque) it.withOpaqueSurfaces() else it }
    val animated = animateTheme(shown)

    LaunchedEffect(target, accent, opaque) { if (theme == null) DesignUi.host.themeShown(target) }
    if (animated.isPolyGlass) GlassTintColor.Drive()

    CompositionLocalProvider(
        LocalTheme provides animated,
        LocalThemeTarget provides shown,
        LocalScrollbarStyle provides remember(animated.scrollBarShape, animated.textColorSecondary) { scrollbarStyle(animated) },
        LocalDensity provides if (pixelGrid) pixelGridDensity(designWidth, designHeight, target) else LocalDensity.current,
        content = content
    )
}
