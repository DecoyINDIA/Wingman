package io.wingman.app.core

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.json.JSONObject
import org.junit.After
import org.junit.Assert.*
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import java.util.UUID

/**
 * S19 round trip on a real device/emulator: write data into one database, export it exactly as the
 * app's export action does, then restore the file into a brand-new database through the packaged
 * Rust library and the Kotlin parsers. Runs in CI only (needs the native .so).
 */
@RunWith(AndroidJUnit4::class)
class NativeRestoreTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val created = mutableListOf<File>()
    private fun dbPath(): String =
        context.noBackupFilesDir.resolve("restore-" + UUID.randomUUID() + ".sqlite3").also { created += it }.absolutePath
    private fun tempFile(contents: String): File =
        context.cacheDir.resolve("wingman-restore-" + UUID.randomUUID() + ".json").also {
            it.writeText(contents, Charsets.UTF_8); created += it
        }

    @After fun cleanUp() {
        created.forEach { f -> f.delete(); File(f.path + "-wal").delete(); File(f.path + "-shm").delete() }
    }

    private fun seed(path: String): String {
        Envelope.value(NativeCore.nativeSaveCompanion(path, """{"name":"Finch","personality":"Calm","instructions":"Be clear."}"""))
        for (text in listOf("I prefer quiet mornings", "My sister is called Meera")) {
            Envelope.obj(NativeCore.nativeSaveMemory(path, JSONObject()
                .put("kind", "semantic").put("content", text).put("source", "user")
                .put("confidence", 1.0).put("confirmed", true).put("sensitive", false)
                .put("pinned", false).put("archived", false).toString()))
        }
        Envelope.obj(NativeCore.nativeCreateConversation(path, "Planning"))
        val proposal = Envelope.obj(NativeCore.nativeProposeTask(path, "Remind me in 30 minutes to stretch", "UTC"))
        Envelope.value(NativeCore.nativeSaveTask(path, proposal.toString()))
        return Envelope.obj(NativeCore.nativeExport(path)).toString(2)
    }

    @Test fun exportThenRestoreIntoFreshDatabaseBringsDataBack() {
        val export = tempFile(seed(dbPath()))
        val fresh = dbPath()

        val preview = RestorePreview.from(Envelope.obj(NativeCore.nativeRestorePreview(fresh, export.absolutePath, true)))
        assertEquals(2L, preview.counts.memories.add)
        assertEquals(1L, preview.counts.conversations.add)
        assertEquals(1L, preview.counts.tasks.add)
        assertEquals("preview must not write", 0, Envelope.obj(NativeCore.nativeSnapshot(fresh)).getInt("memory_count"))

        val report = RestoreReport.from(
            Envelope.obj(NativeCore.nativeRestore(fresh, export.absolutePath, true, preview.digest))
        )
        assertEquals(2L, report.counts.memories.add)

        val snapshot = Snapshot.from(Envelope.obj(NativeCore.nativeSnapshot(fresh)))
        assertEquals(2, snapshot.memoryCount)
        assertEquals("Finch", snapshot.companion?.name)
        assertEquals(1, snapshot.conversations.size)
        val memories = Envelope.array(NativeCore.nativeMemories(fresh, "", 50, 0)).records(Memory::from)
        assertEquals(setOf("I prefer quiet mornings", "My sister is called Meera"), memories.map { it.content }.toSet())
        val tasks = Envelope.array(NativeCore.nativeTasks(fresh)).records(CompanionTask::from)
        assertEquals(1, tasks.size)
        assertTrue(tasks.single().title.contains("stretch", ignoreCase = true))
    }

    @Test fun restoringTheSameFileTwiceChangesNothingTheSecondTime() {
        val export = tempFile(seed(dbPath()))
        val fresh = dbPath()
        val digest = RestorePreview.from(Envelope.obj(NativeCore.nativeRestorePreview(fresh, export.absolutePath, true))).digest
        Envelope.value(NativeCore.nativeRestore(fresh, export.absolutePath, true, digest))
        val again = RestorePreview.from(Envelope.obj(NativeCore.nativeRestorePreview(fresh, export.absolutePath, true)))
        assertEquals(0L, again.counts.memories.add)
        assertEquals(0L, again.counts.tasks.add)
        Envelope.value(NativeCore.nativeRestore(fresh, export.absolutePath, true, again.digest))
        assertEquals(2, Envelope.obj(NativeCore.nativeSnapshot(fresh)).getInt("memory_count"))
    }

    @Test fun staleDigestAndNonExportFilesAreRejectedWithoutChangingData() {
        val export = tempFile(seed(dbPath()))
        val fresh = dbPath()
        val conflict = assertThrows(WingmanException::class.java) {
            Envelope.value(NativeCore.nativeRestore(fresh, export.absolutePath, true, "00"))
        }
        assertEquals("conflict", conflict.code)
        val junk = tempFile("""{"hello":"world"}""")
        val bad = assertThrows(WingmanException::class.java) {
            Envelope.value(NativeCore.nativeRestorePreview(fresh, junk.absolutePath, true))
        }
        assertTrue(bad.code == "invalid_input" || bad.code == "data_error")
        assertEquals(0, Envelope.obj(NativeCore.nativeSnapshot(fresh)).getInt("memory_count"))
    }
}
