@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.painter.Painter
import org.polyfrost.design.ui.ExperimentalDesignUiApi

@ExperimentalDesignUiApi
public sealed interface MenuEntry

@ExperimentalDesignUiApi
public class MenuAction(
    label: UiText,
    public val onClick: () -> Unit,
    public val icon: String? = null,
    public val painter: Painter? = null,
    public val detail: String? = null,
    style: ControlStyle = ControlStyle.Ghost,
    public val enabled: Boolean = true,
    public val disabledReason: String? = null,
    public val checked: Boolean? = null,
    public val shortcutHint: String? = null,
    public val badge: String? = null,
    public val size: MenuItemSize = MenuItemSize.Compact,
    public val leading: (@Composable () -> Unit)? = null,
    public val children: List<MenuEntry> = emptyList(),
    danger: Boolean = false,
    public val dismissOnClick: Boolean = true,
    public val dangerColor: Color = Color.Unspecified,
) : MenuEntry {
    public constructor(
        label: String,
        onClick: () -> Unit,
        icon: String? = null,
        painter: Painter? = null,
        detail: String? = null,
        style: ControlStyle = ControlStyle.Ghost,
        enabled: Boolean = true,
        disabledReason: String? = null,
        checked: Boolean? = null,
        shortcutHint: String? = null,
        badge: String? = null,
        size: MenuItemSize = MenuItemSize.Compact,
        leading: (@Composable () -> Unit)? = null,
        children: List<MenuEntry> = emptyList(),
        danger: Boolean = false,
        dismissOnClick: Boolean = true,
        dangerColor: Color = Color.Unspecified,
    ) : this(
        UiText.literal(label), onClick, icon, painter, detail, style, enabled, disabledReason, checked,
        shortcutHint, badge, size, leading, children, danger, dismissOnClick, dangerColor,
    )

    public val labelUiText: UiText = label

    public val label: String get() = labelUiText.resolveText()

    public val style: ControlStyle = if (danger) ControlStyle.Danger else style

    public val danger: Boolean get() = style == ControlStyle.Danger || style == ControlStyle.DangerFilled
}

@ExperimentalDesignUiApi
public data object MenuSeparator : MenuEntry

@ExperimentalDesignUiApi
public class MenuHeading(public val text: String) : MenuEntry

@ExperimentalDesignUiApi
public class MenuRadioGroup<T>(
    public val options: List<T>,
    public val selected: T,
    public val label: (T) -> String,
    public val onSelect: (T) -> Unit,
    public val closeOnSelect: Boolean = true,
) : MenuEntry

@ExperimentalDesignUiApi
public class MenuIconRow(public val items: List<MenuAction>) : MenuEntry

@ExperimentalDesignUiApi
public class MenuCustomItem(public val content: @Composable () -> Unit) : MenuEntry
