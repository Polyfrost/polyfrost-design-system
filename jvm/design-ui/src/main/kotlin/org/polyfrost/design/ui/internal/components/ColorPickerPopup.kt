@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.components

import androidx.compose.animation.core.withInfiniteAnimationFrameNanos
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import org.polyfrost.compose.render.PolyColor
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.components.FieldState
import org.polyfrost.design.ui.components.SurfaceKind
import org.polyfrost.design.ui.components.Switch
import org.polyfrost.design.ui.components.TextField
import org.polyfrost.design.ui.components.controllerAdjust
import org.polyfrost.design.ui.components.fieldFrame
import org.polyfrost.design.ui.components.localized
import org.polyfrost.design.ui.components.control
import org.polyfrost.design.ui.components.themedSurface
import org.polyfrost.design.ui.components.transparencyCheckerboard
import org.polyfrost.design.ui.internal.themes.Accent
import org.polyfrost.design.ui.internal.themes.LocalTheme
import kotlin.math.abs
import kotlin.math.roundToInt
import org.polyfrost.design.ui.components.ColorPickerModel as PublicColorPickerModel

private val PickerShape @Composable get() = LocalTheme.current.popupShape

private fun colorToHsb(color: Color): FloatArray {
    val r = color.red
    val g = color.green
    val b = color.blue
    val max = maxOf(r, g, b)
    val min = minOf(r, g, b)
    val delta = max - min
    val brightness = max
    val saturation = if (max == 0f) 0f else delta / max
    val hue = when {
        delta == 0f -> 0f
        max == r -> ((g - b) / delta).mod(6f) * 60f
        max == g -> ((b - r) / delta + 2f) * 60f
        else -> ((r - g) / delta + 4f) * 60f
    }
    return floatArrayOf(hue, saturation, brightness)
}

private fun hsbToColor(hue: Float, saturation: Float, brightness: Float, alpha: Float = 1f): Color {
    val h = hue / 60f
    val c = brightness * saturation
    val x = c * (1f - abs(h.mod(2f) - 1f))
    val m = brightness - c
    val (r, g, b) = when {
        h < 1f -> Triple(c, x, 0f)
        h < 2f -> Triple(x, c, 0f)
        h < 3f -> Triple(0f, c, x)
        h < 4f -> Triple(0f, x, c)
        h < 5f -> Triple(x, 0f, c)
        else -> Triple(c, 0f, x)
    }
    return Color(r + m, g + m, b + m, alpha)
}

public fun colorToHex(color: Color): String {
    val argb = color.toArgb()
    val a = (argb shr 24) and 0xFF
    val r = (argb shr 16) and 0xFF
    val g = (argb shr 8) and 0xFF
    val b = argb and 0xFF
    return if (a == 255) "%02X%02X%02X".format(r, g, b)
    else "%02X%02X%02X%02X".format(a, r, g, b)
}

private fun hexToColor(hex: String): Color? {
    val h = hex.removePrefix("#").trim()
    return try {
        when (h.length) {
            6 -> Color(
                Integer.parseInt(h.substring(0, 2), 16) / 255f,
                Integer.parseInt(h.substring(2, 4), 16) / 255f,
                Integer.parseInt(h.substring(4, 6), 16) / 255f,
            )

            8 -> Color(
                Integer.parseInt(h.substring(2, 4), 16) / 255f,
                Integer.parseInt(h.substring(4, 6), 16) / 255f,
                Integer.parseInt(h.substring(6, 8), 16) / 255f,
                Integer.parseInt(h.substring(0, 2), 16) / 255f,
            )

            else -> null
        }
    } catch (_: Exception) {
        null
    }
}

public class ColorPickerModel(initialColor: Color, hasAlpha: Boolean = true) : PublicColorPickerModel() {
    private val hsb = colorToHsb(initialColor)
    public var hue: Float by mutableFloatStateOf(hsb[0])
    public var saturation: Float by mutableFloatStateOf(hsb[1])
    public var brightness: Float by mutableFloatStateOf(hsb[2])
    public var alpha: Float by mutableFloatStateOf(initialColor.alpha)
    private var chromaState by mutableStateOf(false)
    public var chromaEnabled: Boolean
        get() = chromaState
        set(value) {
            if (!value) {
                hue = savedHue()
                chromaTurn = 0f
            }
            chromaState = value
        }
    public val alphaEnabled: Boolean = hasAlpha
    override var chromaSpeed: Float by mutableFloatStateOf(1f)
    public var gradientEnabled: Boolean by mutableStateOf(false)
    public var gradientColor: Color by mutableStateOf(initialColor)

