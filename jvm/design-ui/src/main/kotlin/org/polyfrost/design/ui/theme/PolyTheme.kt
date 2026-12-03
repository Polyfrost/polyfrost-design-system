package org.polyfrost.design.ui.theme

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.unit.Dp
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.components.ContextMenuRoot
import org.polyfrost.design.ui.components.FeedbackHosts
import org.polyfrost.design.ui.components.ProvideTextContextMenu
import org.polyfrost.design.ui.host.DesignUi
import org.polyfrost.design.ui.internal.themes.Accent
import org.polyfrost.design.ui.internal.themes.LocalTheme
import org.polyfrost.design.ui.internal.themes.MinecraftDark
import org.polyfrost.design.ui.internal.themes.MinecraftLight
import org.polyfrost.design.ui.internal.themes.PolyGlassDark
import org.polyfrost.design.ui.internal.themes.PolyGlassLight
import org.polyfrost.design.ui.internal.themes.PolyfrostedDark
import org.polyfrost.design.ui.internal.themes.PolyfrostedLight
import org.polyfrost.design.ui.internal.themes.ThemeWith
import org.polyfrost.design.ui.internal.themes.UITheme
import org.polyfrost.design.ui.internal.themes.modTheme
import org.polyfrost.design.ui.internal.themes.themedShape
import java.util.concurrent.ConcurrentHashMap

@ExperimentalDesignUiApi
public object PolyTheme {
    @JvmStatic
    public val POLYFROSTED_DARK: PolyThemeData by lazy { PolyfrostedDark }

    @JvmStatic
    public val POLYFROSTED_LIGHT: PolyThemeData by lazy { PolyfrostedLight }

    @JvmStatic
    public val GLASS_DARK: PolyThemeData by lazy { PolyGlassDark }

    @JvmStatic
    public val GLASS_LIGHT: PolyThemeData by lazy { PolyGlassLight }

    @JvmStatic
    public val MINECRAFT_DARK: PolyThemeData by lazy { MinecraftDark }

    @JvmStatic
    public val MINECRAFT_LIGHT: PolyThemeData by lazy { MinecraftLight }

    public val current: PolyThemeData
        @Composable get() = LocalTheme.current

    public val typography: PolyTypography
        @Composable get() = current.typography

    public val shapes: PolyShapes
        @Composable get() = current.shapes

    public val spacing: PolySpacing
        @Composable get() = current.spacing

    public val accent: Color
        @Composable get() = Accent

    @JvmStatic
    public val active: PolyThemeData?
        get() = DesignUi.host.activeTheme

    @JvmStatic
    public fun builtIn(): List<PolyThemeData> = listOf(
        POLYFROSTED_DARK, POLYFROSTED_LIGHT,
        GLASS_DARK, GLASS_LIGHT,
        MINECRAFT_DARK, MINECRAFT_LIGHT,
    )

    @JvmStatic
    public fun activate(theme: PolyThemeData) {
        require(theme is UITheme) { "Only themes from PolyTheme can be activated" }
        DesignUi.host.activateTheme(theme)
    }

    @JvmStatic
    public fun ensureLoaded() {
        DesignUi.host.ensureThemeLoaded()
    }

    @Composable
    public fun shape(radius: Dp): Shape = themedShape(radius)

    private val pixelIcons = ConcurrentHashMap<String, String>()

    @Composable
    public fun icon(name: String): String {
        val themed = LocalTheme.current.iconOverrides[name] ?: name
        if (themed != name || current.style != ThemeStyle.Pixel) return themed
        return pixelIcons[name] ?: name
    }

    @JvmStatic
    public fun registerPixelIcon(icon: String, pixelIcon: String) {
        pixelIcons[icon] = pixelIcon
    }

    @JvmStatic
    public fun registerPixelIcons(icons: Map<String, String>) {
        pixelIcons.putAll(icons)
    }

    internal fun registeredPixelIcon(name: String): String? = pixelIcons[name]

    @JvmStatic
    public fun custom(base: PolyThemeData, id: String, name: String, block: ThemeBuilder.() -> Unit): PolyThemeData {
        require(id.isNotBlank()) { "A custom theme needs a non-blank id" }
        return modTheme(base, id, name, ThemeBuilder().apply(block))
    }

    @JvmStatic
    public var logoOverride: String? by mutableStateOf(null)
        private set

    @JvmStatic
    public fun overrideLogo(path: String?) {
        logoOverride = path?.takeIf { it.isNotBlank() }
    }

    @JvmStatic
    public var brandIconOverride: String? by mutableStateOf(null)
        private set

    @JvmStatic
    public fun overrideBrandIcon(path: String?) {
        brandIconOverride = path?.takeIf { it.isNotBlank() }
    }
}

@ExperimentalDesignUiApi
@Composable
public fun ProvidePolyTheme(
    theme: PolyThemeData? = null,
    scaleToUi: Boolean = false,
    content: @Composable () -> Unit,
) {
    val nested = LocalThemeProvided.current
    if (nested && theme == null && !scaleToUi) {
        content()
        return
    }
    DesignUi.host.ensureThemeLoaded()
    ThemeWith(theme as? UITheme, scaleToUi) {
        if (nested) {
            content()
        } else {
            CompositionLocalProvider(LocalThemeProvided provides true) {
                ProvideTextContextMenu { ContextMenuRoot { FeedbackHosts(content) } }
            }
        }
    }
}

private val LocalThemeProvided = staticCompositionLocalOf { false }
