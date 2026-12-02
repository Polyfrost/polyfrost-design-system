package org.polyfrost.design.tokens

public enum class Scheme { Dark, Light }

public enum class Style { Flat, Glass, Pixel }

public enum class Contrast { Normal, High }

public class CubicBezier(
    public val x1: Float,
    public val y1: Float,
    public val x2: Float,
    public val y2: Float,
)

public class ShadowLayer(
    public val offsetX: Float,
    public val offsetY: Float,
    public val blur: Float,
    public val spread: Float,
    public val color: Int,
)

public class TypeRole(
    public val fontSize: Float,
    public val lineHeight: Float,
    public val fontWeight: Int,
)

public class ControlMetrics(
    public val height: Float,
    public val paddingX: Float,
    public val iconSize: Float,
)
