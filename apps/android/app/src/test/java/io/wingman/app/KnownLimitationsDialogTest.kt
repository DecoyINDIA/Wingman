package io.wingman.app

import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/** Every L1 deferral disclosure key must be rendered by KnownLimitationsDialog and exist in EN and HI. */
class KnownLimitationsDialogTest {
    private val keys = listOf(
        "known_limitations_intro",
        "known_limitations_item_ondevice",
        "known_limitations_item_voice",
        "known_limitations_item_spaces",
        "known_limitations_item_encryption",
        "known_limitations_item_tools_proactivity",
        "known_limitations_item_cloud",
        "known_limitations_item_device_testing",
        "known_limitations_item_reminders",
    )

    private fun find(vararg rel: String): File =
        rel.map { File(it) }.firstOrNull { it.isFile } ?: error("Missing file: ${rel.toList()}")

    @Test fun dialogShowsEveryDeferralEntry() {
        val src = find(
            "src/main/java/io/wingman/app/ui/SettingsScreen.kt",
            "apps/android/app/src/main/java/io/wingman/app/ui/SettingsScreen.kt",
        ).readText()
        val start = src.indexOf("fun KnownLimitationsDialog")
        assertTrue("KnownLimitationsDialog not found", start >= 0)
        val rest = src.substring(start + 1)
        val end = Regex("\n(?:@Composable|(?:private |internal )?fun )").find(rest)?.range?.first ?: rest.length
        val body = src.substring(start, start + 1 + end)
        for (key in keys) assertTrue("Dialog must show $key", body.contains("R.string.$key"))
    }

    @Test fun everyEntryHasNonBlankEnglishAndHindiText() {
        for ((dir, name) in listOf("values" to "English", "values-hi" to "Hindi")) {
            val xml = find(
                "src/main/res/$dir/strings.xml",
                "apps/android/app/src/main/res/$dir/strings.xml",
            ).readText()
            for (key in keys) {
                val m = Regex("<string name=\"$key\">([^<]+)</string>").find(xml)
                assertTrue("$name missing or blank $key", m != null && m.groupValues[1].isNotBlank())
            }
        }
    }

    @Test fun restoreShipsAtL1SoTheEncryptionEntryNoLongerDefersIt() {
        for ((dir, term) in listOf("values" to "restoring from an export", "values-hi" to "निर्यात फ़ाइल से डेटा वापस")) {
            val xml = find(
                "src/main/res/$dir/strings.xml",
                "apps/android/app/src/main/res/$dir/strings.xml",
            ).readText()
            val entry = Regex("<string name=\"known_limitations_item_encryption\">([^<]+)</string>").find(xml)!!.groupValues[1]
            assertTrue("$dir encryption entry must not defer restore", !entry.contains(term))
            assertTrue("$dir encryption entry must still name SQLCipher", entry.contains("SQLCipher"))
        }
    }
}
