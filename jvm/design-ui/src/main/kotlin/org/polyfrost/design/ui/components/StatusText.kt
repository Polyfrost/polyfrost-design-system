@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import kotlinx.coroutines.delay
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.a11y.Announce
import org.polyfrost.design.ui.a11y.Motion
import org.polyfrost.design.ui.theme.PolyTheme

@Stable
@ExperimentalDesignUiApi
public class StatusMessage internal constructor() {
    public var text: String? by mutableStateOf(null)
        private set

    public var tone: StatusTone by mutableStateOf(StatusTone.Info)
        private set

    internal var serial: Int by mutableIntStateOf(0)
        private set

    public fun show(text: String, tone: StatusTone = StatusTone.Info) {
        this.text = text
        this.tone = tone
        serial++
    }

    public fun clear() {
        text = null
        serial++
    }
}

@ExperimentalDesignUiApi
@Composable
public fun rememberStatusMessage(durationMillis: Long = 2000L): StatusMessage {
    val state = remember { StatusMessage() }
    val serial = state.serial
    LaunchedEffect(state, serial, durationMillis) {
        if (state.text != null && durationMillis > 0L) {
            delay(durationMillis)
            state.clear()
        }
    }
    return state
}

@ExperimentalDesignUiApi
@Composable
public fun StatusText(state: StatusMessage, modifier: Modifier = Modifier) {
    val theme = PolyTheme.current
    val current = state.text
    val last = remember { arrayOf("" to StatusTone.Info) }
    if (current != null) last[0] = current to state.tone
    val (text, tone) = last[0]
    val alpha by Motion.animateFloatAsState(if (current != null) 1f else 0f, Motion.tweenSpec(Motion.standard), "statusText")
    Announce(current)
    val color = if (tone == StatusTone.Info) theme.textColorSecondary else toastColor(tone)
    Text(
        text,
        modifier.graphicsLayer { this.alpha = alpha }.semantics { liveRegion = LiveRegionMode.Polite },
        color,
        theme.typography.small,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
    )
}
