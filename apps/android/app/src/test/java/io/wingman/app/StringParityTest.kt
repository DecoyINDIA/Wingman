package io.wingman.app

import org.junit.Assert.*
import org.junit.Test
import org.w3c.dom.Element
import java.io.File
import javax.xml.parsers.DocumentBuilderFactory

class StringParityTest {

    private fun resolveResDir(): File {
        val candidates = listOf(
            File("src/main/res"),
            File("apps/android/app/src/main/res")
        )
        return candidates.firstOrNull { it.isDirectory }
            ?: error("Could not locate Android res directory from " + File(".").absolutePath)
    }

    private fun parseStrings(file: File): Map<String, String> {
        assertTrue("Missing strings file: ${file.absolutePath}", file.isFile)
        val factory = DocumentBuilderFactory.newInstance().apply {
            setFeature("http://apache.org/xml/features/disallow-doctype-decl", true)
        }
        val doc = factory.newDocumentBuilder().parse(file)
        val nodes = doc.getElementsByTagName("string")
        val map = linkedMapOf<String, String>()
        for (i in 0 until nodes.length) {
            val el = nodes.item(i) as Element
            val name = el.getAttribute("name")
            assertFalse("Duplicate string key $name in ${file.name}", map.containsKey(name))
            map[name] = el.textContent
        }
        return map
    }

    private fun placeholders(text: String): List<String> =
        Regex("%\\d+\\$[sd]").findAll(text).map { it.value }.sorted().toList()

    @Test fun englishAndHindiStringsHaveExactKeyAndPlaceholderParity() {
        val res = resolveResDir()
        val en = parseStrings(res.resolve("values/strings.xml"))
        val hi = parseStrings(res.resolve("values-hi/strings.xml"))

        assertTrue("Expected comprehensive string catalog", en.size >= 100)
        assertEquals("Missing keys in values-hi/strings.xml", emptySet<String>(), en.keys - hi.keys)
        assertEquals("Extra keys in values-hi/strings.xml", emptySet<String>(), hi.keys - en.keys)

        en.forEach { (key, enValue) ->
            val hiValue = hi.getValue(key)
            assertTrue("Empty English string for $key", enValue.isNotBlank())
            assertTrue("Empty Hindi string for $key", hiValue.isNotBlank())
            assertEquals(
                "Format placeholders differ for $key",
                placeholders(enValue),
                placeholders(hiValue)
            )
        }
    }
}
