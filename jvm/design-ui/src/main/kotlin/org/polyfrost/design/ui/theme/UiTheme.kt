package org.polyfrost.design.ui.theme

import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.Dp
import org.polyfrost.design.tokens.Contrast
import org.polyfrost.design.tokens.Scheme
import org.polyfrost.design.tokens.Style
import org.polyfrost.design.tokens.Theme
import org.polyfrost.design.tokens.Themes
import org.polyfrost.design.ui.ExperimentalDesignUiApi

@ExperimentalDesignUiApi
public enum class UiContrast {
    Normal,

    High,
}

@ExperimentalDesignUiApi
@Immutable
public class UiBackgrounds(
    public val well: Color,
    public val page: Color,
    public val chrome: Color,
    public val surface: Color,
    public val control: Color,
    public val overlay: Color,
)

@ExperimentalDesignUiApi
@Immutable
public class UiTextColors(
    public val primary: Color,
    public val secondary: Color,
    public val link: Color,
    public val disabled: Color,
)

@ExperimentalDesignUiApi
@Immutable
public class UiBorders(
    public val subtle: Color,
    public val control: Color,
    public val selected: Color,
)

@ExperimentalDesignUiApi
@Immutable
public class UiAccent(
    public val solid: Color,
    public val onSolid: Color,
    public val ring: Color,
)

@ExperimentalDesignUiApi
@Immutable
public class UiStatusColors(
    public val solid: Color,
    public val onSolid: Color,
    public val text: Color,
    public val subtle: Color,
    public val border: Color,
)

@ExperimentalDesignUiApi
@Immutable
public class UiStatusPalette(
    public val danger: UiStatusColors,
    public val success: UiStatusColors,
    public val warning: UiStatusColors,
    public val info: UiStatusColors,
)

@ExperimentalDesignUiApi
@Immutable
public class UiStateColors(
    public val hover: Color,
    public val pressed: Color,
    public val fillHover: Color,
    public val fillPressed: Color,
)

@ExperimentalDesignUiApi
@Immutable
public class UiShadowLayer(
    public val offsetX: Dp,
    public val offsetY: Dp,
    public val blur: Dp,
    public val spread: Dp,
    public val color: Color,
)

@ExperimentalDesignUiApi
@Immutable
public class UiShadows(
    public val enabled: Boolean,
    public val color: Color,
    public val raised: List<UiShadowLayer>,
    public val dropdown: List<UiShadowLayer>,
    public val dialog: List<UiShadowLayer>,
)

@ExperimentalDesignUiApi
@Immutable
public class UiTheme(
    public val name: String,
    public val isLight: Boolean,
    public val style: ThemeStyle,
    public val contrast: UiContrast,
    public val translucent: Boolean,
    public val backgrounds: UiBackgrounds,
    public val text: UiTextColors,
    public val borders: UiBorders,
    public val accent: UiAccent,
    public val status: UiStatusPalette,
    public val states: UiStateColors,
    public val scrim: Color,
    public val shadows: UiShadows,
    public val ringWidth: Dp,
    public val radiusScale: Float,
    public val fontFamily: FontFamily,
) {
    @ExperimentalDesignUiApi
    public companion object {
        @JvmStatic
        public fun of(scheme: Scheme, style: Style, contrast: Contrast): UiTheme = from(Themes.of(scheme, style, contrast))

        @JvmStatic
        public fun from(theme: Theme): UiTheme = tokenTheme(theme)
    }
}
