@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.border
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.PopupPositionProvider
import kotlinx.coroutines.delay
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.a11y.Announce
import org.polyfrost.design.ui.a11y.Motion
import org.polyfrost.design.ui.host.DesignUi
import org.polyfrost.design.ui.host.PolyToast
import org.polyfrost.design.ui.internal.components.RetainedPopup
import org.polyfrost.design.ui.theme.PolyTheme
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicLong
import org.polyfrost.design.ui.internal.themes.resolvedStatus

@ExperimentalDesignUiApi
public object Toasts {
    internal class Toast(val text: String, val tone: StatusTone, durationMillis: Long, val owner: Any?, val style: ToastStyle? = null) {
        val id: Long = nextId.incrementAndGet()
        val persistent: Boolean = durationMillis <= 0L
        var remainingMillis: Long = durationMillis
        val visibility: MutableTransitionState<Boolean> = MutableTransitionState(false).apply { targetState = true }

        fun close() {
            visibility.targetState = false
        }
    }

    private val nextId = AtomicLong()

    internal val queue = mutableStateListOf<Toast>()

    private val fallbacks = CopyOnWriteArrayList<PolyToast>()

    internal val hosts = HostStack(::release)

    @JvmStatic
    public fun show(text: String, tone: StatusTone = StatusTone.Info, durationMillis: Long = 4000L, style: ToastStyle? = null): ToastHandle {
        val owner = currentScreen()
        if (owner == null || !hosts.hosts(owner)) {
            val fallback = DesignUi.host.showToast(text, tone, durationMillis) ?: return ToastHandle(null, null)
            fallbacks.removeIf { !it.isShowing }
            fallbacks += fallback
            return ToastHandle(null, fallback)
        }
        val toast = Toast(text, tone, durationMillis, owner, style)
        mutateFeedbackState { queue += toast }
        return ToastHandle(toast, null)
    }

    @JvmStatic
    public fun dismissAll() {
        mutateFeedbackState { queue.forEach { it.close() } }
        for (fallback in fallbacks) {
            fallbacks.remove(fallback)
            fallback.dismiss()
        }
    }

    internal fun remove(toast: Toast) {
        mutateFeedbackState { queue -= toast }
    }

    internal fun release(owner: Any) {
        mutateFeedbackState { queue.removeAll { it.owner === owner } }
    }
}

@ExperimentalDesignUiApi
public class ToastHandle internal constructor(private val toast: Toasts.Toast?, private val fallback: PolyToast?) {
    public val isShowing: Boolean
        get() = when {
            toast != null -> toast in Toasts.queue && toast.visibility.targetState
            fallback != null -> fallback.isShowing
            else -> false
        }

    public fun dismiss() {
        toast?.let { mutateFeedbackState { it.close() } }
        fallback?.dismiss()
    }
}

@ExperimentalDesignUiApi
public class ToastStyle(
    public val icon: String? = null,
    public val iconColor: Color = Color.Unspecified,
    public val borderColor: Color = Color.Unspecified,
) {
    override fun equals(other: Any?): Boolean =
        other is ToastStyle && other.icon == icon && other.iconColor == iconColor && other.borderColor == borderColor

    override fun hashCode(): Int = ((icon?.hashCode() ?: 0) * 31 + iconColor.hashCode()) * 31 + borderColor.hashCode()
}

@ExperimentalDesignUiApi
public object ToastDefaults {
    @JvmField public val maxVisible: Int = 3

    public val maxWidth: Dp = 360.dp

    public val margin: Dp = 16.dp

    public val alignment: Alignment = Alignment.TopCenter

    public val borderWidth: Dp = 1.dp
}

@ExperimentalDesignUiApi
@Composable
public fun ToastHost(
    modifier: Modifier = Modifier,
    alignment: Alignment = ToastDefaults.alignment,
    inPlace: Boolean = false,
    margin: Dp = ToastDefaults.margin,
) {
    if (feedbackSuppressed()) return
    val slot = Toasts.hosts.rememberSlot(fallback = false, depth = feedbackDepth(), owner = rememberFeedbackOwner())
    ToastHostLayer(slot, modifier, alignment, inPlace, margin)
}

@Composable
internal fun ToastHostLayer(
    slot: HostSlot,
    modifier: Modifier,
    alignment: Alignment,
    inPlace: Boolean = false,
    margin: Dp = ToastDefaults.margin,
) {
    val shown = Toasts.queue.filter { it.owner === slot.owner }.take(ToastDefaults.maxVisible)
    if (shown.isEmpty()) return
    if (!Toasts.hosts.isActive(slot)) return
    val marginPx = with(LocalDensity.current) { margin.roundToPx() }
    val provider = remember(alignment, marginPx, inPlace) {
        if (inPlace) RegionAlignedPosition(alignment, marginPx) else WindowAlignedPosition(alignment, marginPx)
    }
    val fromBottom = alignment == Alignment.BottomStart || alignment == Alignment.BottomCenter || alignment == Alignment.BottomEnd
    val horizontal = when (alignment) {
        Alignment.TopStart, Alignment.CenterStart, Alignment.BottomStart -> Alignment.Start
        Alignment.TopEnd, Alignment.CenterEnd, Alignment.BottomEnd -> Alignment.End
        else -> Alignment.CenterHorizontally
    }
    RetainedPopup(provider, null, false) {
        val hover = rememberHoverState()
        Column(
            modifier = modifier.widthIn(max = ToastDefaults.maxWidth).hoverable(hover.interactionSource),
            verticalArrangement = Arrangement.spacedBy(8.dp),
            horizontalAlignment = horizontal,
        ) {
            for (toast in if (fromBottom) shown.asReversed() else shown) {
                key(toast.id) { ToastItem(toast, hover.hovered) }
            }
        }
    }
}

