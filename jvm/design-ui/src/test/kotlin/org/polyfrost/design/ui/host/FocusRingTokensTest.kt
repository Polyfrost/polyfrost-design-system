@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.host

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Test
import org.polyfrost.design.tokens.Contrast
import org.polyfrost.design.tokens.Focus
import org.polyfrost.design.tokens.Scheme
import org.polyfrost.design.tokens.Style
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.theme.UiTheme

class FocusRingTokensTest {
    @Test
    fun defaultsReadTheFocusTokens() {
        assertEquals(Focus.RING.dp, FocusRingDefaults.Width)
        assertEquals(Focus.RING_HIGH_CONTRAST.dp, FocusRingDefaults.HighContrastWidth)
        assertEquals(Focus.GAP.dp, FocusRingDefaults.Gap)
    }

    @Test
    fun tokenThemeRingsUseTheFocusTokens() {
        val normal = PolyFocusRing.of(UiTheme.of(Scheme.Dark, Style.Flat, Contrast.Normal))
        assertEquals(Focus.RING.dp, normal.width)
        assertEquals(Focus.GAP.dp, normal.gap)
        assertEquals(Color(0xFF405DFF), normal.color)
        assertEquals(Color(0xFF11171C), normal.gapColor)

        val high = PolyFocusRing.of(UiTheme.of(Scheme.Light, Style.Flat, Contrast.High))
        assertEquals(Focus.RING_HIGH_CONTRAST.dp, high.width)
        assertEquals(Color(0xFF2F41E3), high.color)
        assertEquals(Color(0xFFD0D7F3), high.gapColor)
    }
}
