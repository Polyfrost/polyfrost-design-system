@file:OptIn(ExperimentalDesignUiApi::class)

package org.polyfrost.design.ui.internal.components

import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.AnimationSpec
import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.ui.MotionDurationScale
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.a11y.Motion
import org.polyfrost.design.ui.host.DesignUi

public object AnimationsMotionScale : MotionDurationScale {
    @JvmStatic
    public val animations: Boolean
        get() = DesignUi.host.prefs.animationsEnabled

    override val scaleFactor: Float get() = if (DesignUi.host.prefs.animationsEnabled) 1f else 0f
}

public object ReducedMotion {
    @JvmStatic
    public val enabled: Boolean
        get() = Motion.reduced

    public fun <T> spec(spec: AnimationSpec<T>): AnimationSpec<T> = Motion.spec(spec)

    public fun <T> finiteSpec(spec: FiniteAnimationSpec<T>): FiniteAnimationSpec<T> = Motion.finiteSpec(spec)

    public fun enter(enter: EnterTransition): EnterTransition = Motion.enter(enter)

    public fun exit(exit: ExitTransition): ExitTransition = Motion.exit(exit)
}
