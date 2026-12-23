package org.polyfrost.design.ui.internal.components

import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorProducer
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.*
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.*
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.sp
import dev.deftu.textile.minecraft.MCTextStyle
import org.polyfrost.design.ui.internal.fonts.FontSizing
import org.polyfrost.design.ui.internal.themes.LocalTheme
import dev.deftu.textile.Text as TextileText

private val LEGACY_CHAR = '§'

private val LEGACY_COLORS = mapOf(
    '0' to 0x000000, '1' to 0x0000AA, '2' to 0x00AA00, '3' to 0x00AAAA,
    '4' to 0xAA0000, '5' to 0xAA00AA, '6' to 0xFFAA00, '7' to 0xAAAAAA,
    '8' to 0x555555, '9' to 0x5555FF, 'a' to 0x55FF55, 'b' to 0x55FFFF,
    'c' to 0xFF5555, 'd' to 0xFF55FF, 'e' to 0xFFFF55, 'f' to 0xFFFFFF,
)

public fun parseLegacyFormatting(text: String, baseColor: Color): AnnotatedString = buildAnnotatedString {
    var color = baseColor
    var bold = false
    var italic = false
    var strikethrough = false
    var underline = false

    fun currentStyle() = SpanStyle(
        color = color,
        fontWeight = if (bold) FontWeight.Bold else null,
        fontStyle = if (italic) FontStyle.Italic else null,
        textDecoration = when {
            strikethrough && underline -> TextDecoration.combine(listOf(TextDecoration.LineThrough, TextDecoration.Underline))
            strikethrough -> TextDecoration.LineThrough
            underline -> TextDecoration.Underline
            else -> null
        },
    )

    val pending = StringBuilder()
    fun flush() {
        if (pending.isEmpty()) return
        withStyle(currentStyle()) { append(pending.toString()) }
        pending.setLength(0)
    }

    var i = 0
    while (i < text.length) {
        val c = text[i]
        if (c == LEGACY_CHAR && i + 1 < text.length) {
            val code = text[i + 1].lowercaseChar()
            val colorValue = LEGACY_COLORS[code]
            when {
                colorValue != null -> {
                    flush()
                    color = Color(0xFF000000.toInt() or colorValue)
                    bold = false; italic = false; strikethrough = false; underline = false
                }
                code == 'l' -> { flush(); bold = true }
                code == 'o' -> { flush(); italic = true }
                code == 'm' -> { flush(); strikethrough = true }
                code == 'n' -> { flush(); underline = true }
                code == 'r' -> {
                    flush()
                    color = baseColor
                    bold = false; italic = false; strikethrough = false; underline = false
                }
                code == 'k' -> { /* obfuscated is unsupported so swallow the code */ flush() }
                else -> {
                    pending.append(c).append(text[i + 1])
                }
            }
            i += 2
        } else {
            pending.append(c)
            i++
        }
    }
    flush()
}

@Composable
public fun LegacyText(
    text: String,
    modifier: Modifier = Modifier,
    color: Color,
    fontSize: TextUnit = 14.sp,
    lineHeight: TextUnit? = null,
    shift: BaselineShift = BaselineShift.None,
    fontWeight: FontWeight = FontWeight.Normal,
    textAlign: TextAlign = TextAlign.Start,
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow = TextOverflow.Clip,
    colorProducer: ColorProducer? = null,
) {
    BasicText(
        if (text.indexOf(LEGACY_CHAR) >= 0) parseLegacyFormatting(text, color) else AnnotatedString(text),
        style = FontSizing.apply(
            TextStyle(
                fontSize = fontSize, fontWeight = fontWeight,
                fontFamily = LocalTheme.current.typography.family,
                color = color,
                lineHeight = lineHeight ?: TextStyle.Default.lineHeight,
                textAlign = textAlign,
                baselineShift = shift,
            ),
            LocalDensity.current,
        ),
        maxLines = maxLines,
        overflow = overflow,
        modifier = modifier,
        color = colorProducer,
    )
}

@Composable
public fun StyledText(
    text: AnnotatedString,
    modifier: Modifier,
    color: Color,
    style: TextStyle,
    maxLines: Int,
    overflow: TextOverflow,
    softWrap: Boolean,
    textAlign: TextAlign?,
    colorProducer: ColorProducer?,
    onTextLayout: ((TextLayoutResult) -> Unit)?,
) {
    val theme = LocalTheme.current
    val resolved = when {
        color.isSpecified -> color
        style.color.isSpecified -> style.color
        else -> theme.textColor
    }
    BasicText(
        text = text,
        modifier = modifier,
        style = FontSizing.apply(
            style.merge(
                TextStyle(
                    color = resolved,
                    fontFamily = style.fontFamily ?: theme.typography.family,
                    textAlign = textAlign ?: style.textAlign,
                ),
            ),
            LocalDensity.current,
        ),
        onTextLayout = onTextLayout,
        overflow = overflow,
        softWrap = softWrap,
        maxLines = maxLines,
        color = colorProducer,
    )
}

public fun legacyText(text: String): AnnotatedString =
    if (text.indexOf(LEGACY_CHAR) >= 0) parseLegacyFormatting(text, Color.Unspecified) else AnnotatedString(text)

public fun componentText(text: TextileText): AnnotatedString = buildAnnotatedString {
    text.forEachRun { run ->
        withStyle(componentSpanStyle(MCTextStyle.from(run.style))) {
            append(parseLegacyFormatting(run.content, Color.Unspecified))
        }
    }
}

private fun componentSpanStyle(style: MCTextStyle): SpanStyle {
    val strikethrough = style.isStrikethrough == true
    val underlined = style.isUnderlined == true
    return SpanStyle(
        color = style.color?.let { Color(it.rgb).copy(alpha = 1f) } ?: Color.Unspecified,
        fontWeight = if (style.isBold == true) FontWeight.Bold else null,
        fontStyle = if (style.isItalic == true) FontStyle.Italic else null,
        textDecoration = when {
            strikethrough && underlined -> TextDecoration.combine(listOf(TextDecoration.LineThrough, TextDecoration.Underline))
            strikethrough -> TextDecoration.LineThrough
            underlined -> TextDecoration.Underline
            else -> null
        },
    )
}
