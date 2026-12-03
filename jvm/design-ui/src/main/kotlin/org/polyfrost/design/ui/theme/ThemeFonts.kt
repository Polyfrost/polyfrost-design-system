package org.polyfrost.design.ui.theme

import org.polyfrost.design.ui.ExperimentalDesignUiApi

@ExperimentalDesignUiApi
public enum class FontSlot(public val id: String) {
    Sans("sans"),
    Display("display"),
    Mono("mono"),
    Pixel("pixel"),
    ;

    public companion object {
        public fun fromId(id: String): FontSlot? = entries.firstOrNull { it.id == id }
    }
}

@ExperimentalDesignUiApi
public data class FontSlotSpec(
    val family: String,
    val files: List<String> = emptyList(),
    val fallback: List<String> = emptyList(),
    val sizeAdjust: Float = 1f,
    val pixelSize: Float? = null,
)
