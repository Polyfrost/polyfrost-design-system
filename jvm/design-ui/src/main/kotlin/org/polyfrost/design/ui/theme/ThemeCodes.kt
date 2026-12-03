package org.polyfrost.design.ui.theme

import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.themes.ThemeCodec

@ExperimentalDesignUiApi
public object ThemeCodes {
    @JvmStatic
    public fun encode(theme: ThemeFile): String = ThemeCodec.encode(theme)

    @JvmStatic
    public fun decode(code: String): ThemeFile = ThemeCodec.decode(code)

    @JvmStatic
    public fun importOc1(code: String, id: String): ThemeFile = ThemeCodec.importOc1(code, id)
}