    override val color: Color get() = savedColor()

    override val chroma: Boolean get() = chromaEnabled

    override val gradient: Color? get() = if (gradientEnabled) gradientColor else null

    override fun set(color: Color) {
        chromaTurn = 0f
        applyFrom(color)
    }

    /** How far [hue] is turned past the saved hue, so the picker matches every other chroma colour right now */
    private var chromaTurn = 0f

    public fun currentColor(): Color = hsbToColor(hue, saturation, brightness, alpha)

    /** The colour to save, which is [currentColor] with any chroma turn taken back out */
    public fun savedColor(): Color = hsbToColor(savedHue(), saturation, brightness, alpha)

    private fun savedHue(): Float = (hue - chromaTurn).mod(360f)

    public fun turnChroma() {
        val turn = PolyColor.chromaTurn(chromaSpeed) * 360f
        hue = (savedHue() + turn) % 360f
        chromaTurn = turn
    }

    public fun applyFrom(color: Color) {
        val newHsb = colorToHsb(color)
        hue = newHsb[0]
        saturation = newHsb[1]
        brightness = newHsb[2]
        alpha = color.alpha
    }
}

@Composable
public fun ChromaColorAnimation(
    model: ColorPickerModel,
    onColorChanged: (Color) -> Unit,
) {
    LaunchedEffect(model.chromaEnabled) {
        if (!model.chromaEnabled) return@LaunchedEffect
        while (true) {
            withInfiniteAnimationFrameNanos {
                model.turnChroma()
                onColorChanged(model.currentColor())
            }
        }
    }
}

public fun filterNumberInput(input: String): String {
    val sb = StringBuilder()
    var hasDot = false
    for ((i, c) in input.withIndex()) {
        when {
            c == '-' && i == 0 -> sb.append(c)
            c == '.' && !hasDot -> { hasDot = true; sb.append(c) }
            c.isDigit() -> sb.append(c)
        }
    }
    return sb.toString()
}

public fun createColorPickerModel(
    initialColor: Color,
    hasAlpha: Boolean,
    chroma: Boolean,
    chromaSpeed: Float,
    gradient: Color?,
): PublicColorPickerModel = ColorPickerModel(initialColor, hasAlpha).also { configure(it, initialColor, chroma, chromaSpeed, gradient) }

public fun updateColorPickerModel(model: PublicColorPickerModel, color: Color, chroma: Boolean, chromaSpeed: Float, gradient: Color?) {
    val real = model.implementation
    if (real is ColorPickerModel) configure(real, color, chroma, chromaSpeed, gradient) else model.set(color)
}

private fun configure(model: ColorPickerModel, color: Color, chroma: Boolean, chromaSpeed: Float, gradient: Color?) {
    model.chromaEnabled = false
    model.set(color)
    model.chromaSpeed = chromaSpeed
    model.chromaEnabled = chroma
    model.gradientEnabled = gradient != null
    if (gradient != null) model.gradientColor = gradient
}

@Composable
public fun ColorPickerPanel(
    model: PublicColorPickerModel,
    onColorChanged: (Color) -> Unit,
    onDismiss: () -> Unit,
    modifier: Modifier,
    chromaCapable: Boolean,
    gradientCapable: Boolean,
) {
    val real = model.implementation
    val picker = real as? ColorPickerModel ?: remember(real) {
        ColorPickerModel(real.color, true).also { configure(it, real.color, real.chroma, real.chromaSpeed, real.gradient) }
    }
    val changed: (Color) -> Unit = if (picker === real) onColorChanged else { color -> real.set(color); onColorChanged(color) }
    ChromaColorAnimation(picker) {}
    ColorPickerPopup(picker, changed, onDismiss, chromaCapable, gradientCapable, modifier)
}

