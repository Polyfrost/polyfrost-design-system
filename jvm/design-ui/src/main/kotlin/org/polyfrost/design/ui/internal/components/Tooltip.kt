@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.components

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.BiasAlignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.DpOffset
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.components.TooltipBox
import org.polyfrost.design.ui.components.TooltipPlacement

@Composable
public fun Tooltip(
    text: @Composable () -> Unit,
    modifier: Modifier,
    anchor: Alignment,
    alignment: Alignment = anchor,
    offset: DpOffset = DpOffset.Zero,
    content: @Composable () -> Unit
) {
    TooltipBox(
        tooltip = { Box(modifier) { text() } },
        placement = tooltipPlacement(anchor, alignment),
        offset = offset,
        content = content,
    )
}

private fun tooltipPlacement(anchor: Alignment, alignment: Alignment): TooltipPlacement {
    val above = ((anchor as? BiasAlignment)?.verticalBias ?: 1f) < 0f
    val horizontal = (alignment as? BiasAlignment)?.horizontalBias ?: 0f
    return when {
        above && horizontal < 0f -> TooltipPlacement.AboveStart
        above && horizontal > 0f -> TooltipPlacement.AboveEnd
        above -> TooltipPlacement.AboveCenter
        horizontal < 0f -> TooltipPlacement.BelowStart
        horizontal > 0f -> TooltipPlacement.BelowEnd
        else -> TooltipPlacement.BelowCenter
    }
}
