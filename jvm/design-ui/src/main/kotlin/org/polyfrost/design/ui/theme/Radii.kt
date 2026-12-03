package org.polyfrost.design.ui.theme

import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.themes.concentric as internalConcentric

@ExperimentalDesignUiApi
@Composable
public fun Shape.concentric(inset: Dp): Shape = internalConcentric(inset, 0.dp)

@ExperimentalDesignUiApi
@Composable
public fun Shape.concentric(inset: Dp, minRadius: Dp): Shape = internalConcentric(inset, minRadius)
