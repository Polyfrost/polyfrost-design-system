package org.polyfrost.design.ui.theme

import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.Density
import org.polyfrost.design.ui.ExperimentalDesignUiApi
import org.polyfrost.design.ui.internal.fonts.FontLibrary
import org.polyfrost.design.ui.internal.fonts.FontSizing
import org.polyfrost.design.ui.internal.fonts.FontTheming
import java.nio.file.Path

@ExperimentalDesignUiApi
public class FontLoader internal constructor(
    public val fontsFolder: Path?,
    public val systemFolders: List<Path>,
    private val library: FontLibrary,
) {
    public constructor(fontsFolder: Path?, systemFolders: List<Path> = emptyList()) : this(fontsFolder, systemFolders, FontLibrary())

    public fun load(
        theme: Map<FontSlot, FontSlotSpec>,
        overrides: Map<FontSlot, FontSlotSpec> = emptyMap(),
        themeFolder: Path? = null,
    ): LoadedFonts = try {
        library.load(theme, overrides, themeFolder, fontsFolder, systemFolders)
    } catch (_: RuntimeException) {
        LoadedFonts.None
    }

    public fun families(includeSystem: Boolean = false): List<FontFamilyInfo> = try {
        library.families(listOfNotNull(fontsFolder) + if (includeSystem) systemFolders else emptyList())
    } catch (_: RuntimeException) {
        emptyList()
    }

    public fun register(face: FontFace): Boolean = try {
        library.register(face)
    } catch (_: RuntimeException) {
        false
    }

    public fun install(file: Path): FontInstall = try {
        library.install(file, fontsFolder)
    } catch (_: RuntimeException) {
        FontInstall.Failed(FontProblemReason.Unreadable, FontProblemReason.Unreadable.message(file.fileName?.toString() ?: file.toString(), null))
    }
}

@ExperimentalDesignUiApi
public fun TextStyle.fontSized(density: Density): TextStyle = FontSizing.apply(this, density)

@ExperimentalDesignUiApi
public sealed class FontInstall {
    @ExperimentalDesignUiApi
    public class Installed internal constructor(
        public val file: Path,
        public val family: String,
    ) : FontInstall()

    @ExperimentalDesignUiApi
    public class Failed internal constructor(
        public val reason: FontProblemReason,
        public val message: String,
    ) : FontInstall()
}

@ExperimentalDesignUiApi
public class LoadedFonts internal constructor(
    public val slots: Map<FontSlot, LoadedFont>,
    public val problems: List<FontProblem>,
) {
    public fun family(slot: FontSlot): FontFamily? = slots[slot]?.family

    public fun applyTo(theme: PolyThemeData): PolyThemeData = FontTheming.apply(theme, this)

    @ExperimentalDesignUiApi
    public companion object {
        @JvmField
        public val None: LoadedFonts = LoadedFonts(emptyMap(), emptyList())
    }
}

@ExperimentalDesignUiApi
public enum class FontSource {
    ThemeFolder,

    FontsFolder,

    SystemFonts,

    Bundled,
}

@ExperimentalDesignUiApi
public class LoadedFont internal constructor(
    public val slot: FontSlot,
    public val family: FontFamily,
    public val familyName: String,
    public val source: FontSource,
    public val isFallback: Boolean,
    public val isOverride: Boolean,
    public val faces: List<FontFace>,
    public val sizeAdjust: Float,
    public val pixelSize: Float?,
)

@ExperimentalDesignUiApi
public class FontFace internal constructor(
    public val file: Path,
    public val family: String,
    public val weight: Int,
    public val italic: Boolean,
    public val weights: IntRange?,
    public val key: String,
)

@ExperimentalDesignUiApi
public class FontFamilyInfo internal constructor(
    public val name: String,
    public val faces: List<FontFace>,
)

@ExperimentalDesignUiApi
public enum class FontProblemReason {
    UnsupportedType,

    Missing,

    OutsideFolder,

    TooLarge,

    Unreadable,

    FamilyNotFound,

    CannotSave,
}

@ExperimentalDesignUiApi
internal fun FontProblemReason.message(file: String?, family: String?): String = when (this) {
    FontProblemReason.UnsupportedType -> "$file isn't a TTF, OTF or TTC font."
    FontProblemReason.Missing -> "Can't find $file."
    FontProblemReason.OutsideFolder -> "$file points outside its folder."
    FontProblemReason.TooLarge -> "$file is over 10 MB."
    FontProblemReason.Unreadable -> "$file isn't a working font."
    FontProblemReason.FamilyNotFound -> "Can't find the font $family."
    FontProblemReason.CannotSave -> if (file == null) "There's no fonts folder." else "Can't save $file to the fonts folder."
}

@ExperimentalDesignUiApi
public class FontProblem internal constructor(
    public val slot: FontSlot,
    public val reason: FontProblemReason,
    public val family: String?,
    public val file: String?,
) {
    public val message: String
        get() = reason.message(file, family)

    override fun toString(): String = "${slot.id}: $message"
}
