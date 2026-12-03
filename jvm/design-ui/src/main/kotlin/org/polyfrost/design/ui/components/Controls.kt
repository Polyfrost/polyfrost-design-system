@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.calculateEndPadding
import androidx.compose.foundation.layout.calculateStartPadding
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.a11y.A11yRole
import org.polyfrost.design.ui.a11y.Motion
import org.polyfrost.design.ui.a11y.focusRing
import org.polyfrost.design.ui.theme.PolyTheme

private val CHECK_SIZE = 20.dp

@ExperimentalDesignUiApi
public enum class ToggleControl {
    Switch,

    Checkbox,
}

@ExperimentalDesignUiApi
public object ToggleRowDefaults {
    public val size: ControlSize = ControlSize.Large

    public val horizontalPadding: Dp = 12.dp

    public val verticalPadding: Dp = 6.dp

    public val contentSpacing: Dp = 12.dp
}

@ExperimentalDesignUiApi
@Composable
public fun ToggleRow(
    label: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    description: String? = null,
    enabled: Boolean = true,
    control: ToggleControl = ToggleControl.Checkbox,
    framed: Boolean = true,
    size: ControlSize = ToggleRowDefaults.size,
    interactionSource: MutableInteractionSource? = null,
    trackColor: Color = Color.Unspecified,
    contentPadding: PaddingValues? = null,
) {
    val theme = PolyTheme.current
    val source = interactionSource ?: remember { MutableInteractionSource() }
    val hovered by source.collectIsHoveredAsState()
    val shape = theme.buttonShape
    val direction = LocalLayoutDirection.current
    val flush = contentPadding != null &&
        (contentPadding.calculateStartPadding(direction) == 0.dp || contentPadding.calculateEndPadding(direction) == 0.dp)
    val rowBorder by Motion.animateColorAsState(if (hovered && enabled) theme.textColorSecondary else theme.borderColor, label = "toggleRowBorder")
    val frame = if (framed) {
        Modifier
            .focusRing(shape)
            .clip(shape)
            .background(theme.componentBackground, shape)
            .border(1.dp, rowBorder, shape)
    } else {
        Modifier
    }
    RowLayout(
        label,
        description,
        size,
        modifier
            .fillMaxWidth()
            .graphicsLayer { alpha = if (enabled) 1f else theme.disabledAlpha }
            .then(frame)
            .control(
                if (description != null) "$label, $description" else label,
                { onCheckedChange(!checked) },
                role = if (control == ToggleControl.Switch) A11yRole.Switch else A11yRole.Checkbox,
                enabled = enabled,
                checked = checked,
                shape = shape,
                indication = !framed,
                interactionSource = source,
                focusRing = !framed,
                recipe = when {
                    flush -> ControlDefaults.Item
                    else -> ControlDefaults.Framed
                },
            ),
        contentPadding,
    ) {
        when (control) {
            ToggleControl.Switch -> SwitchTrack(checked, hovered && enabled, trackColor, Modifier)
            ToggleControl.Checkbox -> CheckboxBox(checked, hovered && enabled, Modifier)
        }
    }
}

@ExperimentalDesignUiApi
@Composable
public fun ControlRow(
    label: String,
    modifier: Modifier = Modifier,
    description: String? = null,
    enabled: Boolean = true,
    size: ControlSize = ToggleRowDefaults.size,
    trailing: @Composable RowScope.() -> Unit,
) {
    val theme = PolyTheme.current
    RowLayout(
        label,
        description,
        size,
        modifier
            .fillMaxWidth()
            .graphicsLayer { alpha = if (enabled) 1f else theme.disabledAlpha },
        null,
        trailing,
    )
}

@Composable
private fun RowLayout(
    label: String,
    description: String?,
    size: ControlSize,
    modifier: Modifier,
    contentPadding: PaddingValues?,
    trailing: @Composable RowScope.() -> Unit,
) {
    val theme = PolyTheme.current
    val typography = theme.typography
    val inset = if (contentPadding != null) {
        Modifier.padding(contentPadding)
    } else {
        Modifier
            .heightIn(min = size.height)
            .padding(
                horizontal = ToggleRowDefaults.horizontalPadding,
                vertical = if (description != null) ToggleRowDefaults.verticalPadding else 0.dp,
            )
    }
    Row(
        modifier = modifier.then(inset),
        horizontalArrangement = Arrangement.spacedBy(ToggleRowDefaults.contentSpacing),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(theme.spacing.xxs)) {
            Text(label, Modifier, theme.textColor, if (size == ControlSize.Compact) typography.body.copy(fontSize = 13.sp) else typography.body, textAlign = TextAlign.Start)
            if (description != null) {
                Text(description, Modifier, theme.textColorSecondary, typography.small, textAlign = TextAlign.Start)
            }
        }
        trailing()
    }
}
