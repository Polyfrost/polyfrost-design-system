@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.isSpecified
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.a11y.A11yRole
import org.polyfrost.design.ui.a11y.Motion
import org.polyfrost.design.ui.a11y.a11y
import org.polyfrost.design.ui.theme.PolyTheme
import org.polyfrost.design.ui.theme.PolyThemeData
import org.polyfrost.design.ui.theme.ThemeStyle
import kotlin.math.roundToInt

@ExperimentalDesignUiApi
public object ProgressBarDefaults {
    @JvmField public val INDETERMINATE_MILLIS: Int = 1200

    public fun trackColor(theme: PolyThemeData): Color = theme.controlTrackColor.let { it.copy(alpha = it.alpha * TRACK_ALPHA) }

    public fun thickness(size: ControlSize): Dp = when (size) {
        ControlSize.Compact -> 4.dp
        ControlSize.Regular -> 6.dp
        ControlSize.Large -> 8.dp
        ControlSize.ExtraLarge -> 10.dp
    }
}

private val TRACK_ALPHA = 0.35f
private val SEGMENT_FRACTION = 0.4f
private val REDUCED_FILL_ALPHA = 0.5f
private val PROGRESS_MILLIS = 250

@ExperimentalDesignUiApi
@Composable
public fun ProgressBar(
    progress: Float?,
    modifier: Modifier = Modifier,
    size: ControlSize = ControlSize.Compact,
    tint: Color = Color.Unspecified,
    trackColor: Color = Color.Unspecified,
    thickness: Dp = Dp.Unspecified,
    orientation: Orientation = Orientation.Horizontal,
) {
    val theme = PolyTheme.current
    val shape = theme.shapes.pill
    val rounded = theme.style != ThemeStyle.Pixel
    val track = if (trackColor.isSpecified) trackColor else ProgressBarDefaults.trackColor(theme)
    val brush = if (tint.isSpecified) SolidColor(tint) else theme.accentBrush
    val value = progress?.coerceIn(0f, 1f)
    val shown by animateFloatAsState(value ?: 0f, Motion.tweenSpec(PROGRESS_MILLIS), label = "progress")
    val reduced = Motion.reduced
    val sweep: State<Float>? = if (value == null && !reduced) {
        rememberInfiniteTransition(label = "progressSweep").animateFloat(
            initialValue = 0f,
            targetValue = 1f,
            animationSpec = infiniteRepeatable(tween(ProgressBarDefaults.INDETERMINATE_MILLIS, easing = LinearEasing)),
            label = "progressSweep",
        )
    } else {
        null
    }
    val label = if (value == null) {
        layoutString("oneconfig.ui.loading", "Loading")
    } else {
        "${(value * 100f).roundToInt()}%"
    }
    val bar = if (thickness.isSpecified) thickness else ProgressBarDefaults.thickness(size)
    val vertical = orientation == Orientation.Vertical
    val segmentPath = remember { Path() }
    Box(
        Modifier
            .then(modifier)
            .then(if (vertical) Modifier.fillMaxHeight().width(bar) else Modifier.fillMaxWidth().height(bar))
            .a11y(label, A11yRole.ProgressBar, null, null, shape, false)
            .semantics {
                progressBarRangeInfo = if (value == null) ProgressBarRangeInfo.Indeterminate else ProgressBarRangeInfo(value, 0f..1f)
            }
            .clip(shape)
            .drawBehind {
                val area = this.size
                val length = if (vertical) area.height else area.width
                val corner = if (rounded) CornerRadius(area.minDimension / 2f) else CornerRadius.Zero
                fun segment(from: Float, extent: Float, alpha: Float = 1f) {
                    val lead = if (rounded && from <= 0f) area.minDimension else 0f
                    val end = CornerRadius(if (rounded) minOf(area.minDimension, extent) / 2f else 0f)
                    val start = if (lead > 0f) CornerRadius.Zero else end
                    val near = from - lead
                    val far = from + extent
                    val bounds = if (vertical) {
                        RoundRect(0f, length - far, area.width, length - near, end, end, start, start)
                    } else {
                        RoundRect(near, 0f, far, area.height, start, end, end, start)
                    }
                    segmentPath.reset()
                    segmentPath.addRoundRect(bounds)
                    drawPath(segmentPath, brush, alpha)
                }
                drawRoundRect(track, cornerRadius = corner)
                when {
                    value != null -> if (shown > 0f) segment(0f, length * shown)
                    sweep == null -> segment(0f, length, REDUCED_FILL_ALPHA)
                    else -> {
                        val extent = length * SEGMENT_FRACTION
                        segment(sweep.value * (length + extent) - extent, extent)
                    }
                }
            },
    )
}
