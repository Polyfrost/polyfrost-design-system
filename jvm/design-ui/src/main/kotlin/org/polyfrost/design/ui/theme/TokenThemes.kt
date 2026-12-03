@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.theme

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import org.polyfrost.design.tokens.Contrast
import org.polyfrost.design.tokens.Fonts
import org.polyfrost.design.tokens.Scheme
import org.polyfrost.design.tokens.ShadowLayer
import org.polyfrost.design.tokens.Style
import org.polyfrost.design.tokens.Theme
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.themes.MinecraftDark
import org.polyfrost.design.ui.internal.themes.PolyfrostedDark
import java.util.concurrent.ConcurrentHashMap

private val tokenThemes = ConcurrentHashMap<Theme, UiTheme>()

internal fun tokenTheme(theme: Theme): UiTheme = tokenThemes.computeIfAbsent(theme, ::buildTokenTheme)

private fun buildTokenTheme(theme: Theme): UiTheme = UiTheme(
    name = tokenThemeName(theme),
    isLight = theme.scheme == Scheme.Light,
    style = when (theme.style) {
        Style.Flat -> ThemeStyle.Flat
        Style.Glass -> ThemeStyle.Glass
        Style.Pixel -> ThemeStyle.Pixel
    },
    contrast = when (theme.contrast) {
        Contrast.Normal -> UiContrast.Normal
        Contrast.High -> UiContrast.High
    },
    translucent = theme.translucent,
    backgrounds = UiBackgrounds(
        well = Color(theme.bgWell),
        page = Color(theme.bgPage),
        chrome = Color(theme.bgChrome),
        surface = Color(theme.bgSurface),
        control = Color(theme.bgControl),
        overlay = Color(theme.bgOverlay),
    ),
    text = UiTextColors(
        primary = Color(theme.textPrimary),
        secondary = Color(theme.textSecondary),
        link = Color(theme.textLink),
        disabled = Color(theme.textDisabled),
    ),
    borders = UiBorders(
        subtle = Color(theme.borderSubtle),
        control = Color(theme.borderControl),
        selected = Color(theme.borderSelected),
    ),
    accent = UiAccent(
        solid = Color(theme.accentSolid),
        onSolid = Color(theme.accentOnSolid),
        ring = Color(theme.accentRing),
    ),
    status = UiStatusPalette(
        danger = UiStatusColors(
            Color(theme.statusDangerSolid),
            Color(theme.statusDangerOnSolid),
            Color(theme.statusDangerText),
            Color(theme.statusDangerSubtle),
            Color(theme.statusDangerBorder),
        ),
        success = UiStatusColors(
            Color(theme.statusSuccessSolid),
            Color(theme.statusSuccessOnSolid),
            Color(theme.statusSuccessText),
            Color(theme.statusSuccessSubtle),
            Color(theme.statusSuccessBorder),
        ),
        warning = UiStatusColors(
            Color(theme.statusWarningSolid),
            Color(theme.statusWarningOnSolid),
            Color(theme.statusWarningText),
            Color(theme.statusWarningSubtle),
            Color(theme.statusWarningBorder),
        ),
        info = UiStatusColors(
            Color(theme.statusInfoSolid),
            Color(theme.statusInfoOnSolid),
            Color(theme.statusInfoText),
            Color(theme.statusInfoSubtle),
            Color(theme.statusInfoBorder),
        ),
    ),
    states = UiStateColors(
        hover = Color(theme.stateHover),
        pressed = Color(theme.statePressed),
        fillHover = Color(theme.stateFillHover),
        fillPressed = Color(theme.stateFillPressed),
    ),
    scrim = Color(theme.scrim),
    shadows = UiShadows(
        enabled = theme.shadowsEnabled,
        color = Color(theme.shadowColor),
        raised = theme.shadowRaised.map(::shadowLayer),
        dropdown = theme.shadowDropdown.map(::shadowLayer),
        dialog = theme.shadowDialog.map(::shadowLayer),
    ),
    ringWidth = theme.ringWidth.dp,
    radiusScale = theme.radiusScale,
    fontFamily = if (theme.fontFamily == Fonts.PIXEL) MinecraftDark.fontFamily else PolyfrostedDark.fontFamily,
)

private fun shadowLayer(layer: ShadowLayer): UiShadowLayer =
    UiShadowLayer(layer.offsetX.dp, layer.offsetY.dp, layer.blur.dp, layer.spread.dp, Color(layer.color))

private fun tokenThemeName(theme: Theme): String {
    val family = when (theme.style) {
        Style.Flat -> "Polyfrosted"
        Style.Glass -> "PolyGlass"
        Style.Pixel -> "Minecraft"
    }
    val scheme = if (theme.scheme == Scheme.Light) "Light" else "Dark"
    val contrast = if (theme.contrast == Contrast.High) " High Contrast" else ""
    return "$family $scheme$contrast"
}
