@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.fonts

import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.isUnspecified
import androidx.compose.ui.unit.sp
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.themes.surfaceRatio
import org.polyfrost.design.ui.theme.FontSlotSpec
import java.lang.ref.WeakReference
import kotlin.math.max
import kotlin.math.roundToInt

internal data class SlotSizing(val adjust: Float, val pixelSize: Float?) {
    val isIdentity: Boolean get() = adjust == 1f && pixelSize == null

    fun size(size: Float, density: Density, surfaceRatio: Float = 1f): Float {
        val scaled = size * adjust
        val pixel = pixelSize ?: return scaled
        return with(density) {
            val rendered = scaled.sp.toPx() * surfaceRatio
            (max(1, (rendered / pixel).roundToInt()) * pixel / surfaceRatio).toSp().value
        }
    }
}

internal object FontSizing {
    const val MIN_ADJUST: Float = 0.75f
    const val MAX_ADJUST: Float = 1.25f

    private const val DEFAULT_SIZE_SP: Float = 14f

    private class Sized(family: FontFamily, val sizing: SlotSizing) {
        val family = WeakReference(family)
    }

    @Volatile
    private var families: Array<Sized> = emptyArray()

    fun sizing(spec: FontSlotSpec): SlotSizing = SlotSizing(adjust(spec.sizeAdjust), pixelSize(spec.pixelSize))

    fun adjust(value: Float): Float = if (value.isNaN()) 1f else value.coerceIn(MIN_ADJUST, MAX_ADJUST)

    fun pixelSize(value: Float?): Float? = value?.takeIf { it.isFinite() && it > 0f }

    @Synchronized
    fun register(family: FontFamily, sizing: SlotSizing) {
        val kept = families.filter { it.family.get().let { held -> held != null && held !== family } }
        families = (if (sizing.isIdentity) kept else kept + Sized(family, sizing)).toTypedArray()
    }

    fun apply(style: TextStyle, density: Density): TextStyle {
        val sized = families
        if (sized.isEmpty()) return style
        val family = style.fontFamily ?: return style
        val sizing = sized.firstOrNull { it.family.get() === family }?.sizing ?: return style
        val size = style.fontSize
        val value = when {
            size.isSp -> size.value
            size.isUnspecified -> DEFAULT_SIZE_SP
            else -> return style
        }
        return style.copy(fontSize = sizing.size(value, density, surfaceRatio()).sp)
    }
}
