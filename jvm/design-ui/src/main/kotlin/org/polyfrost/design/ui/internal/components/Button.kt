package org.polyfrost.design.ui.internal.components

import org.polyfrost.design.ui.components.localized


public fun iconButtonLabel(iconName: String): String = when (iconName) {
    "left-arrow" -> localized("oneconfig.button.back", "Back")
    "right-arrow" -> localized("oneconfig.button.forward", "Forward")
    "close" -> localized("oneconfig.button.close", "Close")
    "folder" -> localized("oneconfig.button.browse", "Browse")
    "trash" -> localized("oneconfig.list.remove", "Remove")
    else -> iconName.replace('-', ' ').replaceFirstChar { it.uppercase() }
}
