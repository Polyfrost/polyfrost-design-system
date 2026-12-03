package org.polyfrost.design.ui.host

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf
import org.polyfrost.design.ui.InternalDesignUiApi

@InternalDesignUiApi
public object DesignUi {
    @JvmStatic
    @Volatile
    public var host: PolyHost = PolyHost.Default

    @JvmStatic
    public val current: PolyHost
        @Composable @ReadOnlyComposable get() = LocalPolyHost.current ?: host
}

@InternalDesignUiApi
public val LocalPolyHost: ProvidableCompositionLocal<PolyHost?> = staticCompositionLocalOf { null }
