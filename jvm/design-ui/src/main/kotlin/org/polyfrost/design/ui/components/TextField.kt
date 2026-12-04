@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusEventModifierNode
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.FocusState
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.node.ModifierNodeElement
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.isSpecified
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.a11y.A11y
import org.polyfrost.design.ui.a11y.Motion
import org.polyfrost.design.ui.a11y.a11yField
import org.polyfrost.design.ui.host.DesignUi
import org.polyfrost.design.ui.host.PolyHost
import org.polyfrost.design.ui.internal.fonts.FontSizing
import org.polyfrost.design.ui.internal.themes.surfaceRatio
import org.polyfrost.design.ui.theme.PolyTheme

@ExperimentalDesignUiApi
public object TextFieldDefaults {
    public val size: ControlSize = ControlSize.Regular

    public val horizontalPadding: Dp = FieldDefaults.horizontalPadding(ControlSize.Regular)

    public val contentSpacing: Dp = FieldDefaults.contentSpacing

    public val fill: Color
        @Composable get() = PolyTheme.current.modCardBackground

    public val border: Color
        @Composable get() = FieldDefaults.border

    public val hoverBorder: Color
        @Composable get() = FieldDefaults.hoverBorder

    public val focusBorder: Color
        @Composable get() = FieldDefaults.focusBorder

    public val errorBorder: Color
        @Composable get() = FieldDefaults.errorBorder

    public val shape: Shape
        @Composable get() = FieldDefaults.shape

    public fun fontSize(size: ControlSize): TextUnit = ControlDefaults.metrics(size).fontSize

    public fun iconSize(size: ControlSize): Dp = ControlDefaults.metrics(size).iconSize
}