@Composable
private fun ToastItem(toast: Toasts.Toast, paused: Boolean) {
    val state = toast.visibility
    if (state.isIdle && !state.targetState) {
        LaunchedEffect(toast) { Toasts.remove(toast) }
    }
    LaunchedEffect(toast, paused) {
        if (paused || toast.persistent || !toast.visibility.targetState) return@LaunchedEffect
        val start = System.currentTimeMillis()
        try {
            delay(toast.remainingMillis.coerceAtLeast(0L))
        } finally {
            toast.remainingMillis -= System.currentTimeMillis() - start
        }
        toast.close()
    }
    Announce(toast.text)
    AnimatedVisibility(
        visibleState = state,
        enter = Motion.enter(fadeIn() + expandVertically(expandFrom = Alignment.Top)),
        exit = Motion.exit(fadeOut() + shrinkVertically(shrinkTowards = Alignment.Top)),
    ) {
        ToastCard(toast)
    }
}

@Composable
private fun ToastCard(toast: Toasts.Toast) {
    val theme = PolyTheme.current
    val style = toast.style
    val border = style?.borderColor ?: Color.Unspecified
    val iconColor = style?.iconColor ?: Color.Unspecified
    Row(
        modifier = Modifier.framedPopupSurface(theme.popupShape)
            .then(if (border.isSpecified) Modifier.border(ToastDefaults.borderWidth, border, theme.popupShape) else Modifier)
            .semantics { liveRegion = LiveRegionMode.Polite }
            .padding(start = 12.dp, end = 4.dp, top = 4.dp, bottom = 4.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(style?.icon ?: toast.tone.iconName, null, Modifier.size(16.dp), if (iconColor.isSpecified) iconColor else toastColor(toast.tone))
        Text(toast.text, Modifier.weight(1f, fill = false).padding(vertical = 6.dp), theme.textColor, theme.typography.label)
        IconButton("close", localized("oneconfig.ui.toast.dismiss", "Dismiss"), toast::close, size = ControlSize.Compact, tooltip = null)
    }
}

@Composable
internal fun toastColor(tone: StatusTone): Color {
    val theme = PolyTheme.current
    val status = theme.resolvedStatus
    return when (tone) {
        StatusTone.Success -> status?.success?.text ?: theme.success
        StatusTone.Danger -> status?.danger?.text ?: theme.error
        StatusTone.Warning -> status?.warning?.text ?: theme.warning
        StatusTone.Neutral -> PolyTheme.accent
        StatusTone.Info -> status?.info?.text ?: theme.info
    }
}

private val StatusTone.iconName: String
    get() = when (this) {
        StatusTone.Neutral -> "refresh"
        StatusTone.Info -> "info"
        StatusTone.Success -> "check-circle"
        StatusTone.Warning, StatusTone.Danger -> "alert-circle"
    }

private class RegionAlignedPosition(private val alignment: Alignment, private val margin: Int) : PopupPositionProvider {
    override fun calculatePosition(anchorBounds: IntRect, windowSize: IntSize, layoutDirection: LayoutDirection, popupContentSize: IntSize): IntOffset {
        val space = IntSize((anchorBounds.width - margin * 2).coerceAtLeast(0), (anchorBounds.height - margin * 2).coerceAtLeast(0))
        val placed = alignment.align(popupContentSize, space, layoutDirection)
        val x = anchorBounds.left + margin + placed.x
        val y = anchorBounds.top + margin + placed.y
        return IntOffset(
            x.coerceIn(0, (windowSize.width - popupContentSize.width).coerceAtLeast(0)),
            y.coerceIn(0, (windowSize.height - popupContentSize.height).coerceAtLeast(0)),
        )
    }
}

private class WindowAlignedPosition(private val alignment: Alignment, private val margin: Int) : PopupPositionProvider {
    override fun calculatePosition(anchorBounds: IntRect, windowSize: IntSize, layoutDirection: LayoutDirection, popupContentSize: IntSize): IntOffset {
        val space = IntSize((windowSize.width - margin * 2).coerceAtLeast(0), (windowSize.height - margin * 2).coerceAtLeast(0))
        val placed = alignment.align(popupContentSize, space, layoutDirection)
        return IntOffset(placed.x + margin, placed.y + margin)
    }
}
