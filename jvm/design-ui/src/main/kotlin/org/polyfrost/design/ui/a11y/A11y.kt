@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.a11y

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Outline
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import org.jetbrains.annotations.ApiStatus
import org.polyfrost.compose.host.controller.Controllers
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.host.DesignUi
import org.polyfrost.design.ui.host.PolyFocusRing
import org.polyfrost.design.ui.host.concentricRadius
import org.polyfrost.design.ui.theme.PolyTheme

@ExperimentalDesignUiApi
public enum class A11yRole(public val spoken: String) {
    Button("button"),
    Tab("tab"),
    Checkbox("checkbox"),
    Switch("switch"),
    Option("option"),
    Link("link"),
    TextField("edit box"),
    Slider("slider"),
    RadioButton("radio button"),
    MenuItem("menu item"),
    Dialog("dialog"),
    Heading("heading"),
    Image("image"),
    ProgressBar("progress bar"),
    ;

    internal val semanticsRole: Role?
        get() = when (this) {
            Button, MenuItem -> Role.Button
            Tab -> Role.Tab
            Checkbox -> Role.Checkbox
            Switch -> Role.Switch
            Option -> Role.DropdownList
            RadioButton -> Role.RadioButton
            Image -> Role.Image
            Link, TextField, Slider, Dialog, Heading, ProgressBar -> null
        }
}

@ExperimentalDesignUiApi
public object A11y {
    private val REPEAT_MS = 1500L

    private var lastAnnounce = ""
    private var lastAnnounceAt = 0L

    private var keyboardInput by mutableStateOf(false)

    @JvmStatic
    public val keyboardMode: Boolean
        get() = keyboardInput

    @ApiStatus.Internal
    @JvmStatic
    public fun reportInput(keyboard: Boolean) {
        if (keyboardInput != keyboard) keyboardInput = keyboard
    }

    @JvmStatic
    public fun narratorActive(): Boolean = runCatching { DesignUi.host.narratorActive }.getOrDefault(false)

    @JvmStatic
    public fun say(text: String): Unit = say(text, false)

    @JvmStatic
    public fun say(text: String, interrupt: Boolean) {
        if (text.isBlank() || !narratorActive()) return
        runCatching { DesignUi.host.narrate(text, interrupt) }
    }

    @JvmStatic
    public fun announce(text: String) {
        if (text.isBlank() || !narratorActive()) return
        val now = System.currentTimeMillis()
        if (text == lastAnnounce && now - lastAnnounceAt < REPEAT_MS) return
        lastAnnounce = text
        lastAnnounceAt = now
        say(text, false)
    }

    @JvmStatic
    public fun describe(label: String, role: A11yRole): String = describe(label, role, null, null)

    @JvmStatic
    public fun describe(label: String, role: A11yRole, selected: Boolean?, checked: Boolean?): String = buildString {
        append(label)
        if (role.spoken.isNotEmpty()) append(", ").append(role.spoken)
        if (selected == true) append(", selected")
        checked?.let { append(if (it) ", checked" else ", not checked") }
    }

    @JvmStatic
    public fun focused(label: String?, role: A11yRole, selected: Boolean?, checked: Boolean?) {
        if (label.isNullOrBlank()) return
        say(describe(label, role, selected, checked), true)
    }
}

@ExperimentalDesignUiApi
@Composable
public fun isKeyboardMode(): Boolean = A11y.keyboardMode

@ExperimentalDesignUiApi
@Composable
public fun Announce(text: String?) {
    LaunchedEffect(text) { text?.let(A11y::announce) }
}

@ExperimentalDesignUiApi
public fun Modifier.focusRing(): Modifier = focusRing(null)

@ExperimentalDesignUiApi
public fun Modifier.focusRing(shape: Shape?): Modifier = composed {
    var focused by remember { mutableStateOf(false) }
    onFocusChanged { focused = it.isFocused }.then(ringDrawing(shape, false) { focused })
}

