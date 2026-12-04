@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.themes

import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.theme.PolyThemeData
import org.polyfrost.design.ui.theme.ThemeBuilder

internal fun modTheme(base: PolyThemeData, id: String, name: String, builder: ThemeBuilder): UITheme {
    require(base is UITheme) { "Custom themes must be derived from a built-in kit theme" }
    val themeId = "mod-$id"
    val theme = base.copy(
        previewImage = themeId,
        name = name,
        pageBackground = builder.pageBackground ?: base.pageBackground,
        sidebarBackground = builder.sidebarBackground ?: base.sidebarBackground,
        chipBackground = builder.chipBackground ?: base.chipBackground,
        modCardBackground = builder.modCardBackground ?: base.modCardBackground,
        componentBackground = builder.componentBackground ?: base.componentBackground,
        popupBackground = builder.popupBackground ?: base.popupBackground,
        borderColor = builder.borderColor ?: base.borderColor,
        textColor = builder.textColor ?: base.textColor,
        textColorSecondary = builder.textColorSecondary ?: base.textColorSecondary,
        accentTextColor = builder.accentTextColor ?: base.accentTextColor,
        shadowColor = builder.shadowColor ?: base.shadowColor,
        controlThumbColor = builder.controlThumbColor ?: base.controlThumbColor,
        favoriteColor = builder.favoriteColor ?: base.favoriteColor,
        shadowEnabled = builder.shadowEnabled ?: base.shadowEnabled,
    )
    UITheme.copyExtras(base.previewImage, themeId)
    base.palette?.let { theme.withPalette(it) } ?: clearPalette(themeId)
    val tracked = theme.withControlTrackColor(builder.controlTrackColor ?: base.controlTrackColor)
    return base.explicitLightMode?.let { tracked.withExplicitLightMode(it) } ?: tracked
}