@Suppress("DEPRECATION")
@ExperimentalDesignUiApi
@Composable
public fun TextField(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    placeholder: String? = null,
    enabled: Boolean = true,
    invalid: Boolean = false,
    singleLine: Boolean = true,
    size: ControlSize = TextFieldDefaults.size,
    label: String? = null,
    leadingIcon: String? = null,
    leading: (@Composable () -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
    masked: Boolean = false,
    maxLength: Int = Int.MAX_VALUE,
    framed: Boolean = true,
    fontSize: TextUnit = TextUnit.Unspecified,
    focusRequester: FocusRequester? = null,
    onSubmit: (() -> Unit)? = null,
    interactionSource: MutableInteractionSource? = null,
    visualTransformation: VisualTransformation? = null,
    hidePlaceholderWhenFocused: Boolean = false,
) {
    var local by remember { mutableStateOf(TextFieldValue(value, TextRange(value.length))) }
    val shown = if (local.text == value) {
        local
    } else {
        TextFieldValue(value, TextRange(local.selection.start.coerceAtMost(value.length), local.selection.end.coerceAtMost(value.length)))
    }
    FieldCore(
        shown,
        { next ->
            local = next
            if (next.text != value) onValueChange(next.text)
        },
        modifier, placeholder, enabled, invalid, singleLine, size, label, leadingIcon, leading, trailing, masked, maxLength, framed,
        fontSize, focusRequester, onSubmit, interactionSource,
        transformation = visualTransformation, hidePlaceholderWhenFocused = hidePlaceholderWhenFocused,
    )
}

@Suppress("DEPRECATION")
@ExperimentalDesignUiApi
@Composable
public fun TextField(
    value: TextFieldValue,
    onValueChange: (TextFieldValue) -> Unit,
    modifier: Modifier = Modifier,
    placeholder: String? = null,
    enabled: Boolean = true,
    invalid: Boolean = false,
    singleLine: Boolean = true,
    size: ControlSize = TextFieldDefaults.size,
    label: String? = null,
    leadingIcon: String? = null,
    leading: (@Composable () -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
    masked: Boolean = false,
    maxLength: Int = Int.MAX_VALUE,
    framed: Boolean = true,
    fontSize: TextUnit = TextUnit.Unspecified,
    focusRequester: FocusRequester? = null,
    onSubmit: (() -> Unit)? = null,
    interactionSource: MutableInteractionSource? = null,
    visualTransformation: VisualTransformation? = null,
    hidePlaceholderWhenFocused: Boolean = false,
) {
    FieldCore(
        value, onValueChange, modifier, placeholder, enabled, invalid, singleLine, size, label, leadingIcon, leading, trailing, masked,
        maxLength, framed, fontSize, focusRequester, onSubmit, interactionSource,
        transformation = visualTransformation, hidePlaceholderWhenFocused = hidePlaceholderWhenFocused,
    )
}

@ExperimentalDesignUiApi
@Composable
public fun FieldLabel(text: String, modifier: Modifier = Modifier) {
    val theme = PolyTheme.current
    Text(text, modifier.padding(bottom = theme.spacing.s), theme.textColorSecondary, PolyTheme.typography.label, 1, TextOverflow.Ellipsis)
}

@ExperimentalDesignUiApi
@Composable
public fun LabeledField(label: String, modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    Column(modifier) {
        FieldLabel(label)
        content()
    }
}

@Suppress("DEPRECATION")
@Composable
internal fun FieldCore(
    value: TextFieldValue,
    onValueChange: (TextFieldValue) -> Unit,
    modifier: Modifier,
    placeholder: String?,
    enabled: Boolean,
    invalid: Boolean,
    singleLine: Boolean,
    size: ControlSize,
    label: String?,
    leadingIcon: String?,
    leading: (@Composable () -> Unit)?,
    trailing: (@Composable () -> Unit)?,
    masked: Boolean,
    maxLength: Int,
    framed: Boolean,
    fontSize: TextUnit,
    focusRequester: FocusRequester?,
    onSubmit: (() -> Unit)?,
    interactionSource: MutableInteractionSource?,
    fill: Color? = null,
    glass: Boolean = false,
    transformation: VisualTransformation? = null,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    hidePlaceholderWhenFocused: Boolean = false,
) {
    val source = interactionSource ?: remember { MutableInteractionSource() }
    val textSize = if (fontSize.isSpecified) fontSize else TextFieldDefaults.fontSize(size)
    val style = rememberFieldStyle(textSize)
    val focused by source.collectIsFocusedAsState()
    val previous = remember { arrayOf(value) }
    LaunchedEffect(value) {
        val old = previous[0]
        previous[0] = value
        if (focused) speakChange(old, value, masked)
    }
    @Suppress("DEPRECATION")
    BasicTextField(
        value = value,
        onValueChange = { next -> onValueChange(next.limitedFrom(value, maxLength)) },
        modifier = fieldModifier(
            modifier, source, invalid, enabled, singleLine, framed, fill ?: TextFieldDefaults.fill, glass,
            spokenLabel(label ?: placeholder, value.text, masked), focusRequester, onSubmit,
        ),
        enabled = enabled,
        singleLine = singleLine,
        textStyle = style,
        cursorBrush = SolidColor(PolyTheme.accent),
        visualTransformation = transformation ?: maskFor(masked),
        keyboardOptions = keyboardOptions,
        interactionSource = source,
        decorationBox = { inner ->
            FieldDecoration(value.text.isEmpty(), hidePlaceholderWhenFocused, framed, placeholder, leadingIcon, leading, singleLine, size, textSize, source, trailing, inner)
        },
    )
}

@Suppress("DEPRECATION")
private fun maskFor(masked: Boolean): VisualTransformation = if (masked) PasswordVisualTransformation() else VisualTransformation.None

private class Edit(val start: Int, val removed: String, val inserted: String)

private fun editBetween(old: TextFieldValue, new: String): Edit {
    val text = old.text
    val anchorStart = old.selection.min.coerceIn(0, text.length)
    val anchorEnd = old.selection.max.coerceIn(anchorStart, text.length)
    var prefix = 0
    while (prefix < anchorStart && prefix < new.length && text[prefix] == new[prefix]) prefix++
    var suffix = 0
    val suffixLimit = text.length - maxOf(anchorEnd, prefix)
    while (suffix < suffixLimit && suffix < new.length - prefix && text[text.length - 1 - suffix] == new[new.length - 1 - suffix]) suffix++
    if (prefix < anchorStart || suffix < text.length - anchorEnd) {
        prefix = 0
        while (prefix < text.length && prefix < new.length && text[prefix] == new[prefix]) prefix++
        suffix = 0
        while (suffix < text.length - prefix && suffix < new.length - prefix && text[text.length - 1 - suffix] == new[new.length - 1 - suffix]) suffix++
    }
    return Edit(prefix, text.substring(prefix, text.length - suffix), new.substring(prefix, new.length - suffix))
}

private fun String.takeWhole(count: Int): String {
    if (count >= length) return this
    if (count <= 0) return ""
    val end = if (Character.isHighSurrogate(this[count - 1])) count - 1 else count
    return substring(0, end)
}

private fun TextFieldValue.limitedFrom(old: TextFieldValue, maxLength: Int): TextFieldValue {
    if (text == old.text || text.length <= maxLength || text.length <= old.text.length) return this
    val edit = editBetween(old, text)
    val head = text.substring(0, edit.start)
    val tail = text.substring(edit.start + edit.inserted.length)
    val kept = edit.inserted.takeWhole(maxLength - head.length - tail.length)
    return TextFieldValue(head + kept + tail, TextRange(head.length + kept.length))
}

private fun spokenText(text: String, masked: Boolean): String = when {
    masked -> if (text.length == 1) "hidden character" else "${text.length} hidden characters"
    text == " " -> "space"
    text == "\n" -> "new line"
    text == "\t" -> "tab"
    text.isBlank() -> "${text.length} spaces"
    else -> text
}

private fun speakChange(old: TextFieldValue, new: TextFieldValue, masked: Boolean) {
    if (!A11y.narratorActive()) return
    val spoken = if (old.text == new.text) {
        if (old.selection == new.selection) return
        val text = new.text
        val selection = new.selection
        when {
            !selection.collapsed -> "selected " + spokenText(text.substring(selection.min, selection.max), masked)
            text.isEmpty() -> "blank"
            selection.start == text.length && old.selection.start != text.length -> "end"
            selection.start == 0 && old.selection.start != 0 -> "start"
            else -> {
                val from = minOf(old.selection.start, selection.start).coerceIn(0, text.length)
                val to = maxOf(old.selection.start, selection.start).coerceIn(0, text.length)
                if (from == to) return
                spokenText(text.substring(from, to), masked)
            }
        }
    } else {
        val edit = editBetween(old, new.text)
        when {
            edit.inserted.isNotEmpty() -> spokenText(edit.inserted, masked)
            edit.removed.isNotEmpty() -> "deleted " + spokenText(edit.removed, masked)
            else -> return
        }
    }
    A11y.say(spoken, true)
}

private fun spokenLabel(label: String?, value: String, masked: Boolean): String {
    val content = when {
        value.isEmpty() -> "blank"
        masked -> "${value.length} hidden characters"
        else -> value
    }
    return if (label.isNullOrBlank()) content else "$label, $content"
}

@Composable
private fun rememberFieldStyle(fontSize: TextUnit): TextStyle {
    val theme = PolyTheme.current
    val density = LocalDensity.current
    return remember(theme, fontSize, density, surfaceRatio()) { FontSizing.apply(TextStyle(color = theme.textColor, fontSize = fontSize, fontFamily = theme.fontFamily), density) }
}

@Composable
private fun fieldModifier(
    modifier: Modifier,
    source: MutableInteractionSource,
    invalid: Boolean,
    enabled: Boolean,
    singleLine: Boolean,
    framed: Boolean,
    fill: Color,
    glass: Boolean,
    label: String?,
    focusRequester: FocusRequester?,
    onSubmit: (() -> Unit)?,
): Modifier {
    val theme = PolyTheme.current
    val host = DesignUi.current
    val focused by source.collectIsFocusedAsState()
    val border by Motion.animateColorAsState(FieldDefaults.borderColor(FieldState.of(false, focused, invalid)), Motion.colorSpec(), "fieldBorder")
    val shape = TextFieldDefaults.shape
    val frame = when {
        !framed -> Modifier
        glass -> Modifier.glassFrame(shape, { fill }, { border }, hover = false)
        else -> Modifier.background(fill, shape).border(1.dp, border, shape)
    }
    return modifier
        .then(TextInputFocusElement(host))
        .then(if (focusRequester != null) Modifier.focusRequester(focusRequester) else Modifier)
        .a11yField(label)
        .then(
            if (onSubmit != null && singleLine) {
                Modifier.onPreviewKeyEvent { event ->
                    val submit = enabled && event.type == KeyEventType.KeyDown && (event.key == Key.Enter || event.key == Key.NumPadEnter)
                    if (submit) onSubmit()
                    submit
                }
            } else {
                Modifier
            },
        )
        .graphicsLayer { alpha = if (enabled) 1f else theme.disabledAlpha }
        .then(frame)
}

@Composable
private fun FieldDecoration(
    empty: Boolean,
    hidePlaceholderWhenFocused: Boolean,
    framed: Boolean,
    placeholder: String?,
    leadingIcon: String?,
    leading: (@Composable () -> Unit)?,
    singleLine: Boolean,
    size: ControlSize,
    fontSize: TextUnit,
    source: MutableInteractionSource,
    trailing: (@Composable () -> Unit)?,
    inner: @Composable () -> Unit,
) {
    val theme = PolyTheme.current
    val hovered by source.collectIsHoveredAsState()
    val focused by source.collectIsFocusedAsState()
    val iconColor by Motion.animateColorAsState(if (hovered || focused) theme.textColor else theme.textColorSecondary, Motion.colorSpec())
    Row(
        modifier = if (framed) {
            Modifier
                .defaultMinSize(minHeight = size.height)
                .padding(horizontal = FieldDefaults.horizontalPadding(size), vertical = if (singleLine) 4.dp else 7.dp)
        } else {
            Modifier
        },
        verticalAlignment = if (singleLine) Alignment.CenterVertically else Alignment.Top,
        horizontalArrangement = Arrangement.spacedBy(FieldDefaults.contentSpacing),
    ) {
        when {
            leading != null -> leading()
            leadingIcon != null -> Icon(leadingIcon, null, Modifier.size(TextFieldDefaults.iconSize(size)), iconColor)
        }
        FieldText(empty && !(hidePlaceholderWhenFocused && focused), placeholder, singleLine, fontSize, inner)
        trailing?.invoke()
    }
}

@Composable
private fun RowScope.FieldText(
    empty: Boolean,
    placeholder: String?,
    singleLine: Boolean,
    fontSize: TextUnit,
    inner: @Composable () -> Unit,
) {
    Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
        if (empty && placeholder != null) {
            Text(
                placeholder,
                Modifier,
                PolyTheme.current.textColorSecondary,
                PolyTheme.typography.body.copy(fontSize = fontSize, fontWeight = FontWeight.Normal),
                if (singleLine) 1 else Int.MAX_VALUE,
                TextOverflow.Ellipsis,
            )
        }
        inner()
    }
}

private data class TextInputFocusElement(val host: PolyHost) : ModifierNodeElement<TextInputFocusNode>() {
    override fun create() = TextInputFocusNode(host)

    override fun update(node: TextInputFocusNode) {
        node.host = host
    }
}

private class TextInputFocusNode(var host: PolyHost) : Modifier.Node(), FocusEventModifierNode {
    private var holder: PolyHost? = null

    override fun onFocusEvent(focusState: FocusState) {
        if (focusState.isFocused) hold() else release()
    }

    override fun onDetach() = release()

    private fun hold() {
        if (holder != null) return
        holder = host
        host.onTextInputFocus(this, true)
    }

    private fun release() {
        val held = holder ?: return
        holder = null
        held.onTextInputFocus(this, false)
    }
}
