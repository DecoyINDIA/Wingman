package io.wingman.app

import io.wingman.app.core.*
import io.wingman.app.security.ProviderConnection
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.yield
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test

/** S19 restore flow at the controller boundary: preview, confirm, cancel, error mapping, cleanup. */
class RestoreControllerTest {
    private class Store : BriefDismissalStore {
        override fun acknowledgedIds(): Set<String> = emptySet()
        override fun markAcknowledged(runId: String) = Unit
    }
    private class Creds : CredentialGateway {
        override suspend fun load(): ProviderConnection? = null
        override suspend fun save(connection: ProviderConnection) = Unit
        override suspend fun disconnect() = Unit
    }
    private class Saved : SavedStateGateway {
        override fun getConversationId(): String? = null
        override fun setConversationId(id: String?) = Unit
        override fun getComposer(): String = ""
        override fun setComposer(text: String) = Unit
    }

    private fun counts(json: String = "{}") = RestoreCounts.from(JSONObject(json))

    private class Gateway : CompanionGateway {
        var language = "en"
        var previewFailure: WingmanException? = null
        var restoreFailure: WingmanException? = null
        var previewDigest = "abc123"
        val calls = mutableListOf<String>()
        var restoredMemories = listOf<Memory>()
        var restoreGate: CompletableDeferred<Unit>? = null

        override suspend fun restorePreview(importPath: String, replaceProfile: Boolean): RestorePreview {
            calls += "preview:$importPath:$replaceProfile"
            previewFailure?.let { throw it }
            return RestorePreview.from(JSONObject("""{
                "digest":"$previewDigest","schema_version":2,"exported_at":5,
                "memories":{"add":3,"skip_tombstoned":1,"skip_expired":2,"skip_existing":4},
                "conversations":{"add":1},"tasks":{"add":2,"skip_unsupported":1},
                "deleted_by_tombstone":2,"past_one_time_paused":1,"companion":"replace","settings":"replace"}"""))
        }
        override suspend fun restore(importPath: String, replaceProfile: Boolean, digest: String): RestoreReport {
            calls += "restore:$importPath:$replaceProfile:$digest"
            restoreGate?.await()
            restoreFailure?.let { throw it }
            return RestoreReport.from(JSONObject("""{"applied_at":9,"memories":{"add":3},"conversations":{"add":1},"tasks":{"add":2}}"""))
        }
        override suspend fun snapshot(): Snapshot {
            calls += "snapshot"
            return Snapshot(CompanionProfile("c1", "Finch", "Calm", "", 1), emptyList(), 0, 0, 0, Settings(timezone = "UTC", language = language))
        }
        override suspend fun saveCompanion(name: String, personality: String, instructions: String, version: Long?) =
            CompanionProfile("c1", name, personality, instructions, 1)
        override suspend fun memories(query: String, offset: Int): List<Memory> { calls += "memories"; return restoredMemories }
        override suspend fun saveMemory(json: JSONObject): Memory = throw UnsupportedOperationException()
        override suspend fun deleteMemory(memory: Memory) = Unit
        override suspend fun export(): String = "{}"
        override suspend fun createConversation(title: String): Conversation = throw UnsupportedOperationException()
        override suspend fun messages(id: String, before: Long): List<ChatMessage> = emptyList()
        override suspend fun tasks(): List<CompanionTask> = emptyList()
        override suspend fun proposeTask(text: String, zone: String): TaskProposal = throw UnsupportedOperationException()
        override suspend fun confirmTask(proposal: TaskProposal): CompanionTask = throw UnsupportedOperationException()
        override suspend fun setTaskState(id: String, state: String): CompanionTask = throw UnsupportedOperationException()
        override suspend fun runDue(now: Long): List<Notice> = emptyList()
        override suspend fun acknowledgeNotice(id: String, outcome: String) = Unit
        override suspend fun syncBriefTask(now: Long): CompanionTask? = null
        override suspend fun latestBrief(): DailyBrief? = null
        override suspend fun activity(): List<ActivityEvent> = emptyList()
        override suspend fun saveSettings(settings: Settings): Settings = settings
        override suspend fun discover(config: String): List<ModelChoice> = emptyList()
        override suspend fun send(config: String, conversationId: String, prompt: String, routeState: String) = SendStart("", "rung0")
        override suspend fun poll(handle: String): StreamBatch = StreamBatch(emptyList(), true)
        override suspend fun cancel(handle: String) = Unit
    }

    private class Rig(val gateway: Gateway, val controller: WingmanController, val deleted: MutableList<String>, val reconciles: IntArray)

    private fun rig(scope: CoroutineScope, gateway: Gateway = Gateway()): Rig {
        val deleted = mutableListOf<String>()
        val reconciles = intArrayOf(0)
        val controller = WingmanController(
            gateway = gateway, briefStore = Store(), credentials = Creds(), savedState = Saved(), scope = scope,
            reconcileReminders = { reconciles[0]++ }, clock = { 1_796_700_000L },
            deleteTempFile = { deleted += it }, autoRefresh = false
        )
        return Rig(gateway, controller, deleted, reconciles)
    }

