@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.themes

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import org.polyfrost.design.tokens.Contrast
import org.polyfrost.design.tokens.Scheme
import org.polyfrost.design.tokens.ShadowLayer
import org.polyfrost.design.tokens.Style
import org.polyfrost.design.tokens.Themes
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.fonts.FontTheming
import org.polyfrost.design.ui.theme.LoadedFonts
import org.polyfrost.design.ui.theme.PolyThemeData
import org.polyfrost.design.ui.theme.ResolvedTheme
import org.polyfrost.design.ui.theme.ThemeStyle
import org.polyfrost.design.ui.theme.UiAccent
import org.polyfrost.design.ui.theme.UiBackgrounds
import org.polyfrost.design.ui.theme.UiBorders
import org.polyfrost.design.ui.theme.UiContrast
import org.polyfrost.design.ui.theme.UiShadowLayer
import org.polyfrost.design.ui.theme.UiShadows
import org.polyfrost.design.ui.theme.UiStateColors
import org.polyfrost.design.ui.theme.UiStatusColors
import org.polyfrost.design.ui.theme.UiStatusPalette
import org.polyfrost.design.ui.theme.UiTextColors
import org.polyfrost.design.ui.theme.UiTheme
import java.nio.charset.StandardCharsets
import java.security.MessageDigest

internal object ResolvedThemes {
    private fun baseOf(theme: ResolvedTheme): UITheme {
        val light = theme.scheme == Scheme.Light
        return when (theme.style) {
            ThemeStyle.Flat -> if (light) PolyfrostedLight else PolyfrostedDark
            ThemeStyle.Glass -> if (light) PolyGlassLight else PolyGlassDark
            ThemeStyle.Pixel -> if (light) MinecraftLight else MinecraftDark
        }
    }

    fun polyThemeData(theme: ResolvedTheme): PolyThemeData {
        val base = baseOf(theme)
        val group = "custom-theme-${theme.id}"
        val id = "$group#${fingerprint(theme)}"
        val scale = theme.radiusScale
        fun color(token: String) = Color(theme.color(token))
        fun rounded(radius: Dp) = RoundedCornerShape(radius * scale)

        val shaped = base.copy(
            previewImage = id,
            name = theme.name,
            pageBackground = color("bg.page"),
            sidebarBackground = color("bg.chrome"),
            chipBackground = color("bg.control"),
            modCardBackground = color("bg.surface"),
            componentBackground = color("bg.control"),
            popupBackground = color("bg.overlay"),
            borderColor = color("border.subtle"),
            textColor = color("text.primary"),
            textColorSecondary = color("text.secondary"),
            accentTextColor = color("accent.on-solid"),
            shadowColor = color("shadow.color"),
            backgroundShape = rounded(Radii.LG),
            sideBarNavigationEntryShape = rounded(Radii.SM),
            modCardShape = rounded(Radii.MD),
            checkBoxShape = rounded(Radii.XS),
            buttonShape = rounded(Radii.SM),
            popupShape = rounded(Radii.MD),
            circleShape = if (scale > 0f) base.circleShape else RoundedCornerShape(0.dp),
        )
        UITheme.copyExtras(base.previewImage, id)
        shaped.withShapes(rounded(4.dp), rounded(8.dp))
        if (theme.style == ThemeStyle.Glass && !theme.translucent) shaped.withoutGlassEffects()
        shaped.withSemanticColors(
            UISemanticColors(
                error = color("status.danger.solid"),
                onError = color("status.danger.on-solid"),
                warning = color("status.warning.solid"),
                success = color("status.success.solid"),
                onSuccess = color("status.success.on-solid"),
                info = color("status.info.solid"),
                scrim = color("scrim"),
                focusRing = color("accent.ring"),
                status = statusPalette(theme),
                states = stateColors(theme),
                ringWidth = theme.ringWidth.dp,
            ),
        )
        shaped.withPalette(PaletteInfo(group, theme.name, listOf(PaletteAccentOption(theme.name, color("accent.solid"))), 0))
        val page = color("bg.page").copy(alpha = 1f)
        return shaped.withControlTrackColor(lerp(color("text.primary"), page, 0.5f)).withExplicitLightMode(theme.scheme == Scheme.Light)
    }

