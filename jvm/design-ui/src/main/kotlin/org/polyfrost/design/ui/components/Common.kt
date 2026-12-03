@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.components

import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import org.polyfrost.design.ui.ExperimentalDesignUiApi

@ExperimentalDesignUiApi
@Composable
public fun rememberInteractionSource(): MutableInteractionSource = remember { MutableInteractionSource() }
