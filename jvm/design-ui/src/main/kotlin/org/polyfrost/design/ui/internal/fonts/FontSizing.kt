@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.fonts

import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.sp
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.theme.FontSlotSpec
import java.util.concurrent.ConcurrentHashMap
import kotlin.math.max
import kotlin.math.roundToInt

internal class SlotSizing(val adjust: Float, val pixelSize: Float?) {
    val isIdentity: Boolean get() = adjust == 1f && pixelSize == null

    fun size(size: Float): Float {
        val scaled = size * adjust
        val pixel = pixelSize ?: return scaled
        return max(1, (scaled / pixel).roundToInt()) * pixel
    }
}

internal object FontSizing {
    const val MIN_ADJUST: Float = 0.75f
    const val MAX_ADJUST: Float = 1.25f

    private val families = ConcurrentHashMap<FontFamily, SlotSizing>()

    fun sizing(spec: FontSlotSpec): SlotSizing = SlotSizing(adjust(spec.sizeAdjust), pixelSize(spec.pixelSize))

    fun adjust(value: Float): Float = if (value.isNaN()) 1f else value.coerceIn(MIN_ADJUST, MAX_ADJUST)

    fun pixelSize(value: Float?): Float? = value?.takeIf { it.isFinite() && it > 0f }

    fun register(family: FontFamily, sizing: SlotSizing) {
        if (!sizing.isIdentity) families[family] = sizing
    }

    fun apply(style: TextStyle): TextStyle {
        if (families.isEmpty()) return style
        val family = style.fontFamily ?: return style
        val sizing = families[family] ?: return style
        val size = style.fontSize
        if (!size.isSp) return style
        return style.copy(fontSize = sizing.size(size.value).sp)
    }
}
