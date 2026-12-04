@file:OptIn(ExperimentalDesignUiApi::class, InternalDesignUiApi::class)

package org.polyfrost.design.ui.host

import androidx.compose.ui.graphics.Color
import net.kyori.adventure.text.Component
import org.junit.jupiter.api.AfterEach
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertSame
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.BeforeEach
import org.junit.jupiter.api.Test
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.InternalDesignUiApi
import org.polyfrost.design.ui.a11y.A11y
import org.polyfrost.design.ui.a11y.Motion
import org.polyfrost.design.ui.components.ColorPickerModel
import org.polyfrost.design.ui.components.MenuAction
import org.polyfrost.design.ui.components.RadialMenuDefaults
import org.polyfrost.design.ui.components.RadialMenuInput
import org.polyfrost.design.ui.components.StatusTone
import org.polyfrost.design.ui.components.Toasts
import org.polyfrost.design.ui.components.UiSound
import org.polyfrost.design.ui.components.colorSwatchMenu
import org.polyfrost.design.ui.components.currentScreen
import org.polyfrost.design.ui.components.formControlString
import org.polyfrost.design.ui.components.localized
import org.polyfrost.design.ui.components.openUrl
import org.polyfrost.design.ui.components.platformText
import org.polyfrost.design.ui.components.playUiSound
import org.polyfrost.design.ui.internal.components.componentText
import org.polyfrost.design.ui.internal.themes.Accent
import org.polyfrost.design.ui.internal.themes.AccentEnd
import org.polyfrost.design.ui.internal.themes.AccentGradient
import org.polyfrost.design.ui.internal.themes.PaletteAccent
import org.polyfrost.design.ui.internal.themes.PolyGlassDark
import org.polyfrost.design.ui.internal.themes.PolyGlassLight
import org.polyfrost.design.ui.internal.themes.PolyfrostedDark
import org.polyfrost.design.ui.internal.themes.UITheme
import org.polyfrost.design.ui.internal.themes.updateAccent
import org.polyfrost.design.ui.internal.themes.variantOf
import org.polyfrost.design.ui.theme.PolyTheme
import org.polyfrost.design.ui.theme.ThemeFile

class PolyHostRoutingTest {
    private val host = FakeHost()

    @BeforeEach
    fun install() {
        DesignUi.host = host
    }

    @AfterEach
    fun restore() {
        DesignUi.host = PolyHost.Default
    }

    @Test
    fun narrationGoesThroughTheHost() {
        host.narrator = true
        assertTrue(A11y.narratorActive())
        A11y.say("Saved", true)
        assertEquals(listOf("Saved" to true), host.narrated)
    }

    @Test
    fun reducedMotionFollowsHostPrefs() {
        host.reducedMotion = true
        assertTrue(Motion.reduced)
    }

    @Test
    fun localizedStringsTranslateThroughTheHost() {
        host.translations["oneconfig.test.title"] = "Titel %s"
        assertEquals("Titel 2", localized("oneconfig.test.title", "Title", 2))
        assertEquals("Fallback", localized("oneconfig.test.missing", "Fallback"))
    }

    @Test
    fun formControlLabelsTranslateThroughTheHost() {
        host.translations["oneconfig.control.on"] = "An"
        assertEquals("An", formControlString("oneconfig.control.on", "On"))
    }

    @Test
    fun layoutStringsTranslateThroughTheHost() {
        host.translations["oneconfig.ui.radial.hint.numbers"] = "Tasten %s"
        assertEquals("Tasten 1-3", RadialMenuDefaults.numberHint(3))
    }

    @Test
    fun linksOpenThroughTheHost() {
        openUrl(host, "https://polyfrost.org")
        assertEquals(listOf("https://polyfrost.org"), host.links)
    }

    @Test
    fun colorSwatchMenuUsesTheHostClipboard() {
        host.clipboard = "#FF0000"
        var pasted: Color? = null
        val paste = colorSwatchMenu(object : ColorPickerModel() {}, false, { pasted = it }, color = Color.Blue)
            .filterIsInstance<MenuAction>()
            .single { it.icon == "clipboard" }
        assertTrue(paste.enabled)
        paste.onClick()
        assertEquals(Color.Red, pasted)
    }