@Composable
public fun ColorPickerPopup(
    model: ColorPickerModel,
    onColorChanged: (Color) -> Unit,
    onClose: () -> Unit,
    chromaCapable: Boolean = true,
    gradientCapable: Boolean = false,
    modifier: Modifier = Modifier,
) {
    val theme = LocalTheme.current
    val currentOnColorChanged by rememberUpdatedState(onColorChanged)
    fun save() = currentOnColorChanged(model.savedColor())
    val hue = model.hue
    val saturation = model.saturation
    val brightness = model.brightness
    val alpha = model.alpha
    val chromaEnabled = model.chromaEnabled
    val chromaSpeed = model.chromaSpeed
    var hexText by remember(model) { mutableStateOf(colorToHex(model.currentColor())) }
    var hexFocused by remember { mutableStateOf(false) }
    var alphaText by remember(model) { mutableStateOf((model.alpha * 100f).roundToInt().toString()) }
    var speedText by remember(model) { mutableStateOf("%.1f".format(model.chromaSpeed)) }
    var gradientText by remember(model) { mutableStateOf(colorToHex(model.gradientColor)) }

    val currentColor = model.currentColor()

    Column(
        modifier = modifier
            .width(280.dp)
            .shellTransition()
            .themedSurface(SurfaceKind.Popup, PickerShape)
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            LegacyText(localized("oneconfig.colour.picker", "Colour picker"), color = theme.textColor, fontSize = theme.typography.body.fontSize)
            Icon(
                "close",
                color = theme.textColorSecondary,
                modifier = Modifier.size(14.dp)
                    .control(
                        label = localized("oneconfig.colour.picker.close", "Close"),
                        onClick = onClose,
                        shape = LocalTheme.current.circleShape,
                        indication = false,
                    )
            )
        }

        var sbPaneSize by remember { mutableStateOf(Size.Zero) }
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(160.dp)
                .controllerAdjust(shape = LocalTheme.current.shapes.field) { delta ->
                    model.saturation = (model.saturation + delta.x).coerceIn(0f, 1f)
                    model.brightness = (model.brightness - delta.y).coerceIn(0f, 1f)
                    hexText = colorToHex(model.currentColor())
                    save()
                }
                .clip(LocalTheme.current.shapes.field)
                .onSizeChanged { sbPaneSize = Size(it.width.toFloat(), it.height.toFloat()) }
                .drawWithCache {
                    val hueColor = hsbToColor(hue, 1f, 1f)
                    val horizontalGradient = Brush.horizontalGradient(listOf(Color.White, hueColor))
                    val verticalGradient = Brush.verticalGradient(listOf(Color.Transparent, Color.Black))
                    onDrawBehind {
                        drawRect(horizontalGradient)
                        drawRect(verticalGradient)
                    }
                }
                .pointerInput(Unit) {
                    awaitEachGesture {
                        val down = awaitFirstDown()
                        fun update(x: Float, y: Float) {
                            model.saturation = (x / sbPaneSize.width).coerceIn(0f, 1f)
                            model.brightness = 1f - (y / sbPaneSize.height).coerceIn(0f, 1f)
                            val c = model.currentColor()
                            hexText = colorToHex(c)
                            save()
                        }
                        update(down.position.x, down.position.y)
                        do {
                            val event = awaitPointerEvent()
                            event.changes.forEach { ch ->
                                if (ch.pressed) {
                                    update(ch.position.x, ch.position.y)
                                    ch.consume()
                                }
                            }
                        } while (event.changes.any { it.pressed })
                    }
                }
        ) {
            val selectorX = (saturation * sbPaneSize.width).coerceIn(0f, sbPaneSize.width)
            val selectorY = ((1f - brightness) * sbPaneSize.height).coerceIn(0f, sbPaneSize.height)
            Box(
                modifier = Modifier
                    .offset {
                        IntOffset(
                            (selectorX - 7.dp.toPx()).roundToInt(),
                            (selectorY - 7.dp.toPx()).roundToInt()
                        )
                    }
                    .size(14.dp)
                    .border(2.dp, Color.White, LocalTheme.current.circleShape)
                    .background(currentColor, LocalTheme.current.circleShape)
            )
        }

        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(16.dp)
                .controllerAdjust(shape = LocalTheme.current.shapes.field) { delta ->
                    model.hue = (model.hue + delta.x * 360f).coerceIn(0f, 360f)
                    hexText = colorToHex(model.currentColor())
                    save()
                }
                .clip(LocalTheme.current.shapes.field)
                .drawWithCache {
                    val hueGradient = Brush.horizontalGradient(
                        listOf(
                            Color.Red, Color.Yellow, Color.Green, Color.Cyan,
                            Color.Blue, Color.Magenta, Color.Red
                        )
                    )
                    onDrawBehind { drawRect(hueGradient) }
                }
                .pointerInput(Unit) {
                    awaitEachGesture {
                        val down = awaitFirstDown()
                        fun update(x: Float) {
                            model.hue = ((x / size.width) * 360f).coerceIn(0f, 360f)
                            val c = model.currentColor()
                            hexText = colorToHex(c)
                            save()
                        }
                        update(down.position.x)
                        do {
                            val event = awaitPointerEvent()
                            event.changes.forEach { ch ->
                                if (ch.pressed) {
                                    update(ch.position.x)
                                    ch.consume()
                                }
                            }
                        } while (event.changes.any { it.pressed })
                    }
                }
        ) {
            var hueBarWidth by remember { mutableStateOf(0f) }
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(16.dp)
                    .onSizeChanged { hueBarWidth = it.width.toFloat() }
            )
            Box(
                modifier = Modifier
                    .align(Alignment.CenterStart)
                    .offset { IntOffset(((hue / 360f) * hueBarWidth - 5.dp.toPx()).roundToInt().coerceAtLeast(0), 0) }
                    .size(10.dp, 10.dp)
                    .clip(LocalTheme.current.circleShape)
                    .background(Color.White)
                    .border(1.dp, Color.White.copy(0.5f), LocalTheme.current.checkBoxShape)
            )
        }

        if (model.alphaEnabled) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                LegacyText(localized("oneconfig.colour.opacity", "Opacity"), color = theme.textColorSecondary, fontSize = theme.typography.small.fontSize)
                SliderValueField(
                    text = alphaText,
                    unit = "%",
                    onValueChange = { input ->
                        val filtered = input.filter { it.isDigit() }.take(3)
                        alphaText = filtered
                        filtered.toIntOrNull()?.coerceIn(0, 100)?.let { pct ->
                            model.alpha = pct / 100f
                            val c = model.currentColor()
                            hexText = colorToHex(c)
                            save()
                        }
                    },
                )
            }
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(16.dp)
                    .controllerAdjust(shape = LocalTheme.current.shapes.field) { delta ->
                        model.alpha = (model.alpha + delta.x).coerceIn(0f, 1f)
                        alphaText = (model.alpha * 100f).roundToInt().toString()
                        hexText = colorToHex(model.currentColor())
                        save()
                    }
                    .clip(LocalTheme.current.shapes.field)
                    .transparencyCheckerboard()
                    .drawWithCache {
                        val opaqueColor = hsbToColor(hue, saturation, brightness, 1f)
                        val alphaGradient = Brush.horizontalGradient(
                            listOf(opaqueColor.copy(alpha = 0f), opaqueColor)
                        )
                        onDrawBehind {
                            drawRect(alphaGradient)
                        }
                    }
                    .pointerInput(Unit) {
                        awaitEachGesture {
                            val down = awaitFirstDown()
                            fun update(x: Float) {
                                model.alpha = (x / size.width).coerceIn(0f, 1f)
                                alphaText = (model.alpha * 100f).roundToInt().toString()
                                val c = model.currentColor()
                                hexText = colorToHex(c)
                                save()
                            }
                            update(down.position.x)
                            do {
                                val event = awaitPointerEvent()
                                event.changes.forEach { ch ->
                                    if (ch.pressed) {
                                        update(ch.position.x)
                                        ch.consume()
                                    }
                                }
                            } while (event.changes.any { it.pressed })
                        }
                    }
            ) {
                var alphaBarWidth by remember { mutableStateOf(0f) }
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(16.dp)
                        .onSizeChanged { alphaBarWidth = it.width.toFloat() }
                )
                Box(
                    modifier = Modifier
                        .align(Alignment.CenterStart)
                        .offset { IntOffset(((alpha) * alphaBarWidth - 5.dp.toPx()).roundToInt().coerceAtLeast(0), 0) }
                        .size(10.dp, 10.dp)
                        .clip(LocalTheme.current.circleShape)
                        .background(Color.White)
                        .border(1.dp, Color.White.copy(0.5f), LocalTheme.current.checkBoxShape)
                )
            }
        }

        // only PolyColor properties can persist the chroma flag so Int and java.awt.Color ones would
        // appear to work until the screen closed
        if (chromaCapable) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .size(14.dp)
                            .clip(LocalTheme.current.circleShape)
                            .background(
                                Brush.sweepGradient(
                                    listOf(
                                        Color.Red, Color.Yellow, Color.Green,
                                        Color.Cyan, Color.Blue, Color.Magenta, Color.Red
                                    )
                                )
                            )
                    )
                    LegacyText(localized("oneconfig.colour.chroma", "Chroma"), color = theme.textColor, fontSize = theme.typography.label.fontSize)
                }
                Switch(chromaEnabled, {
                    model.chromaEnabled = it
                    hexText = colorToHex(model.currentColor())
                    save()
                }, stateLabel = true)
            }
        }

        if (gradientCapable) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .size(14.dp)
                            .clip(LocalTheme.current.circleShape)
                            .background(Brush.horizontalGradient(listOf(currentColor, model.gradientColor)))
                    )
                    LegacyText(localized("oneconfig.colour.gradient", "Gradient"), color = theme.textColor, fontSize = theme.typography.label.fontSize)
                }
                Switch(model.gradientEnabled, {
                    model.gradientEnabled = it
                    if (it && model.gradientColor.toArgb() == currentColor.toArgb()) {
                        model.gradientColor = hsbToColor((model.hue + 40f) % 360f, model.saturation, model.brightness, model.alpha)
                        gradientText = colorToHex(model.gradientColor)
                    }
                    save()
                }, stateLabel = true)
            }
        }

        if (gradientCapable && model.gradientEnabled) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(
                    modifier = Modifier
                        .size(24.dp)
                        .clip(LocalTheme.current.shapes.field)
                        .background(model.gradientColor)
                        .border(1.dp, theme.borderColor, LocalTheme.current.shapes.field)
                )
                PickerTextField(
                    gradientText,
                    { input ->
                        val filtered = input.filter { it.isLetterOrDigit() }.take(8)
                        gradientText = filtered
                        hexToColor(filtered)?.let { c ->
                            model.gradientColor = c
                            save()
                        }
                    },
                    Modifier.weight(1f),
                    prefix = "#",
                    label = localized("oneconfig.colour.gradient", "Gradient"),
                )
            }
        }

        if (chromaCapable && chromaEnabled) {
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    LegacyText(localized("oneconfig.colour.speed", "Speed"), color = theme.textColorSecondary, fontSize = theme.typography.small.fontSize)
                    SliderValueField(
                        text = speedText,
                        unit = "x",
                        onValueChange = { input ->
                            val filtered = filterNumberInput(input).take(4)
                            speedText = filtered
                            filtered.toFloatOrNull()?.coerceIn(0.1f, 4f)?.let {
                                model.chromaSpeed = it
                                save()
                            }
                        },
                    )
                }
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(16.dp)
                        .controllerAdjust(shape = LocalTheme.current.shapes.field) { delta ->
                            model.chromaSpeed = (model.chromaSpeed + delta.x * 4f).coerceIn(0.1f, 4f)
                            speedText = "%.1f".format(model.chromaSpeed)
                            save()
                        }
                        .clip(LocalTheme.current.shapes.field)
                        .drawWithCache {
                            val gradient = Brush.horizontalGradient(
                                listOf(theme.componentBackground, Accent)
                            )
                            onDrawBehind { drawRect(gradient) }
                        }
                        .pointerInput(Unit) {
                            awaitEachGesture {
                                val down = awaitFirstDown()
                                fun update(x: Float) {
                                    model.chromaSpeed = ((x / size.width) * 4f).coerceIn(0.1f, 4f)
                                    speedText = "%.1f".format(model.chromaSpeed)
                                    save()
                                }
                                update(down.position.x)
                                do {
                                    val event = awaitPointerEvent()
                                    event.changes.forEach { ch ->
                                        if (ch.pressed) {
                                            update(ch.position.x); ch.consume()
                                        }
                                    }
                                } while (event.changes.any { it.pressed })
                            }
                        }
                ) {
                    var speedBarWidth by remember { mutableStateOf(0f) }
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(16.dp)
                            .onSizeChanged { speedBarWidth = it.width.toFloat() }
                    )
                    Box(
                        modifier = Modifier
                            .align(Alignment.CenterStart)
                            .offset {
                                IntOffset(
                                    (((chromaSpeed - 0.1f) / 3.9f) * speedBarWidth - 5.dp.toPx())
                                        .roundToInt().coerceAtLeast(0), 0
                                )
                            }
                            .size(10.dp, 10.dp)
                            .clip(LocalTheme.current.circleShape)
                            .background(Color.White)
                            .border(1.dp, Color.White.copy(0.5f), LocalTheme.current.checkBoxShape)
                    )
                }
            }
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                modifier = Modifier
                    .size(32.dp)
                    .clip(LocalTheme.current.shapes.field)
                    .background(currentColor)
                    .border(1.dp, theme.borderColor, LocalTheme.current.shapes.field)
            )

            PickerTextField(
                if (chromaEnabled && !hexFocused) colorToHex(currentColor) else hexText,
                { input ->
                    val filtered = input.filter { it.isLetterOrDigit() }.take(8)
                    hexText = filtered
                    hexToColor(filtered)?.let { c ->
                        model.applyFrom(c)
                        alphaText = (model.alpha * 100f).roundToInt().toString()
                        save()
                    }
                },
                Modifier.weight(1f),
                prefix = "#",
                label = localized("oneconfig.colour", "Colour"),
                onFocusChange = { focused ->
                    if (focused && !hexFocused) hexText = colorToHex(model.currentColor())
                    hexFocused = focused
                },
            )
        }
    }
}

