package org.polyfrost.design.ui.internal.themes

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import org.polyfrost.design.ui.host.DesignUi

public object GlassTint {
    @JvmField public val CLEAR: Int = 0
    @JvmField public val STAINED: Int = 1
    @JvmField public val BIOME: Int = 2

    @JvmStatic
    public var mode: Int by mutableIntStateOf(CLEAR)
}

public object ReduceTransparency {
    @JvmStatic
    public var enabled: Boolean by mutableStateOf(false)
}

public class PaletteAccentOption(public val name: String, public val color: Color)

public class PaletteInfo(
    public val group: String,
    public val label: String,
    public val accents: List<PaletteAccentOption>,
    public val defaultAccent: Int,
)

public object PaletteAccent {
    @JvmField public val PLAYER: Int = -1
    @JvmField public val RECOMMENDED: Int = -2

    private val choices = mutableStateMapOf<String, Int>()

    public fun choice(group: String): Int = choices[group] ?: RECOMMENDED

    public fun set(group: String, value: Int) {
        if (value == RECOMMENDED) choices.remove(group) else choices[group] = value
    }

    @JvmStatic
    public fun encode(): String = choices.entries.joinToString(",") { "${it.key}=${it.value}" }

    @JvmStatic
    public fun load(encoded: String) {
        if (encoded == encode()) return
        val parsed = HashMap<String, Int>()
        encoded.split(',').forEach { entry ->
            val group = entry.substringBefore('=', "")
            val value = entry.substringAfter('=', "").toIntOrNull()
            if (group.isNotEmpty() && value != null) parsed[group] = value
        }
        choices.keys.retainAll(parsed.keys)
        parsed.forEach { (group, value) -> if (choices[group] != value) choices[group] = value }
        val host = DesignUi.host
        host.activeTheme?.let(host::themeShown)
    }

    public fun resolve(info: PaletteInfo): Color? = when (val choice = choice(info.group)) {
        PLAYER -> null
        RECOMMENDED -> info.accents.getOrNull(info.defaultAccent)?.color
        else -> info.accents.getOrNull(choice)?.color ?: info.accents.getOrNull(info.defaultAccent)?.color
    }
}

private val palettes = mutableStateMapOf<String, PaletteInfo>()

public val UITheme.palette: PaletteInfo? get() = palettes[previewImage]

public fun UITheme.withPalette(info: PaletteInfo): UITheme =
    also { palettes[previewImage] = info }

public fun clearPalette(id: String) {
    palettes.remove(id)
}
