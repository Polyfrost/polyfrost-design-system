@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.theme

import androidx.compose.foundation.shape.CornerBasedShape
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.host.FocusRingDefaults
import org.polyfrost.design.ui.internal.themes.Accent
import org.polyfrost.design.ui.internal.themes.Radii
import org.polyfrost.design.ui.internal.themes.UITheme
import org.polyfrost.design.ui.internal.themes.isCustom
import org.polyfrost.design.ui.internal.themes.resolvedRingWidth
import org.polyfrost.design.ui.internal.themes.resolvedStates
import org.polyfrost.design.ui.internal.themes.resolvedStatus

private val FILL_HOVER_ALPHA = 0.12f
private val FILL_PRESSED_ALPHA = 0.2f
private val STATUS_SUBTLE_DARK_ALPHA = 0.12f
private val STATUS_SUBTLE_LIGHT_ALPHA = 0.14f
private val STATUS_BORDER_ALPHA = 0.45f
private val DARK_SHADOW_BOOST = 2.2f
private val DARK_SHADOW_CAP = 0.85f

private val HighContrastRingDark = Color(0xFF3B54F6)

private val HighContrastRingLight = Color(0xFF2F41E3)

private val UnitDensity = Density(1f)

private val ReferenceSize = Size(1_000_000f, 1_000_000f)

@ExperimentalDesignUiApi
public fun PolyThemeData.toUiTheme(contrast: UiContrast = UiContrast.Normal, accent: Color = Accent): UiTheme {
    val last = lastAdapted
    if (last != null && last.matches(this, contrast, accent)) return last.theme
    return adapt(this, contrast, accent).also { lastAdapted = AdaptedTheme(this, contrast, accent, style, isLight, focusRingColor, it) }
}

private class AdaptedTheme(
    val source: PolyThemeData,
    val contrast: UiContrast,
    val accent: Color,
    val style: ThemeStyle,
    val light: Boolean,
    val ring: Color,
    val theme: UiTheme,
) {
    fun matches(source: PolyThemeData, contrast: UiContrast, accent: Color): Boolean =
        this.source === source && this.contrast == contrast && this.accent == accent &&
            style == source.style && light == source.isLight && ring == source.focusRingColor
}

@Volatile
private var lastAdapted: AdaptedTheme? = null

private fun adapt(theme: PolyThemeData, contrast: UiContrast, accent: Color): UiTheme {
    val light = theme.isLight
    val high = contrast == UiContrast.High
    val highContrastRing = if (light) HighContrastRingLight else HighContrastRingDark
    return UiTheme(
        name = theme.name,
        isLight = light,
        style = theme.style,
        contrast = contrast,
        translucent = theme.pageBackground.alpha < 1f,
        backgrounds = UiBackgrounds(
            well = theme.pageBackground,
            page = theme.pageBackground,
            chrome = theme.sidebarBackground,
            surface = theme.modCardBackground,
            control = theme.componentBackground,
            overlay = theme.popupBackground,
        ),
        text = UiTextColors(
            primary = theme.textColor,
            secondary = theme.textColorSecondary,
            link = accent.legibleOn(theme.pageSurface),
            disabled = theme.textColor.copy(alpha = theme.textColor.alpha * theme.disabledAlpha),
        ),
        borders = UiBorders(
            subtle = theme.borderColor,
            control = theme.borderColor,
            selected = if (high) highContrastRing else accent,
        ),
        accent = UiAccent(
            solid = accent,
            onSolid = theme.accentTextColor,
            ring = if (high && theme.style != ThemeStyle.Pixel && !(theme is UITheme && theme.isCustom) && theme.resolvedRingWidth == null) highContrastRing else theme.focusRingColor,
        ),
        status = theme.resolvedStatus ?: UiStatusPalette(
            danger = statusColors(theme.error, theme.onError, light),
            success = statusColors(theme.success, theme.onSuccess, light),
            warning = statusColors(theme.warning, readableOn(theme.warning), light),
            info = statusColors(theme.info, readableOn(theme.info), light),
        ),
        states = theme.resolvedStates ?: UiStateColors(
            hover = theme.textColor.copy(alpha = theme.hoverOverlayAlpha),
            pressed = theme.textColor.copy(alpha = theme.pressedOverlayAlpha),
            fillHover = Color.Black.copy(alpha = FILL_HOVER_ALPHA),
            fillPressed = Color.Black.copy(alpha = FILL_PRESSED_ALPHA),
        ),
        scrim = theme.scrimColor,
        shadows = UiShadows(
            enabled = theme.shadowEnabled,
            color = theme.shadowColor,
            raised = listOf(shadowLayer(theme.shadowColor, light, 1f, 2f, 0.12f), shadowLayer(theme.shadowColor, light, 3f, 8f, 0.10f)),
            dropdown = listOf(shadowLayer(theme.shadowColor, light, 4f, 8f, 0.12f), shadowLayer(theme.shadowColor, light, 12f, 28f, 0.16f)),
            dialog = listOf(shadowLayer(theme.shadowColor, light, 8f, 16f, 0.14f), shadowLayer(theme.shadowColor, light, 24f, 56f, 0.22f)),
        ),
        ringWidth = ringWidth(theme.resolvedRingWidth, high),
        radiusScale = theme.radiusScale(),
        fontFamily = theme.fontFamily,
    )
}

private fun ringWidth(resolved: Dp?, high: Boolean): Dp = when {
    resolved == null -> if (high) FocusRingDefaults.HighContrastWidth else FocusRingDefaults.Width
    high -> maxOf(resolved, FocusRingDefaults.HighContrastWidth)
    else -> resolved
}

private fun statusColors(tone: Color, onTone: Color, light: Boolean): UiStatusColors = UiStatusColors(
    solid = tone,
    onSolid = onTone,
    text = tone,
    subtle = tone.copy(alpha = tone.alpha * if (light) STATUS_SUBTLE_LIGHT_ALPHA else STATUS_SUBTLE_DARK_ALPHA),
    border = tone.copy(alpha = tone.alpha * STATUS_BORDER_ALPHA),
)

private fun readableOn(fill: Color): Color =
    if (Color.White.contrastAgainst(fill) >= Color.Black.contrastAgainst(fill)) Color.White else Color.Black

private fun shadowLayer(color: Color, light: Boolean, offsetY: Float, blur: Float, alpha: Float): UiShadowLayer {
    val strength = if (light) alpha else minOf(alpha * DARK_SHADOW_BOOST, DARK_SHADOW_CAP)
    return UiShadowLayer(0.dp, offsetY.dp, blur.dp, 0.dp, color.copy(alpha = color.alpha * strength))
}

private fun PolyThemeData.radiusScale(): Float {
    if (style == ThemeStyle.Pixel) return 0f
    val radius = buttonShape.fixedRadiusDp() ?: return 1f
    return radius / Radii.SM.value
}

private fun Shape.fixedRadiusDp(): Float? {
    if (this !is CornerBasedShape) return null
    val px = runCatching { topStart.toPx(ReferenceSize, UnitDensity) }.getOrDefault(Float.NaN)
    if (px.isNaN() || px >= ReferenceSize.minDimension / 2f) return null
    return px
}

internal fun UiTheme.pageSurface(): Color = backgrounds.page.compositeOver(if (isLight) Color.White else Color.Black)

internal val UiTheme.controlRadius: Dp get() = Radii.SM * radiusScale