@ExperimentalDesignUiApi
public fun Modifier.focusRing(shape: Shape?, visible: Boolean): Modifier = composed {
    val shown by rememberUpdatedState(visible)
    ringDrawing(shape, true) { shown }
}

@Composable
private fun ringDrawing(shape: Shape?, onController: Boolean, visible: () -> Boolean): Modifier {
    val ring = PolyFocusRing.current
    val outline = shape ?: PolyTheme.current.buttonShape
    return Modifier.drawWithContent {
        drawContent()
        if (PolyFocusRing.shows(visible(), A11y.keyboardMode, Controllers.isActive, onController)) drawFocusRing(outline, ring)
    }
}

private fun ContentDrawScope.drawFocusRing(shape: Shape, ring: PolyFocusRing) {
    val gapPx = ring.gap.toPx()
    val widthPx = ring.width.toPx()
    val outline = shape.createOutline(size, layoutDirection, this)
    if (gapPx > 0f) drawOutsideStroke(shape, outline, gapPx / 2f, gapPx, ring.gapColor)
    drawOutsideStroke(shape, outline, gapPx + widthPx / 2f, widthPx, ring.color)
}

private fun ContentDrawScope.drawOutsideStroke(shape: Shape, outline: Outline, offset: Float, width: Float, color: Color) {
    val stroke = Stroke(width)
    when (outline) {
        is Outline.Rectangle -> drawOutline(Outline.Rectangle(outline.rect.inflate(offset)), color, style = stroke)
        is Outline.Rounded -> drawOutline(Outline.Rounded(outline.roundRect.outset(offset)), color, style = stroke)
        is Outline.Generic -> translate(-offset, -offset) {
            val grown = Size(size.width + offset * 2f, size.height + offset * 2f)
            drawOutline(shape.createOutline(grown, layoutDirection, this), color, style = stroke)
        }
    }
}

private fun RoundRect.outset(offset: Float): RoundRect = RoundRect(
    left - offset,
    top - offset,
    right + offset,
    bottom + offset,
    topLeftCornerRadius.outset(offset),
    topRightCornerRadius.outset(offset),
    bottomRightCornerRadius.outset(offset),
    bottomLeftCornerRadius.outset(offset),
)

private fun CornerRadius.outset(offset: Float): CornerRadius =
    CornerRadius(concentricRadius(x, offset), concentricRadius(y, offset))

@ExperimentalDesignUiApi
public fun Modifier.a11y(label: String?, role: A11yRole): Modifier = a11y(label, role, null, null, null, true)

@ExperimentalDesignUiApi
public fun Modifier.a11y(
    label: String?,
    role: A11yRole,
    selected: Boolean?,
    checked: Boolean?,
    shape: Shape?,
    ring: Boolean,
): Modifier = composed {
    val spoken by rememberUpdatedState(label)
    val state by rememberUpdatedState(selected to checked)
    var focused by remember { mutableStateOf(false) }
    var spokenState by remember { mutableStateOf(selected to checked) }
    LaunchedEffect(selected, checked) {
        val now = selected to checked
        if (now == spokenState) return@LaunchedEffect
        spokenState = now
        if (focused && A11y.keyboardMode) A11y.focused(spoken, role, selected, checked)
    }
    semantics {
        label?.let { contentDescription = it }
        role.semanticsRole?.let { this.role = it }
        selected?.let { this.selected = it }
        checked?.let { toggleableState = ToggleableState(it) }
    }.onFocusChanged {
        if (it.isFocused == focused) return@onFocusChanged
        focused = it.isFocused
        if (focused && A11y.keyboardMode) A11y.focused(spoken, role, state.first, state.second)
    }.then(if (ring) Modifier.focusRing(shape) else Modifier)
}

@ExperimentalDesignUiApi
public fun Modifier.a11yField(label: String?): Modifier = a11y(label, A11yRole.TextField, null, null, null, false)

@ExperimentalDesignUiApi
public fun Modifier.notFocusable(): Modifier = focusProperties { canFocus = false }
