@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.theme

import org.polyfrost.design.tokens.Scheme
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.themes.ThemeJson
import org.polyfrost.design.ui.internal.themes.ThemeSpec

@ExperimentalDesignUiApi
public class InvalidThemeException(message: String, public val problems: List<String> = emptyList()) : IllegalArgumentException(message)

@ExperimentalDesignUiApi
public class ThemeFile internal constructor(internal val json: Map<String, Any?>) {
    public val id: String get() = json["id"] as String

    public val name: String get() = json["name"] as String

    public val author: String? get() = json["author"] as String?

    public val style: ThemeStyle get() = ThemeSpec.styleOf(json["style"] as String)

    public val scheme: Scheme get() = if (json["mode"] == "light") Scheme.Light else Scheme.Dark

    public val seeds: Map<String, String> get() = stringMap("seeds")

    public val tokens: Map<String, String> get() = stringMap("tokens")

    public val highContrast: Map<String, String> get() = stringMap("high-contrast")

    public val radiusScale: Float? get() = ((json["shape"] as Map<*, *>?)?.get("radius-scale") as Double?)?.toFloat()

    public val glass: Float? get() = (json["glass"] as Double?)?.toFloat()

    public val fonts: Map<FontSlot, FontSlotSpec> get() = ThemeSpec.fontsOf(json)

    public fun resolve(highContrast: Boolean = false): ResolvedTheme = ThemeSpec.resolve(this, highContrast)

    public fun toJson(): String = ThemeJson.stringify(json)

    override fun equals(other: Any?): Boolean = other is ThemeFile && toJson() == other.toJson()

    override fun hashCode(): Int = toJson().hashCode()

    override fun toString(): String = toJson()

    private fun stringMap(key: String): Map<String, String> =
        (json[key] as Map<*, *>?)?.entries?.associate { (k, v) -> k as String to v as String } ?: emptyMap()

    @ExperimentalDesignUiApi
    public companion object {
        @JvmStatic
        public fun parse(json: String): ThemeFile = ThemeSpec.load(ThemeJson.parse(json), "The theme is invalid:")

        @JvmStatic
        public fun problems(json: String): List<String> = try {
            ThemeSpec.validate(ThemeJson.parse(json))
        } catch (e: InvalidThemeException) {
            listOf(e.message ?: "The text is not valid JSON.")
        }
    }
}
