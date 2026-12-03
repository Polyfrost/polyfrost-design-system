@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.host

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import org.polyfrost.design.tokens.Focus
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.theme.PolyTheme
import org.polyfrost.design.ui.theme.PolyThemeData
import org.polyfrost.design.ui.theme.UiContrast
import org.polyfrost.design.ui.theme.UiTheme
import org.polyfrost.design.ui.theme.controlRadius
import org.polyfrost.design.ui.theme.pageSurface
import org.polyfrost.design.ui.theme.toUiTheme

@ExperimentalDesignUiApi
@Immutable
public class PolyFocusRing internal constructor(
    public val color: Color,
    public val gapColor: Color,
    public val width: Dp,
    public val gap: Dp,
    public val cornerRadius: Dp,
) {
    internal val offset: Dp get() = gap + width / 2f

    internal fun strokeRadius(elementRadius: Dp): Dp = concentricRadius(elementRadius.value, offset.value).dp

    @ExperimentalDesignUiApi
    public companion object {
        @JvmStatic
        public fun of(theme: PolyThemeData, highContrast: Boolean): PolyFocusRing =
            of(theme.toUiTheme(if (highContrast) UiContrast.High else UiContrast.Normal))

        @JvmStatic
        public fun of(theme: UiTheme): PolyFocusRing = PolyFocusRing(
            color = theme.accent.ring,
            gapColor = theme.pageSurface(),
            width = theme.ringWidth,
            gap = FocusRingDefaults.Gap,
            cornerRadius = theme.controlRadius,
        )

        @JvmStatic
        public val active: PolyFocusRing?
            get() = PolyTheme.active?.let { of(it, DesignUi.host.prefs.highContrast) }

        public val current: PolyFocusRing
            @Composable get() = of(PolyTheme.current, DesignUi.current.prefs.highContrast)

        internal fun shows(focused: Boolean, keyboardMode: Boolean, controllerActive: Boolean, controllerDriven: Boolean): Boolean =
            focused && keyboardMode && (controllerDriven || !controllerActive)
    }
}

internal object FocusRingDefaults {
    val Width: Dp = Focus.RING.dp
    val HighContrastWidth: Dp = Focus.RING_HIGH_CONTRAST.dp
    val Gap: Dp = Focus.GAP.dp
}

internal fun concentricRadius(radius: Float, offset: Float): Float = if (radius > 0f) radius + offset else 0f
