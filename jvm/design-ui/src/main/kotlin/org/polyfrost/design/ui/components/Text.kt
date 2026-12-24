@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorProducer
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import net.kyori.adventure.text.Component
import org.apache.logging.log4j.LogManager
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.host.DesignUi
import org.polyfrost.design.ui.internal.components.StyledText
import org.polyfrost.design.ui.internal.components.componentText
import org.polyfrost.design.ui.internal.components.legacyText
import org.polyfrost.design.ui.theme.PolyTheme
import java.util.concurrent.ConcurrentHashMap
import dev.deftu.textile.Text as TextileText

private val LOGGER = LogManager.getLogger("DesignUI")

private val warnedTextTypes = ConcurrentHashMap.newKeySet<Class<*>>()

@ExperimentalDesignUiApi
@Composable
public fun Text(
    text: String,
    modifier: Modifier = Modifier,
    color: Color = Color.Unspecified,
    style: TextStyle = PolyTheme.typography.body,
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow = TextOverflow.Clip,
    softWrap: Boolean = true,
    textAlign: TextAlign? = null,
    colorProducer: ColorProducer? = null,
    onTextLayout: ((TextLayoutResult) -> Unit)? = null,
    legacyFormatting: Boolean = true,
) {
    if (legacyFormatting) {
        StyledText(legacyText(text), modifier, color, style, maxLines, overflow, softWrap, textAlign, colorProducer, onTextLayout)
    } else {
        val literal = remember(text) { AnnotatedString(text) }
        StyledText(literal, modifier, color, style, maxLines, overflow, softWrap, textAlign, colorProducer, onTextLayout)
    }
}

@ExperimentalDesignUiApi
@Composable
public fun Text(
    text: AnnotatedString,
    modifier: Modifier = Modifier,
    color: Color = Color.Unspecified,
    style: TextStyle = PolyTheme.typography.body,
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow = TextOverflow.Clip,
    softWrap: Boolean = true,
    textAlign: TextAlign? = null,
    colorProducer: ColorProducer? = null,
    onTextLayout: ((TextLayoutResult) -> Unit)? = null,
) {
    StyledText(text, modifier, color, style, maxLines, overflow, softWrap, textAlign, colorProducer, onTextLayout)
}

@ExperimentalDesignUiApi
@Composable
public fun Text(
    text: TextileText,
    modifier: Modifier = Modifier,
    color: Color = Color.Unspecified,
    style: TextStyle = PolyTheme.typography.body,
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow = TextOverflow.Clip,
    softWrap: Boolean = true,
    textAlign: TextAlign? = null,
    colorProducer: ColorProducer? = null,
    onTextLayout: ((TextLayoutResult) -> Unit)? = null,
) {
    val annotated = remember(text) { componentText(text) }
    StyledText(annotated, modifier, color, style, maxLines, overflow, softWrap, textAlign, colorProducer, onTextLayout)
}

@Deprecated("Use the overload that takes a Textile Text", level = DeprecationLevel.HIDDEN)
@ExperimentalDesignUiApi
@Composable
public fun Text(
    text: Component,
    modifier: Modifier = Modifier,
    color: Color = Color.Unspecified,
    style: TextStyle = PolyTheme.typography.body,
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow = TextOverflow.Clip,
    softWrap: Boolean = true,
    textAlign: TextAlign? = null,
    colorProducer: ColorProducer? = null,
    onTextLayout: ((TextLayoutResult) -> Unit)? = null,
) {
    val converted = remember(text) {
        when (val value = platformText(text)) {
            is TextileText -> value
            else -> TextileText.literal(unsupportedText(value))
        }
    }
    Text(converted, modifier, color, style, maxLines, overflow, softWrap, textAlign, colorProducer, onTextLayout)
}

@ExperimentalDesignUiApi
@Composable
public fun Text(
    text: List<String>,
    modifier: Modifier = Modifier,
    color: Color = Color.Unspecified,
    style: TextStyle = PolyTheme.typography.body,
    maxLines: Int = Int.MAX_VALUE,
    overflow: TextOverflow = TextOverflow.Clip,
    softWrap: Boolean = true,
    textAlign: TextAlign? = null,
    colorProducer: ColorProducer? = null,
    legacyFormatting: Boolean = true,
) {
    Column(modifier) {
        for (line in text) Text(line, Modifier, color, style, maxLines, overflow, softWrap, textAlign, colorProducer, legacyFormatting = legacyFormatting)
    }
}

internal fun platformText(text: Any): Any = runCatching { DesignUi.host.wrapPlatformText(text) }.getOrNull() ?: text

private fun unsupportedText(value: Any): String {
    if (warnedTextTypes.add(value.javaClass)) LOGGER.warn("Text does not support {}; drawing its toString() instead", value.javaClass.name)
    return value.toString()
}

@Composable
private fun AnyText(
    text: Any,
    modifier: Modifier,
    color: Color,
    style: TextStyle,
    textAlign: TextAlign,
    maxLines: Int,
    overflow: TextOverflow,
) {
    when (val value = platformText(text)) {
        is String -> Text(value, modifier, color, style, maxLines, overflow, textAlign = textAlign, legacyFormatting = true)
        is AnnotatedString -> Text(value, modifier, color, style, maxLines, overflow, textAlign = textAlign)
        is TextileText -> Text(value, modifier, color, style, maxLines, overflow, textAlign = textAlign)
        is Iterable<*> -> Column(modifier) {
            for (line in value) if (line != null) AnyText(line, Modifier, color, style, textAlign, maxLines, overflow)
        }
        else -> Text(unsupportedText(value), modifier, color, style, maxLines, overflow, textAlign = textAlign, legacyFormatting = true)
    }
}
