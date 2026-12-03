@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.components.animatedFrame
import org.polyfrost.design.ui.internal.components.glassHover
import org.polyfrost.design.ui.internal.components.polyGlassSurface

@Composable
internal fun Modifier.glassFrame(
    shape: Shape,
    fill: () -> Color,
    border: () -> Color,
    accentAlpha: () -> Float = { 0f },
    hover: Boolean = true,
    glass: Boolean = true,
    pull: Dp = 1.dp,
): Modifier {
    val pulled = if (hover) glassHover(shape, pull) else this
    val hovered = if (pulled === this) this else pulled.graphicsLayer {}
    val glassed = if (glass) hovered.polyGlassSurface(shape) else hovered
    return glassed.animatedFrame(shape, fill, accentAlpha, border = border)
}
