@file:OptIn(ExperimentalDesignUiApi::class, InternalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.unit.dp
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.InternalDesignUiApi
import org.polyfrost.design.ui.internal.components.backdropBlur
import org.polyfrost.design.ui.internal.components.shellTransition
import org.polyfrost.design.ui.internal.themes.ProvideUIThemeVariant
import org.polyfrost.design.ui.theme.PolyTheme
import org.polyfrost.design.ui.theme.PolyThemeData
import org.polyfrost.design.ui.theme.ThemeStyle
import org.polyfrost.design.ui.internal.components.hoverGlow as internalHoverGlow
import org.polyfrost.design.ui.internal.components.polyGlassSurface as internalPolyGlassSurface

@ExperimentalDesignUiApi
public enum class SurfaceKind {
    Panel,

    Popup,

    Card,

    Field,
}

@ExperimentalDesignUiApi
public enum class CardBorder {
    Gradient,

    Solid,

    None,
}

private val PanelElevation = 16.dp

@ExperimentalDesignUiApi
@Composable
public fun Modifier.themedSurface(
    kind: SurfaceKind = SurfaceKind.Panel,
    shape: Shape? = null,
    selected: Boolean = false,
    hoverGlow: Boolean = false,
    border: CardBorder = CardBorder.Solid,
    borderColor: Color? = null,
    glass: Boolean = true,
): Modifier {
    if (kind != SurfaceKind.Popup) return surfaceLayers(kind, shape, selected, hoverGlow, border, borderColor, glass = glass)
    val theme = PolyTheme.current
    val surfaceShape = shape ?: theme.popupShape
    val popup = layeredPopupSurface(surfaceShape, true, glass)
    return if (selected) popup.border(1.dp, theme.accentBrush, surfaceShape) else popup
}

@ExperimentalDesignUiApi
@Composable
public fun Modifier.popupSurface(shape: Shape? = null, blur: Boolean = true): Modifier =
    layeredPopupSurface(shape ?: PolyTheme.current.popupShape, blur, true)

@InternalDesignUiApi
@ExperimentalDesignUiApi
@Composable
public fun Modifier.surfaceLayers(
    kind: SurfaceKind,
    shape: Shape?,
    selected: Boolean,
    hoverGlow: Boolean = false,
    border: CardBorder = CardBorder.Solid,
    borderColor: Color? = null,
    blur: Boolean = true,
    glass: Boolean = true,
): Modifier {
    val theme = PolyTheme.current
    val surfaceShape = shape ?: theme.surfaceShape(kind)
    val fill = theme.surfaceFill(kind)
    val floating = kind == SurfaceKind.Panel || kind == SurfaceKind.Popup
    val shadowed = if (kind == SurfaceKind.Panel && theme.shadowEnabled) {
        Modifier.shadow(
            PanelElevation,
            surfaceShape,
            clip = false,
            ambientColor = theme.shadowColor,
            spotColor = theme.shadowColor,
        )
    } else {
        Modifier
    }
    val glowing = if (hoverGlow) internalHoverGlow(surfaceShape) else this
    val treated = when {
        glass && theme.style == ThemeStyle.Glass -> glowing.then(shadowed).internalPolyGlassSurface(surfaceShape, floating && blur)
        blur && floating && fill.alpha < 1f -> glowing.then(shadowed).backdropBlur(surfaceShape)
        else -> glowing.then(shadowed)
    }
    val surface = treated.clip(surfaceShape).background(fill, surfaceShape)
    if (selected) return surface.border(1.dp, theme.accentBrush, surfaceShape)
    val edge = borderColor ?: theme.borderColor
    return when (border) {
        CardBorder.Gradient -> surface.border(1.dp, remember(edge) { Brush.verticalGradient(listOf(edge, edge.copy(alpha = 0f))) }, surfaceShape)
        CardBorder.Solid -> surface.border(1.dp, edge, surfaceShape)
        CardBorder.None -> surface
    }
}

@ExperimentalDesignUiApi
@Composable
public fun Modifier.cardSurface(
    shape: Shape? = null,
    hoverGlow: Boolean = true,
    border: CardBorder = CardBorder.Gradient,
    borderColor: Color? = null,
): Modifier = themedSurface(SurfaceKind.Card, shape, false, hoverGlow, border, borderColor)

@ExperimentalDesignUiApi
@Composable
public fun Modifier.polyGlassSurface(shape: Shape, frosted: Boolean = true): Modifier =
    internalPolyGlassSurface(shape, frosted)

@ExperimentalDesignUiApi
@Composable
public fun ProvideThemeVariant(dark: Boolean, keepAccent: Boolean = true, content: @Composable () -> Unit) {
    ProvideUIThemeVariant(dark, keepAccent, content)
}

private fun PolyThemeData.surfaceShape(kind: SurfaceKind): Shape = when (kind) {
    SurfaceKind.Panel -> backgroundShape
    SurfaceKind.Popup -> popupShape
    SurfaceKind.Card -> shapes.large
    SurfaceKind.Field -> shapes.field
}

private fun PolyThemeData.surfaceFill(kind: SurfaceKind): Color = when (kind) {
    SurfaceKind.Panel -> pageBackground
    SurfaceKind.Popup -> popupBackground
    SurfaceKind.Card -> modCardBackground
    SurfaceKind.Field -> componentBackground
}

@Composable
internal fun Modifier.framedPopupSurface(shape: Shape): Modifier {
    val theme = PolyTheme.current
    return shellTransition()
        .internalPolyGlassSurface(shape, frosted = true)
        .background(theme.popupBackground, shape)
        .border(1.dp, theme.borderColor, shape)
        .clip(shape)
}

@Composable
internal fun Modifier.layeredPopupSurface(shape: Shape, blur: Boolean, glass: Boolean): Modifier =
    shellTransition().surfaceLayers(SurfaceKind.Popup, shape, false, blur = blur, glass = glass)
