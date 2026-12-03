@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.host

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.components.ContextMenuRoot
import org.polyfrost.design.ui.components.FeedbackHosts
import org.polyfrost.design.ui.components.ProvideTextContextMenu
import org.polyfrost.design.ui.components.WithoutFeedbackHosts
import org.polyfrost.design.ui.theme.ProvidePolyTheme

@ExperimentalDesignUiApi
public enum class PolyLayer {
    Screen,
    Hud,
}

@ExperimentalDesignUiApi
@Composable
public fun PolyRoot(
    owner: Any?,
    layer: PolyLayer = PolyLayer.Screen,
    provideTheme: Boolean = layer == PolyLayer.Hud,
    content: @Composable () -> Unit,
) {
    CompositionLocalProvider(LocalPolyHost provides DesignUi.current) {
        when (layer) {
            PolyLayer.Hud -> WithoutFeedbackHosts {
                if (provideTheme) ProvidePolyTheme(content = content) else RootMenus(content)
            }
            PolyLayer.Screen -> RootMenus {
                FeedbackHosts(owner) { if (provideTheme) ProvidePolyTheme(content = content) else content() }
            }
        }
    }
}

@Composable
private fun RootMenus(content: @Composable () -> Unit) {
    ProvideTextContextMenu { ContextMenuRoot(content) }
}