    @Test fun previewHoldsCountsDigestAndTempPathWithoutTouchingData() = runBlocking<Unit> {
        val r = rig(CoroutineScope(coroutineContext))
        r.controller.previewRestore { "/cache/wingman-restore-1.json" }?.join()
        val pending = r.controller.ui.value.pendingRestore!!
        assertEquals("abc123", pending.preview.digest)
        assertEquals("/cache/wingman-restore-1.json", pending.path)
        val s = pending.preview.counts.summary
        assertEquals(3L, s.addedMemories); assertEquals(1L, s.addedConversations); assertEquals(2L, s.addedReminders)
        assertEquals(4L, s.alreadyPresent); assertEquals(1L, s.skippedDeleted); assertEquals(2L, s.skippedExpired)
        assertEquals(1L, s.pastOneTimePaused); assertEquals(2L, s.removedByDeletion); assertEquals(1L, s.unsupported)
        assertTrue(r.gateway.calls.none { it.startsWith("restore:") })
        assertTrue("temp file must survive until the user decides", r.deleted.isEmpty())
        assertEquals(0, r.reconciles[0])
    }

    @Test fun confirmPassesPreviewDigestReconcilesReloadsDeletesTempAndNotifies() = runBlocking<Unit> {
        val r = rig(CoroutineScope(coroutineContext))
        r.controller.previewRestore { "/cache/a.json" }?.join()
        r.controller.confirmRestore(replaceProfile = false)?.join()
        assertTrue(r.gateway.calls.contains("restore:/cache/a.json:false:abc123"))
        assertTrue("reminders must be reconciled after restore", r.reconciles[0] >= 1)
        assertTrue("state must be reloaded", r.gateway.calls.contains("snapshot"))
        assertEquals(listOf("/cache/a.json"), r.deleted)
        assertNull(r.controller.ui.value.pendingRestore)
        assertNull(r.controller.ui.value.error)
        assertEquals("Restore complete: added 3 memories, 1 conversations and 2 reminders.", r.controller.ui.value.notice)
    }

    @Test fun confirmHonoursProfileCheckboxTrue() = runBlocking<Unit> {
        val r = rig(CoroutineScope(coroutineContext))
        r.controller.previewRestore { "/cache/a.json" }?.join()
        r.controller.confirmRestore(replaceProfile = true)?.join()
        assertTrue(r.gateway.calls.contains("restore:/cache/a.json:true:abc123"))
    }

    @Test fun noticeIsHindiWhenAppLanguageIsHindi() = runBlocking<Unit> {
        val gw = Gateway().apply { language = "hi" }
        val r = rig(CoroutineScope(coroutineContext), gw)
        r.controller.refreshNow()
        r.controller.previewRestore { "/cache/a.json" }?.join()
        r.controller.confirmRestore(true)?.join()
        assertTrue(r.controller.ui.value.notice!!.startsWith("डेटा वापस लाया गया"))
    }

    @Test fun cancelDeletesTempFileAndNeverCallsRestore() = runBlocking<Unit> {
        val r = rig(CoroutineScope(coroutineContext))
        r.controller.previewRestore { "/cache/a.json" }?.join()
        r.controller.cancelRestore()
        assertEquals(listOf("/cache/a.json"), r.deleted)
        assertNull(r.controller.ui.value.pendingRestore)
        assertTrue(r.gateway.calls.none { it.startsWith("restore:") })
        r.controller.cancelRestore()
        assertEquals("cancel is idempotent", 1, r.deleted.size)
    }

    @Test fun confirmWithNothingPendingDoesNothing() = runBlocking<Unit> {
        val r = rig(CoroutineScope(coroutineContext))
        r.controller.confirmRestore(true)?.join()
        assertTrue(r.gateway.calls.isEmpty())
    }

    @Test fun choosingASecondFileDiscardsTheFirstTempFile() = runBlocking<Unit> {
        val r = rig(CoroutineScope(coroutineContext))
        r.controller.previewRestore { "/cache/one.json" }?.join()
        r.controller.previewRestore { "/cache/two.json" }?.join()
        assertEquals(listOf("/cache/one.json"), r.deleted)
        assertEquals("/cache/two.json", r.controller.ui.value.pendingRestore!!.path)
    }

    private fun failingPreview(code: String): Pair<String?, List<String>> = runBlocking<Unit> {
        val gw = Gateway().apply { previewFailure = WingmanException(code, "engine said no") }
        val r = rig(CoroutineScope(coroutineContext), gw)
        r.controller.previewRestore { "/cache/bad.json" }?.join()
        assertNull(r.controller.ui.value.pendingRestore)
        r.controller.ui.value.error to r.deleted.toList()
    }