    private fun statusPalette(theme: ResolvedTheme): UiStatusPalette {
        fun color(token: String) = Color(theme.color(token))
        fun status(name: String) = UiStatusColors(
            color("status.$name.solid"),
            color("status.$name.on-solid"),
            color("status.$name.text"),
            color("status.$name.subtle"),
            color("status.$name.border"),
        )
        return UiStatusPalette(status("danger"), status("success"), status("warning"), status("info"))
    }

    private fun stateColors(theme: ResolvedTheme): UiStateColors {
        fun color(token: String) = Color(theme.color(token))
        return UiStateColors(
            hover = color("state.hover"),
            pressed = color("state.pressed"),
            fillHover = color("state.fill-hover"),
            fillPressed = color("state.fill-pressed"),
        )
    }

    fun uiTheme(theme: ResolvedTheme, fonts: LoadedFonts = LoadedFonts.None): UiTheme {
        fun color(token: String) = Color(theme.color(token))
        val tokens = Themes.of(
            theme.scheme,
            when (theme.style) {
                ThemeStyle.Flat -> Style.Flat
                ThemeStyle.Glass -> Style.Glass
                ThemeStyle.Pixel -> Style.Pixel
            },
            if (theme.highContrast) Contrast.High else Contrast.Normal,
        )
        return UiTheme(
            name = theme.name,
            isLight = theme.scheme == Scheme.Light,
            style = theme.style,
            contrast = if (theme.highContrast) UiContrast.High else UiContrast.Normal,
            translucent = theme.translucent,
            backgrounds = UiBackgrounds(
                well = color("bg.well"),
                page = color("bg.page"),
                chrome = color("bg.chrome"),
                surface = color("bg.surface"),
                control = color("bg.control"),
                overlay = color("bg.overlay"),
            ),
            text = UiTextColors(
                primary = color("text.primary"),
                secondary = color("text.secondary"),
                link = color("text.link"),
                disabled = color("text.disabled"),
            ),
            borders = UiBorders(
                subtle = color("border.subtle"),
                control = color("border.control"),
                selected = color("border.selected"),
            ),
            accent = UiAccent(
                solid = color("accent.solid"),
                onSolid = color("accent.on-solid"),
                ring = color("accent.ring"),
            ),
            status = statusPalette(theme),
            states = stateColors(theme),
            scrim = color("scrim"),
            shadows = UiShadows(
                enabled = tokens.shadowsEnabled,
                color = color("shadow.color"),
                raised = tokens.shadowRaised.map(::shadowLayer),
                dropdown = tokens.shadowDropdown.map(::shadowLayer),
                dialog = tokens.shadowDialog.map(::shadowLayer),
            ),
            ringWidth = theme.ringWidth.dp,
            radiusScale = theme.radiusScale,
            fontFamily = FontTheming.textFamily(fonts, theme.style)
                ?: if (theme.style == ThemeStyle.Pixel) MinecraftDark.fontFamily else PolyfrostedDark.fontFamily,
        )
    }

    private fun fingerprint(theme: ResolvedTheme): String {
        val text = buildString {
            append(theme.id.length).append(':').append(theme.id).append(theme.name.length).append(':').append(theme.name)
            append(theme.style).append('|').append(theme.scheme).append('|').append(theme.highContrast).append('|')
            append(theme.translucent).append('|').append(theme.radiusScale)
            for ((token, value) in theme.colors.entries.sortedBy { it.key }) append('|').append(token).append('=').append(value)
        }
        val digest = MessageDigest.getInstance("SHA-256").digest(text.toByteArray(StandardCharsets.UTF_8))
        return digest.take(FINGERPRINT_BYTES).joinToString("") { "%02x".format(it.toInt() and 0xFF) }
    }

    private const val FINGERPRINT_BYTES = 8

    private fun shadowLayer(layer: ShadowLayer): UiShadowLayer =
        UiShadowLayer(layer.offsetX.dp, layer.offsetY.dp, layer.blur.dp, layer.spread.dp, Color(layer.color))
}
