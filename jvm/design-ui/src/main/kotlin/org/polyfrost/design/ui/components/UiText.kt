@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.host.DesignUi
import org.polyfrost.design.ui.host.PolyHost

@ExperimentalDesignUiApi
@Immutable
public class UiText private constructor(
    public val key: String?,
    public val fallback: String,
    public val args: List<Any?>,
    public val value: Any?,
) {
    override fun equals(other: Any?): Boolean =
        this === other || (other is UiText && other.key == key && other.fallback == fallback && other.args == args && other.value == value)

    override fun hashCode(): Int = ((31 * (key?.hashCode() ?: 0) + fallback.hashCode()) * 31 + args.hashCode()) * 31 + (value?.hashCode() ?: 0)

    override fun toString(): String = "UiText(key=$key, fallback=$fallback, args=$args, value=$value)"

    @ExperimentalDesignUiApi
    public companion object {
        @JvmStatic
        public fun literal(text: String): UiText = UiText(null, text, emptyList(), null)

        @JvmStatic
        public fun translatable(key: String, fallback: String, vararg args: Any?): UiText {
            require(key.isNotBlank()) { "Translation key must not be blank" }
            return UiText(key, fallback, args.toList(), null)
        }

        @JvmStatic
        public fun hosted(value: Any, fallback: String): UiText = UiText(null, fallback, emptyList(), value)
    }
}

@ExperimentalDesignUiApi
@Composable
public fun UiText.resolve(): String = resolveWith(DesignUi.current)

internal fun UiText.resolveText(): String = resolveWith(DesignUi.host)

internal fun UiText.resolveWith(host: PolyHost): String {
    val hosted = value
    if (hosted != null) return runCatching { host.resolveText(hosted) }.getOrNull() ?: fallback
    val key = key ?: return fallback
    return runCatching { host.translate(key, *args.toTypedArray()) }.getOrNull() ?: formattedFallback()
}

private fun UiText.formattedFallback(): String =
    if (args.isEmpty()) fallback else runCatching { fallback.format(*args.toTypedArray()) }.getOrDefault(fallback)
