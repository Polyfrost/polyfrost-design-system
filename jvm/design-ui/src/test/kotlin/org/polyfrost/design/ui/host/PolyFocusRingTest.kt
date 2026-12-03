@file:OptIn(ExperimentalDesignUiApi::class, InternalDesignUiApi::class)

package org.polyfrost.design.ui.host

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import org.junit.jupiter.api.AfterEach
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertFalse
import org.junit.jupiter.api.Assertions.assertNull
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.InternalDesignUiApi
import org.polyfrost.design.ui.internal.themes.Accent
import org.polyfrost.design.ui.internal.themes.MinecraftDark
import org.polyfrost.design.ui.internal.themes.MinecraftLight
import org.polyfrost.design.ui.internal.themes.PolyGlassLight
import org.polyfrost.design.ui.internal.themes.PolyfrostedDark
import org.polyfrost.design.ui.internal.themes.PolyfrostedLight
import org.polyfrost.design.ui.internal.themes.UITheme

class PolyFocusRingTest {
    @AfterEach
    fun restore() {
        DesignUi.host = PolyHost.Default
    }

    @Test
    fun normalRingIsAccentTwoDpOutsideAPageColoredGap() {
        for (theme in listOf(PolyfrostedDark, PolyfrostedLight, PolyGlassLight)) {
            val ring = PolyFocusRing.of(theme, highContrast = false)
            assertEquals(Accent, ring.color, theme.name)
            assertEquals(theme.pageSurface, ring.gapColor, theme.name)
            assertEquals(2.dp, ring.width, theme.name)
            assertEquals(2.dp, ring.gap, theme.name)
            assertEquals(8.dp, ring.cornerRadius, theme.name)
        }
    }

    @Test
    fun highContrastWidensTheRingAndKeepsTheGap() {
        val ring = PolyFocusRing.of(PolyfrostedDark, highContrast = true)
        assertEquals(3.dp, ring.width)
        assertEquals(2.dp, ring.gap)
        assertEquals(Color(0xFF3B54F6), ring.color)
        assertEquals(Color(0xFF2F41E3), PolyFocusRing.of(PolyfrostedLight, highContrast = true).color)
    }

    @Test
    fun pixelRingIsWhiteOnDarkAndBlackOnLightWithSquareCorners() {
        val dark = PolyFocusRing.of(MinecraftDark, highContrast = false)
        assertEquals(Color.White, dark.color)
        assertEquals(MinecraftDark.pageSurface, dark.gapColor)
        assertEquals(2.dp, dark.width)
        assertEquals(0.dp, dark.cornerRadius)

        val light = PolyFocusRing.of(MinecraftLight, highContrast = false)
        assertEquals(Color.Black, light.color)
        assertEquals(MinecraftLight.pageSurface, light.gapColor)
        assertEquals(0.dp, light.cornerRadius)

        assertEquals(3.dp, PolyFocusRing.of(MinecraftLight, highContrast = true).width)
    }

    @Test
    fun ringCornersAreConcentricWithTheElement() {
        val ring = PolyFocusRing.of(PolyfrostedDark, highContrast = false)
        assertEquals(11.dp, ring.strokeRadius(8.dp))
        assertEquals(0.dp, ring.strokeRadius(0.dp))
        assertEquals(11.5.dp, PolyFocusRing.of(PolyfrostedDark, highContrast = true).strokeRadius(8.dp))
    }

    @Test
    fun activeRingFollowsTheHostThemeAndHighContrastPref() {
        assertNull(PolyFocusRing.active)
        DesignUi.host = object : PolyHost {
            override val activeTheme: UITheme get() = MinecraftDark
            override val prefs: PolyPrefs = object : PolyPrefs {
                override val highContrast: Boolean get() = true
            }
        }
        val ring = PolyFocusRing.active!!
        assertEquals(Color.White, ring.color)
        assertEquals(3.dp, ring.width)
    }

    @Test
    fun mouseFocusNeverShowsTheRing() {
        assertFalse(PolyFocusRing.shows(focused = true, keyboardMode = false, controllerActive = false, controllerDriven = false))
        assertFalse(PolyFocusRing.shows(focused = true, keyboardMode = false, controllerActive = true, controllerDriven = true))
        assertTrue(PolyFocusRing.shows(focused = true, keyboardMode = true, controllerActive = false, controllerDriven = false))
        assertFalse(PolyFocusRing.shows(focused = false, keyboardMode = true, controllerActive = false, controllerDriven = false))
        assertFalse(PolyFocusRing.shows(focused = true, keyboardMode = true, controllerActive = true, controllerDriven = false))
        assertTrue(PolyFocusRing.shows(focused = true, keyboardMode = true, controllerActive = true, controllerDriven = true))
    }
}
