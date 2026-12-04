@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.themes

import androidx.compose.foundation.LocalScrollbarStyle
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.Color
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.components.themedScrollbarStyle
import org.polyfrost.design.ui.host.DesignUi

private val LocalVariantBase = compositionLocalOf<UITheme?> { null }

@Composable
internal fun ProvideUIThemeVariant(dark: Boolean, keepAccent: Boolean, content: @Composable () -> Unit) {
    val base = LocalVariantBase.current ?: LocalThemeTarget.current ?: LocalTheme.current
    val opaque = ReduceTransparency.enabled
    val accent = Accent
    val target = remember(base, dark, keepAccent, opaque, accent) { variantOf(base, dark, keepAccent, opaque, accent) }
    val shown = animateTheme(target)
    val scrollbar = LocalScrollbarStyle.current
    val scrollbarStyle = remember(scrollbar, shown.textColorSecondary) {
        themedScrollbarStyle(shown.textColorSecondary, scrollbar.shape, scrollbar.thickness, scrollbar.minimalHeight, scrollbar.hoverDurationMillis)
    }
    CompositionLocalProvider(
        LocalVariantBase provides base,
        LocalTheme provides shown,
        LocalThemeTarget provides target,
        LocalScrollbarStyle provides scrollbarStyle,
        content = content,
    )
}

internal fun variantOf(base: UITheme, dark: Boolean, keepAccent: Boolean, opaque: Boolean, accent: Color): UITheme {
    if (base.isLight != dark) return base
    val sibling = DesignUi.host.themeSibling(base, light = !dark) ?: return base
    val accentText = if (keepAccent) base.accentTextColor else sibling.accentTextOn(accent)
    val shaped = sibling.copy(
        accentTextColor = accentText,
        backgroundShape = base.backgroundShape,
        sideBarNavigationEntryShape = base.sideBarNavigationEntryShape,
        modCardShape = base.modCardShape,
        checkBoxShape = base.checkBoxShape,
        buttonShape = base.buttonShape,
        popupShape = base.popupShape,
        circleShape = base.circleShape,
        typography = base.typography,
    ).withControlTrackColor(sibling.controlTrackColor).withLightModeOf(sibling)
    return if (opaque) shaped.withOpaqueSurfaces() else shaped
}
