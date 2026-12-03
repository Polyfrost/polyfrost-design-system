@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.graphics.painter.BitmapPainter
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.constrainHeight
import androidx.compose.ui.unit.constrainWidth
import androidx.compose.ui.unit.dp
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.themes.LocalTheme
import org.polyfrost.design.ui.theme.PolyTheme
import org.polyfrost.design.ui.theme.ThemeStyle
import kotlin.math.roundToInt
import org.polyfrost.design.ui.internal.components.Icon as InternalIcon

private val DEFAULT_ICON_SIZE = 18.dp

private val PIXEL_ICON_CELLS = 12

private val PIXEL_MIN_FRACTION_NUM = 9

private val PIXEL_MIN_FRACTION_DEN = 10

private val PIXEL_MAX_FRACTION_NUM = 11

@ExperimentalDesignUiApi
@Composable
public fun Icon(
    name: String,
    contentDescription: String?,
    modifier: Modifier = Modifier,
    tint: Color = Color.Unspecified,
    tintProducer: (() -> Color)? = null,
    fitAspectRatio: Boolean = false,
) {
    val pixelStyle = PolyTheme.current.style == ThemeStyle.Pixel
    val builtIn = LocalTheme.current.iconOverrides[name] ?: name
    val registered = if (pixelStyle && builtIn == name) PolyTheme.registeredPixelIcon(name) else null
    val pixel = !fitAspectRatio && pixelStyle && (builtIn != name || registered != null || "/minecraft/" in name)
    val sized = modifier.describedAs(contentDescription).then(if (pixel) Modifier.snapToCells(PIXEL_ICON_CELLS) else Modifier)
    InternalIcon(registered ?: name, tint, sized, fitAspectRatio, tintProducer)
}

@ExperimentalDesignUiApi
@Composable
public fun Icon(
    painter: Painter,
    contentDescription: String?,
    modifier: Modifier = Modifier,
    tint: Color = Color.Unspecified,
) {
    val theme = PolyTheme.current
    val cells = if (theme.style != ThemeStyle.Pixel) null
    else (painter as? BitmapPainter)?.intrinsicSize?.width?.takeIf { it.isFinite() && it >= 1f }?.roundToInt()
    Image(
        painter = painter,
        contentDescription = contentDescription,
        modifier = modifier
            .then(if (cells != null) Modifier.snapToCells(cells) else Modifier)
            .size(DEFAULT_ICON_SIZE),
        colorFilter = ColorFilter.tint(if (tint.isSpecified) tint else theme.textColor),
    )
}

private fun Modifier.describedAs(contentDescription: String?): Modifier =
    if (contentDescription == null) this
    else semantics {
        this.contentDescription = contentDescription
        role = Role.Image
    }

private fun Modifier.snapToCells(cells: Int): Modifier = layout { measurable, constraints ->
    val limit = minOf(constraints.maxWidth, constraints.maxHeight)
    val requested = if (constraints.hasFixedWidth && constraints.hasFixedHeight) limit else DEFAULT_ICON_SIZE.roundToPx().coerceAtMost(limit)
    val up = ((requested + cells - 1) / cells) * cells
    val down = (requested / cells) * cells
    val side = when {
        up <= limit && up * PIXEL_MIN_FRACTION_DEN <= requested * PIXEL_MAX_FRACTION_NUM -> up
        down * PIXEL_MIN_FRACTION_DEN >= requested * PIXEL_MIN_FRACTION_NUM -> down
        else -> requested
    }
    val placeable = measurable.measure(Constraints.fixed(side, side))
    val width = constraints.constrainWidth(side)
    val height = constraints.constrainHeight(side)
    layout(width, height) { placeable.place((width - side) / 2, (height - side) / 2) }
}
