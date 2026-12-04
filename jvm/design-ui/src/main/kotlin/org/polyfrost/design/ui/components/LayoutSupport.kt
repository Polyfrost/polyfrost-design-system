@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.host.DesignUi
import org.polyfrost.design.ui.internal.fonts.FontSizing
import org.polyfrost.design.ui.theme.PolyTheme
import org.polyfrost.design.ui.theme.ThemeStyle
import kotlin.math.max
import kotlin.math.roundToInt

internal fun layoutString(key: String, fallback: String, vararg args: Any?): String =
    runCatching { DesignUi.host.translate(key, *args) }.getOrNull() ?: if (args.isEmpty()) fallback else fallback.format(*args)

internal fun Density.snappedStrokePx(width: Dp, pixel: Boolean): Float =
    if (pixel) max(1f, width.toPx().roundToInt().toFloat()) else width.toPx()

@Composable
internal fun snappedStroke(width: Dp): Dp {
    if (PolyTheme.current.style != ThemeStyle.Pixel) return width
    return with(LocalDensity.current) { snappedStrokePx(width, true).toDp() }
}

@Composable
internal fun LayoutText(
    text: String,
    style: TextStyle,
    color: Color,
    modifier: Modifier = Modifier,
    maxLines: Int = Int.MAX_VALUE,
    align: TextAlign = TextAlign.Unspecified,
    softWrap: Boolean = true,
) {
    BasicText(
        text = text,
        modifier = modifier,
        style = FontSizing.apply(style.merge(color = color, textAlign = align), LocalDensity.current),
        overflow = TextOverflow.Ellipsis,
        softWrap = softWrap,
        maxLines = maxLines,
    )
}

@Composable
internal fun LayoutText(
    text: AnnotatedString,
    style: TextStyle,
    color: Color,
    modifier: Modifier = Modifier,
    maxLines: Int = Int.MAX_VALUE,
    align: TextAlign = TextAlign.Unspecified,
    softWrap: Boolean = true,
) {
    BasicText(
        text = text,
        modifier = modifier,
        style = FontSizing.apply(style.merge(color = color, textAlign = align), LocalDensity.current),
        overflow = TextOverflow.Ellipsis,
        softWrap = softWrap,
        maxLines = maxLines,
    )
}
