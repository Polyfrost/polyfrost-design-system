@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Test
import org.polyfrost.design.ui.ExperimentalDesignUiApi

class AnchoredPositionTest {
    private val window = IntSize(1000, 600)

    private fun position(anchor: IntRect, popup: IntSize, flip: Boolean = true): IntOffset =
        AnchoredPositionProvider(Placement.End, 10, flip).calculatePosition(anchor, window, LayoutDirection.Ltr, popup)

    @Test
    fun sidePopupKeepsTopEdgeWhenItFits() {
        assertEquals(IntOffset(110, 100), position(IntRect(50, 100, 100, 150), IntSize(200, 300)))
    }

    @Test
    fun sidePopupAlignsBottomEdgesWhenItWouldRunOffTheWindow() {
        assertEquals(IntOffset(110, 280), position(IntRect(50, 520, 100, 580), IntSize(200, 300)))
    }

    @Test
    fun sidePopupClampsWhenFlipIsOff() {
        assertEquals(IntOffset(110, 300), position(IntRect(50, 520, 100, 580), IntSize(200, 300), flip = false))
    }

    @Test
    fun tallSidePopupStaysInsideTheWindow() {
        assertEquals(IntOffset(110, 0), position(IntRect(50, 20, 100, 80), IntSize(200, 700)))
    }
}
