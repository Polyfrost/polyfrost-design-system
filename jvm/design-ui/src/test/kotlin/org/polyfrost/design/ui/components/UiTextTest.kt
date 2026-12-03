@file:OptIn(ExperimentalDesignUiApi::class, InternalDesignUiApi::class)

package org.polyfrost.design.ui.components

import org.junit.jupiter.api.AfterEach
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertSame
import org.junit.jupiter.api.BeforeEach
import org.junit.jupiter.api.Test
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.InternalDesignUiApi
import org.polyfrost.design.ui.host.DesignUi
import org.polyfrost.design.ui.host.PolyHost

class UiTextTest {
    private val host = TextHost()

    @BeforeEach
    fun install() {
        DesignUi.host = host
    }

    @AfterEach
    fun restore() {
        DesignUi.host = PolyHost.Default
    }

    @Test
    fun translatableTextResolvesThroughTheHostWithArgs() {
        host.translations["oneconfig.count"] = "%s Mods"
        assertEquals("3 Mods", UiText.translatable("oneconfig.count", "%s mods", 3).resolveText())
    }

    @Test
    fun missingTranslationFallsBackToTheFormattedFallback() {
        assertEquals("3 mods", UiText.translatable("oneconfig.missing", "%s mods", 3).resolveText())
        assertEquals("Mods", UiText.translatable("oneconfig.missing", "Mods").resolveText())
    }

    @Test
    fun hostedValueResolvesThroughTheHost() {
        val component = Any()
        host.hosted[component] = "Rendered"
        assertEquals("Rendered", UiText.hosted(component, "Plain").resolveText())
        assertEquals("Plain", UiText.hosted(Any(), "Plain").resolveText())
    }

    @Test
    fun literalTextIgnoresTheHost() {
        host.translations["Mods"] = "Wrong"
        assertEquals("Mods", UiText.literal("Mods").resolveText())
    }

    @Test
    fun menuActionFromUiTextResolvesItsLabelThroughTheHost() {
        host.translations["oneconfig.delete"] = "%s löschen"
        val action = MenuAction(UiText.translatable("oneconfig.delete", "Delete %s", "Profil"), {})
        assertEquals("Profil löschen", action.label)
    }

    @Test
    fun tabItemFromUiTextResolvesThroughTheHost() {
        host.translations["oneconfig.tab"] = "Reiter"
        val tab = TabItem(1, UiText.translatable("oneconfig.tab", "Tab"))
        assertEquals("Reiter", tab.label)
        assertEquals(UiText.translatable("oneconfig.tab", "Tab"), tab.labelUiText)
        assertSame(1, TabItem(1, "Plain").value)
        assertEquals(UiText.literal("Plain"), TabItem(1, "Plain").labelUiText)
    }

    private class TextHost : PolyHost {
        val translations = HashMap<String, String>()
        val hosted = HashMap<Any, String>()

        override fun translate(key: String, vararg args: Any?): String? = translations[key]?.format(*args)

        override fun resolveText(value: Any): String? = hosted[value]
    }
}
