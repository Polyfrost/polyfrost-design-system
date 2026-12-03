package org.polyfrost.design.ui.components

import androidx.compose.foundation.ScrollState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.components.fadingEdges as internalFadingEdges

@ExperimentalDesignUiApi
@Composable
public fun Modifier.fadingEdges(scrollState: ScrollState, color: Color): Modifier =
    internalFadingEdges(scrollState, color, 32.dp)

@ExperimentalDesignUiApi
@Composable
public fun Modifier.fadingEdges(scrollState: ScrollState, color: Color, length: Dp): Modifier =
    internalFadingEdges(scrollState, color, length)