    @Test
    fun pixelRatioComesFromTheHost() {
        host.ratio = 2f
        assertEquals(2f, RadialMenuDefaults.pixelRatio)
    }

    @Test
    fun currentScreenComesFromTheHost() {
        val screen = Any()
        host.screen = screen
        assertSame(screen, currentScreen())
    }

    @Test
    fun toastsWithoutAHostedScreenFallBackToTheHost() {
        val handle = Toasts.show("Copied", StatusTone.Success, 2000L)
        val toast = host.toasts.single()
        assertEquals(Triple("Copied", StatusTone.Success, 2000L), Triple(toast.text, toast.tone, toast.durationMillis))
        assertTrue(handle.isShowing)
        handle.dismiss()
        assertFalse(handle.isShowing)
    }

    @Test
    fun toastsShownWithAToneReachTheHostWithThatTone() {
        Toasts.show("Working", StatusTone.Neutral, 0L)
        Toasts.show("Careful", StatusTone.Warning)
        assertEquals(listOf(StatusTone.Neutral to 0L, StatusTone.Warning to 4000L), host.toasts.map { it.tone to it.durationMillis })
    }

    @Test
    fun dismissAllDismissesHostToasts() {
        Toasts.show("One", StatusTone.Info, 2000L)
        Toasts.dismissAll()
        assertFalse(host.toasts.single().isShowing)
    }

    @Test
    fun platformTextIsWrappedByTheHost() {
        val wrapped = Component.text("Wrapped")
        host.wrapped["raw"] = wrapped
        assertSame(wrapped, platformText("raw"))
        assertEquals("other", platformText("other"))
    }

    @Test
    fun componentTextResolvesThroughTheHost() {
        host.resolved = "§cHosted"
        val text = componentText(Component.text("raw"))
        assertEquals("Hosted", text.text)
        assertTrue(text.spanStyles.any { it.item.color == Color(0xFFFF5555) })
    }

    @Test
    fun soundsPlayThroughTheHost() {
        playUiSound(UiSound.Click)
        playUiSound(UiSound.HudDragEnd)
        assertEquals(listOf(UiSound.Click, UiSound.HudDragEnd), host.sounds)
    }

    @Test
    fun themeActivationGoesThroughTheHost() {
        PolyTheme.activate(PolyTheme.GLASS_DARK)
        assertEquals(listOf(PolyGlassDark), host.activated)
        assertSame(PolyGlassDark, PolyTheme.active)
    }

    @Test
    fun themeLoadingGoesThroughTheHost() {
        PolyTheme.ensureLoaded()
        assertEquals(1, host.loads)
    }

    @Test
    fun accentComesFromTheHost() {
        host.accentValue = PolyAccent(Color.Red, Color.Blue)
        updateAccent()
        assertEquals(Color.Red, Accent)
        assertEquals(Color.Blue, AccentEnd)
        assertTrue(AccentGradient)
        host.accentValue = PolyAccent(Color.Green, Color.Blue, chroma = true)
        updateAccent()
        assertEquals(Color.Green, Accent)
        assertFalse(AccentGradient)
        host.accentValue = PolyAccent.Default
        updateAccent()
    }

    @Test
    fun paletteChangesReportTheShownThemeToTheHost() {
        host.active = PolyfrostedDark
        PaletteAccent.load("routing=1")
        PaletteAccent.load("")
        assertEquals(listOf(PolyfrostedDark, PolyfrostedDark), host.shown)
    }

    @Test
    fun themeVariantsUseTheHostSibling() {
        host.siblings[PolyfrostedDark to true] = PolyGlassLight
        val variant = variantOf(PolyfrostedDark, dark = false, keepAccent = true, opaque = false, accent = Color.Red)
        assertEquals(PolyGlassLight.isLight, variant.isLight)
        assertEquals(PolyGlassLight.isPolyGlass, variant.isPolyGlass)
        assertSame(PolyfrostedDark, variantOf(PolyfrostedDark, dark = true, keepAccent = true, opaque = false, accent = Color.Red))
    }