    @Test fun previewErrorsMapToPlainMessagesAndDeleteTemp() {
        val expected = mapOf(
            "newer_schema" to "newer version of Wingman",
            "invalid_input" to "doesn’t look like a Wingman export",
            "data_error" to "doesn’t look like a Wingman export",
            "resource_limit" to "too large",
            "permission_denied" to "doesn’t look like a Wingman export",
            "conflict" to "changed after you previewed"
        )
        for ((code, fragment) in expected) {
            val (error, deleted) = failingPreview(code)
            assertTrue("$code -> $error", error!!.contains(fragment))
            assertTrue(error.contains("Nothing was changed"))
            assertEquals("temp file deleted for $code", listOf("/cache/bad.json"), deleted)
        }
    }

    @Test fun copyFailureIsMappedAndRestoreIsNeverCalled() = runBlocking<Unit> {
        val r = rig(CoroutineScope(coroutineContext))
        r.controller.previewRestore { throw WingmanException("resource_limit", "The file is too large.") }?.join()
        assertTrue(r.controller.ui.value.error!!.contains("too large"))
        assertNull(r.controller.ui.value.pendingRestore)
        assertTrue(r.gateway.calls.isEmpty())
    }

    @Test fun restoreFailureMapsErrorDeletesTempAndClearsPending() = runBlocking<Unit> {
        val gw = Gateway().apply { restoreFailure = WingmanException("conflict", "digest mismatch") }
        val r = rig(CoroutineScope(coroutineContext), gw)
        r.controller.previewRestore { "/cache/a.json" }?.join()
        r.controller.confirmRestore(true)?.join()
        assertTrue(r.controller.ui.value.error!!.contains("changed after you previewed"))
        assertEquals(listOf("/cache/a.json"), r.deleted)
        assertNull(r.controller.ui.value.pendingRestore)
        assertNull(r.controller.ui.value.notice)
        assertEquals("no reconcile when nothing was restored", 0, r.reconciles[0])
    }

    @Test fun errorMessagesAreHindiWhenAppLanguageIsHindi() = runBlocking<Unit> {
        val gw = Gateway().apply { language = "hi"; previewFailure = WingmanException("newer_schema", "x") }
        val r = rig(CoroutineScope(coroutineContext), gw)
        r.controller.refreshNow()
        r.controller.previewRestore { "/cache/a.json" }?.join()
        assertTrue(r.controller.ui.value.error!!.contains("नए संस्करण"))
    }

    @Test fun unknownEngineErrorsPassThroughWithTempDeleted() = runBlocking<Unit> {
        val gw = Gateway().apply { previewFailure = WingmanException("storage_error", "Disk is full.") }
        val r = rig(CoroutineScope(coroutineContext), gw)
        r.controller.previewRestore { "/cache/a.json" }?.join()
        assertEquals("Disk is full.", r.controller.ui.value.error)
        assertEquals(listOf("/cache/a.json"), r.deleted)
    }

    @Test fun replacementsAreReportedSeparatelyAndNeverCountedAsAdditions() {
        val c = counts("""{"memories":{"add":2,"replace":3,"skip_existing":1}}""")
        assertEquals(2L, c.summary.addedMemories)
        assertEquals(3L, c.summary.replacedMemories)
    }

    @Test fun cancelIsIgnoredWhileRestoreRunsAndTempFileSurvivesUntilItFinishes() = runBlocking<Unit> {
        val gate = CompletableDeferred<Unit>()
        val r = rig(CoroutineScope(coroutineContext), Gateway().apply { restoreGate = gate })
        r.controller.previewRestore { "/cache/a.json" }?.join()
        val job = r.controller.confirmRestore(false)
        yield()
        assertTrue(r.controller.ui.value.busy)
        r.controller.cancelRestore()
        assertNotNull("dialog state must survive a dismiss while busy", r.controller.ui.value.pendingRestore)
        assertTrue(r.deleted.isEmpty())
        gate.complete(Unit)
        job?.join()
        assertEquals(listOf("/cache/a.json"), r.deleted)
        assertNull(r.controller.ui.value.error)
    }

    @Test fun pickingAFileWhileBusyReportsInsteadOfDroppingItSilently() = runBlocking<Unit> {
        val gate = CompletableDeferred<Unit>()
        val r = rig(CoroutineScope(coroutineContext), Gateway().apply { restoreGate = gate })
        r.controller.previewRestore { "/cache/a.json" }?.join()
        val job = r.controller.confirmRestore(false)
        yield()
        assertNull(r.controller.previewRestore { "/cache/b.json" })
        assertTrue(r.controller.ui.value.error!!.contains("busy"))
        gate.complete(Unit)
        job?.join()
    }

    @Test fun releasingPendingRestoreDeletesTheTempCopy() = runBlocking<Unit> {
        val r = rig(CoroutineScope(coroutineContext))
        r.controller.previewRestore { "/cache/a.json" }?.join()
        r.controller.releasePendingRestore()
        assertEquals(listOf("/cache/a.json"), r.deleted)
        assertNull(r.controller.ui.value.pendingRestore)
    }
}
