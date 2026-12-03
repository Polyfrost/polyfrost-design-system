@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.theme

import com.google.gson.JsonObject
import com.google.gson.JsonParser
import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.DynamicTest
import org.junit.jupiter.api.TestFactory
import org.junit.jupiter.api.assertThrows
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import java.io.InputStreamReader
import java.nio.charset.StandardCharsets
import java.nio.file.Files
import java.nio.file.Paths

class ThemeCasesTest {
    private val root: JsonObject = Files.newInputStream(Paths.get("../../dist/spec/theme-cases.json")).use {
        JsonParser().parse(InputStreamReader(it, StandardCharsets.UTF_8)).asJsonObject
    }

    private fun hex(argb: Int): String {
        val rgb = "#%06X".format(argb and 0xFFFFFF)
        val alpha = argb ushr 24
        return if (alpha == 0xFF) rgb else rgb + "%02X".format(alpha)
    }

    @TestFactory
    fun everyCaseResolvesToTheExpectedValues(): List<DynamicTest> = root.getAsJsonArray("cases").map { element ->
        val case = element.asJsonObject
        DynamicTest.dynamicTest(case.get("name").asString) {
            val expected = case.getAsJsonObject("expected")
            val resolved = ThemeFile.parse(case.get("theme").toString()).resolve(case.get("highContrast").asBoolean)

            val colors = expected.getAsJsonObject("colors")
            assertEquals(colors.entrySet().map { it.key }, resolved.colors.keys.toList())
            for ((token, value) in colors.entrySet()) assertEquals(value.asString, hex(resolved.color(token)), token)

            assertEquals(expected.get("radiusScale").asFloat, resolved.radiusScale, "radius scale")
            val glass = expected.get("glass")
            assertEquals(if (glass.isJsonNull) null else glass.asFloat, resolved.glass, "glass")
            assertEquals(expected.get("ringWidth").asFloat, resolved.ringWidth, "ring width")
            assertEquals(expected.get("translucent").asBoolean, resolved.translucent, "translucent")

            val failing = expected.getAsJsonArray("failing").map {
                val pair = it.asJsonObject
                Triple(pair.get("fg").asString, pair.get("bg").asString, pair.get("minimum").asFloat)
            }
            assertEquals(failing, resolved.failing.map { Triple(it.foreground, it.background, it.minimum) }, "failing pairs")
        }
    }

    @TestFactory
    fun shareCodesDecodeToTheirThemeAndRoundTrip(): List<DynamicTest> = root.getAsJsonArray("cases").map { it.asJsonObject }.filter { it.has("share") }.map { case ->
        DynamicTest.dynamicTest(case.get("name").asString) {
            val code = case.get("share").asString
            val theme = ThemeFile.parse(case.get("theme").toString())
            val decoded = ThemeCodes.decode(code)
            assertEquals(theme.toJson(), decoded.toJson())
            assertEquals(theme.toJson(), ThemeCodes.decode(ThemeCodes.encode(decoded)).toJson())
        }
    }

    @TestFactory
    fun oc1CodesImportToTheirTheme(): List<DynamicTest> = root.getAsJsonArray("cases").map { it.asJsonObject }.filter { it.has("oc1") }.map { case ->
        DynamicTest.dynamicTest(case.get("name").asString) {
            val oc1 = case.getAsJsonObject("oc1")
            val imported = ThemeCodes.importOc1(oc1.get("code").asString, oc1.get("id").asString)
            assertEquals(ThemeFile.parse(case.get("theme").toString()).toJson(), imported.toJson())
        }
    }

    @TestFactory
    fun everyInvalidThemeIsRejected(): List<DynamicTest> = root.getAsJsonArray("invalid").map { element ->
        val case = element.asJsonObject
        DynamicTest.dynamicTest(case.get("name").asString) {
            val path = case.get("path").asString
            val json = case.get("theme").toString()
            val error = assertThrows<InvalidThemeException> { ThemeFile.parse(json) }
            assertTrue(error.problems.any { it.startsWith("$path:") }, "${error.problems} names $path")
            assertTrue(ThemeFile.problems(json).any { it.startsWith("$path:") })
        }
    }
}
