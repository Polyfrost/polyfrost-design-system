@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.window.PopupPositionProvider
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.a11y.notFocusable

@Composable
internal fun Modifier.swallowClicks(): Modifier =
    notFocusable().clickable(interactionSource = remember { MutableInteractionSource() }, indication = null) {}

internal class PointPosition(private val at: IntOffset, private val relative: Boolean, private val bounds: IntRect? = null) : PopupPositionProvider {
    override fun calculatePosition(anchorBounds: IntRect, windowSize: IntSize, layoutDirection: LayoutDirection, popupContentSize: IntSize): IntOffset {
        val window = IntRect(IntOffset.Zero, windowSize)
        val area = bounds?.intersect(window)?.takeUnless { it.isEmpty } ?: window
        val point = if (relative) anchorBounds.topLeft + at else at
        val x = if (point.x + popupContentSize.width <= area.right) point.x else point.x - popupContentSize.width
        val y = if (point.y + popupContentSize.height <= area.bottom) point.y else point.y - popupContentSize.height
        return IntOffset(
            x.coerceIn(area.left, (area.right - popupContentSize.width).coerceAtLeast(area.left)),
            y.coerceIn(area.top, (area.bottom - popupContentSize.height).coerceAtLeast(area.top)),
        )
    }
}
