package org.polyfrost.design.ui.theme

import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Test
import org.polyfrost.design.ui.internal.fonts.FontFileReader
import java.nio.ByteBuffer

class FontFileReaderTest {
    private fun fontWithMacName(name: ByteArray): ByteArray {
        val nameTable = ByteBuffer.allocate(18 + name.size)
            .putShort(0).putShort(1).putShort(18)
            .putShort(1).putShort(0).putShort(0).putShort(1).putShort(name.size.toShort()).putShort(0)
            .put(name)
            .array()
        return ByteBuffer.allocate(28 + nameTable.size)
            .putInt(0x00010000).putShort(1).putShort(0).putShort(0).putShort(0)
            .put("name".toByteArray(Charsets.ISO_8859_1)).putInt(0).putInt(28).putInt(nameTable.size)
            .put(nameTable)
            .array()
    }

    @Test
    fun macPlatformNamesAreDecodedAsMacRoman() {
        val bytes = fontWithMacName(byteArrayOf('C'.code.toByte(), 'a'.code.toByte(), 'f'.code.toByte(), 0x8E.toByte()))

        val info = FontFileReader.parse { offset, length ->
            if (offset + length > bytes.size) null else bytes.copyOfRange(offset.toInt(), offset.toInt() + length)
        }

        assertEquals("Caf\u00E9", info?.family)
    }
}