@Composable
private fun SliderValueField(
    text: String,
    onValueChange: (String) -> Unit,
    unit: String? = null,
    width: Dp = 56.dp,
) {
    PickerTextField(
        text,
        onValueChange,
        Modifier.width(width),
        suffix = unit,
        fontSize = LocalTheme.current.typography.small.fontSize,
        horizontalPadding = 8.dp,
        verticalPadding = 4.dp,
    )
}

@Composable
private fun PickerTextField(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier,
    prefix: String? = null,
    suffix: String? = null,
    label: String? = null,
    fontSize: TextUnit = LocalTheme.current.typography.label.fontSize,
    horizontalPadding: Dp = 10.dp,
    verticalPadding: Dp = 7.dp,
    onFocusChange: ((Boolean) -> Unit)? = null,
) {
    val theme = LocalTheme.current
    val source = rememberInteractionSource()
    val focused by source.collectIsFocusedAsState()
    val hovered by source.collectIsHoveredAsState()
    val latestOnFocusChange by rememberUpdatedState(onFocusChange)
    LaunchedEffect(focused) { latestOnFocusChange?.invoke(focused) }
    Box(
        modifier
            .hoverable(source)
            .fieldFrame(FieldState.of(hovered, focused))
            .padding(horizontal = horizontalPadding, vertical = verticalPadding),
        contentAlignment = Alignment.CenterStart,
    ) {
        TextField(
            value,
            onValueChange,
            Modifier.fillMaxWidth(),
            label = label,
            framed = false,
            fontSize = fontSize,
            leading = prefix?.let { text -> @Composable { LegacyText(text, color = theme.textColorSecondary, fontSize = fontSize) } },
            trailing = suffix?.let { text -> @Composable { LegacyText(text, color = theme.textColorSecondary, fontSize = fontSize) } },
            interactionSource = source,
        )
    }
}