    @Test
    fun themeVariantsKeepTheSiblingsExplicitMode() {
        val light = ThemeFile.parse("""{"format":1,"id":"sibling","name":"Sibling","style":"polyfrost","mode":"light"}""").resolve().toPolyThemeData() as UITheme
        host.siblings[PolyfrostedDark to true] = light
        for (opaque in listOf(false, true)) {
            val variant = variantOf(PolyfrostedDark, dark = false, keepAccent = false, opaque = opaque, accent = Color.Red)
            assertEquals(true, variant.explicitLightMode)
            assertTrue(PolyTheme.custom(variant, "sibling-text", "Sibling text") { textColor = Color.White }.isLight)
        }
    }

    @Test
    fun themeVariantsKeepTheBaseWithoutASibling() {
        assertSame(PolyfrostedDark, variantOf(PolyfrostedDark, dark = false, keepAccent = true, opaque = false, accent = Color.Red))
    }

    @Test
    fun defaultHostWorksWithoutAPlatform() {
        DesignUi.host = PolyHost.Default
        assertFalse(A11y.narratorActive())
        assertFalse(Motion.reduced)
        assertEquals(1f, RadialMenuDefaults.pixelRatio)
        assertEquals("Esc to cancel", RadialMenuDefaults.hint(RadialMenuInput.Pointer))
        assertFalse(Toasts.show("Nobody", StatusTone.Info, 2000L).isShowing)
        assertEquals("raw", platformText("raw"))
        assertEquals("raw", componentText(Component.text("raw")).text)
    }

    private class FakeToast(val text: String, val tone: StatusTone, val durationMillis: Long) : PolyToast {
        override var isShowing: Boolean = true

        override fun dismiss() {
            isShowing = false
        }
    }

    private class FakeHost : PolyHost {
        var narrator = false
        var reducedMotion = false
        var clipboard: String? = null
        var ratio = 1f
        var screen: Any? = null
        val narrated = ArrayList<Pair<String, Boolean>>()
        val translations = HashMap<String, String>()
        val links = ArrayList<String>()
        val toasts = ArrayList<FakeToast>()
        val sounds = ArrayList<UiSound>()
        val activated = ArrayList<UITheme>()
        val shown = ArrayList<UITheme>()
        val siblings = HashMap<Pair<UITheme, Boolean>, UITheme>()
        var active: UITheme? = null
        var loads = 0
        var accentValue = PolyAccent.Default
        val wrapped = HashMap<Any, Any>()
        var resolved: String? = null

        override val narratorActive: Boolean get() = narrator

        override fun narrate(text: String, interrupt: Boolean) {
            narrated += text to interrupt
        }

        override fun translate(key: String, vararg args: Any?): String? = translations[key]?.format(*args)

        override fun openLink(url: String): Boolean {
            links += url
            return true
        }

        override fun clipboardText(): String? = clipboard

        override fun wrapPlatformText(value: Any): Any? = wrapped[value]

        override fun resolveComponent(component: Component): String = resolved ?: super.resolveComponent(component)

        override val pixelRatio: Float get() = ratio

        override val prefs: PolyPrefs = object : PolyPrefs {
            override val reducedMotion: Boolean get() = this@FakeHost.reducedMotion
        }

        override fun screenKey(): Any? = screen

        override fun playSound(sound: UiSound) {
            sounds += sound
        }

        override val accent: PolyAccent get() = accentValue

        override val activeTheme: UITheme? get() = active

        override fun activateTheme(theme: UITheme) {
            activated += theme
            active = theme
        }

        override fun ensureThemeLoaded() {
            loads++
        }

        override fun themeShown(theme: UITheme) {
            shown += theme
        }

        override fun themeSibling(theme: UITheme, light: Boolean): UITheme? = siblings[theme to light]

        override fun showToast(text: String, tone: StatusTone, durationMillis: Long): PolyToast =
            FakeToast(text, tone, durationMillis).also { toasts += it }
    }
}
