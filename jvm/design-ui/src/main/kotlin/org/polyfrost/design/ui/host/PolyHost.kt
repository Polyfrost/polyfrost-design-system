@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.host

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.Stable
import androidx.compose.ui.graphics.Color
import net.kyori.adventure.text.Component
import net.kyori.adventure.text.serializer.plain.PlainTextComponentSerializer
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.InternalDesignUiApi
import org.polyfrost.design.ui.components.StatusTone
import org.polyfrost.design.ui.components.UiSound
import org.polyfrost.design.ui.internal.themes.UITheme
import java.util.function.BooleanSupplier

@InternalDesignUiApi
@Stable
public interface PolyHost {
    public val narratorActive: Boolean get() = false

    public fun narrate(text: String, interrupt: Boolean) {}

    public fun translate(key: String, vararg args: Any?): String? = null

    public fun resolveText(value: Any): String? = null

    public fun wrapPlatformText(value: Any): Any? = null

    public fun resolveComponent(component: Component): String = PlainTextComponentSerializer.plainText().serialize(component)

    public fun openLink(url: String): Boolean = false

    public fun clipboardText(): String? = null

    public fun setClipboardText(text: String) {}

    public fun keyName(key: Int): String = key.toString()

    public fun mouseName(button: Int): String = "Mouse ${button + 1}"

    public val isMac: Boolean get() = false

    public val isWindows: Boolean get() = false

    public val supportsBackdropGlass: Boolean get() = false

    public val pixelRatio: Float get() = 1f

    public val surfaceRatio: Float get() = 1f

    public val prefs: PolyPrefs get() = PolyPrefs.Default

    public fun showToast(text: String, tone: StatusTone, durationMillis: Long): PolyToast? = null

    public fun screenKey(): Any? = null

    public fun playSound(sound: UiSound) {}

    public val accent: PolyAccent get() = PolyAccent.Default

    public val activeTheme: UITheme? get() = null

    public fun activateTheme(theme: UITheme) {}

    public fun ensureThemeLoaded() {}

    public fun themeShown(theme: UITheme) {}

    public fun themeSibling(theme: UITheme, light: Boolean): UITheme? = null

    public val isCapturingInput: Boolean get() = false

    public fun addInputCapture(capture: BooleanSupplier): AutoCloseable = AutoCloseable {}

    public fun onTextInputFocus(owner: Any, focused: Boolean) {}

    public fun runAsync(task: Runnable) {
        Thread(task).apply { isDaemon = true }.start()
    }

    @InternalDesignUiApi
    public companion object Default : PolyHost
}

@InternalDesignUiApi
@Stable
public interface PolyPrefs {
    public val animationsEnabled: Boolean get() = true

    public val reducedMotion: Boolean get() = false

    public val reduceTransparency: Boolean get() = false

    public val backgroundBlur: Boolean get() = true

    public val highContrast: Boolean get() = false

    public val uiScale: Float get() = 1f

    @InternalDesignUiApi
    public companion object Default : PolyPrefs
}

@InternalDesignUiApi
public interface PolyToast {
    public val isShowing: Boolean

    public fun dismiss()
}

@InternalDesignUiApi
@Immutable
public class PolyAccent(
    public val color: Color,
    public val end: Color? = null,
    public val chroma: Boolean = false,
) {
    @InternalDesignUiApi
    public companion object {
        public val Default: PolyAccent = PolyAccent(Color(0xFF2B4BFF))
    }
}
