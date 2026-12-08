package io.wingman.app

import io.wingman.app.core.*
import io.wingman.app.security.ProviderConnection
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.runBlocking
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test

class WingmanBriefControllerTest {

    private class FakeBriefStore : BriefDismissalStore {
        private val ids = linkedSetOf<String>()
        override fun acknowledgedIds(): Set<String> = ids.toSet()
        override fun markAcknowledged(runId: String) { ids.add(runId) }
    }

    private class FakeCredentials : CredentialGateway {
        override suspend fun load(): ProviderConnection? = null
        override suspend fun save(connection: ProviderConnection) = Unit
        override suspend fun disconnect() = Unit
    }

    private class FakeSavedState : SavedStateGateway {
        private var convId: String? = null
        private var draft: String = ""
        override fun getConversationId(): String? = convId
        override fun setConversationId(id: String?) { convId = id }
        override fun getComposer(): String = draft
        override fun setComposer(text: String) { draft = text }
    }

    private class FakeGateway : CompanionGateway {
        var settings = Settings(timezone = "Asia/Kolkata")
        var briefTask: CompanionTask? = null
        var tasksList: MutableList<CompanionTask> = mutableListOf()
        var currentBrief: DailyBrief? = null
        var dueNotices: List<Notice> = emptyList()
        val calls = mutableListOf<String>()
        val ackedNotices = mutableListOf<Pair<String, String>>()
        var failOnSync: WingmanException? = null

        override suspend fun snapshot(): Snapshot = Snapshot(
            companion = CompanionProfile("c1", "Finch", "Calm", "", 1),
            conversations = emptyList(),
            memoryCount = 0,
            activeTaskCount = tasksList.count { it.state !in setOf("completed", "failed", "cancelled") },
            pendingNotificationCount = 0,
            settings = settings
        )

        override suspend fun saveCompanion(name: String, personality: String, instructions: String, version: Long?) =
            CompanionProfile("c1", name, personality, instructions, 1)

        override suspend fun memories(query: String, offset: Int): List<Memory> = emptyList()
        override suspend fun saveMemory(json: JSONObject): Memory = throw UnsupportedOperationException()
        override suspend fun deleteMemory(memory: Memory) = Unit
        override suspend fun export(): String = "{}"
        override suspend fun createConversation(title: String): Conversation = Conversation("conv1", title, 100)
        override suspend fun messages(id: String, before: Long): List<ChatMessage> = emptyList()
        override suspend fun tasks(): List<CompanionTask> = tasksList.toList()
        override suspend fun proposeTask(text: String, zone: String): TaskProposal = throw UnsupportedOperationException()
        override suspend fun confirmTask(proposal: TaskProposal): CompanionTask = throw UnsupportedOperationException()
        override suspend fun setTaskState(id: String, state: String): CompanionTask = throw UnsupportedOperationException()

        override suspend fun runDue(now: Long): List<Notice> {
            calls += "runDue:$now"
            return dueNotices
        }

        override suspend fun acknowledgeNotice(id: String, outcome: String) {
            calls += "ackNotice:$id:$outcome"
            ackedNotices += id to outcome
        }

        override suspend fun syncBriefTask(now: Long): CompanionTask? {
            calls += "syncBrief:$now"
            failOnSync?.let { throw it }
            return if (settings.briefEnabled) {
                val task = CompanionTask(
                    id = "brief-task-1",
                    title = "Daily brief",
                    instructions = "Compose deterministic daily brief",
                    state = "scheduled",
                    timezone = settings.timezone,
                    nextRunAt = now + 3600,
                    lastResult = null,
                    recurring = true,
                    action = "brief"
                )
                briefTask = task
                tasksList.removeAll { it.id == task.id }
                tasksList += task
                task
            } else {
                briefTask = null
                tasksList.removeAll { it.action == "brief" }
                null
            }
        }

        override suspend fun latestBrief(): DailyBrief? {
            calls += "latestBrief"
            return currentBrief
        }

        override suspend fun activity(): List<ActivityEvent> = emptyList()

        override suspend fun saveSettings(settings: Settings): Settings {
            calls += "saveSettings"
            this.settings = settings
            return settings
        }

        override suspend fun discover(config: String): List<ModelChoice> = emptyList()
        override suspend fun send(config: String, conversationId: String, prompt: String, routeState: String) = SendStart("", "rung0")
        override suspend fun poll(handle: String): StreamBatch = StreamBatch(emptyList(), true)
        override suspend fun cancel(handle: String) = Unit
    }

    private fun controller(
        gateway: FakeGateway,
        briefStore: FakeBriefStore = FakeBriefStore(),
        scope: CoroutineScope,
        clock: () -> Long = { 1_796_695_200L },
        reconcile: suspend () -> Unit = {},
        showNotice: (Notice, String) -> String = { _, _ -> "posted" }
    ) = WingmanController(
        gateway = gateway,
        briefStore = briefStore,
        credentials = FakeCredentials(),
        savedState = FakeSavedState(),
        scope = scope,
        reconcileReminders = reconcile,
        showNotification = showNotice,
        defaultZoneId = { "Asia/Kolkata" },
        clock = clock,
        autoRefresh = false
    )

    @Test fun refreshSyncsBriefTaskAndExposesUnacknowledgedBrief() = runBlocking {
        val gateway = FakeGateway().apply {
            currentBrief = DailyBrief(
                runId = "run-1",
                taskId = "brief-task-1",
                completedAt = 1_796_697_000L,
                title = "Daily brief",
                body = "Today's reminders:\n- Call Mummy (09:00)"
            )
        }
        var reconciled = 0
        val ctrl = controller(gateway, scope = this, reconcile = { reconciled += 1 })

        ctrl.refreshNow()

        assertTrue(gateway.calls.first() == "syncBrief:1796695200")
        assertEquals(1, reconciled)
        assertEquals("run-1", ctrl.ui.value.activeBrief?.runId)
        assertEquals("Daily brief", ctrl.ui.value.activeBrief?.title)
        assertFalse(ctrl.ui.value.loading)
    }

    @Test fun updateSettingsSyncsBriefTaskAndReloadsSchedule() = runBlocking {
        val gateway = FakeGateway()
        var reconciled = 0
        val ctrl = controller(gateway, scope = this, reconcile = { reconciled += 1 })
        ctrl.refreshNow()
        gateway.calls.clear()

        val updated = Settings(
            timezone = "Asia/Kolkata",
            briefEnabled = true,
            briefTimeMinutes = 7 * 60 + 45,
            language = "hinglish",
            shareSensitive = true
        )
        ctrl.updateSettingsNow(updated)

        assertEquals(listOf("saveSettings", "syncBrief:1796695200", "latestBrief"), gateway.calls)
        assertFalse(gateway.settings.shareSensitive)
        assertTrue(gateway.settings.briefEnabled)
        assertEquals(465, gateway.settings.briefTimeMinutes)
        assertEquals("hinglish", gateway.settings.language)
        assertEquals(2, reconciled)
        assertEquals(1, ctrl.ui.value.tasks.count { it.action == "brief" })
        assertEquals(0, ctrl.ui.value.activeReminderCount)

        gateway.tasksList += CompanionTask(
            id = "rem-1",
            title = "Call Mummy",
            instructions = "Call Mummy",
            state = "scheduled",
            timezone = "Asia/Kolkata",
            nextRunAt = 1_796_698_000L,
            lastResult = null,
            recurring = false,
            action = "reminder"
        )
        ctrl.refreshNow()
        assertEquals(1, ctrl.ui.value.activeReminderCount)
    }

    @Test fun acknowledgeBriefHidesCardAcrossRefreshUntilNewRunArrives() = runBlocking {
        val gateway = FakeGateway().apply {
            currentBrief = DailyBrief("run-1", "brief-task-1", 1000L, "Daily brief", "Call Mummy")
        }
        val store = FakeBriefStore()
        val ctrl = controller(gateway, briefStore = store, scope = this)

        ctrl.refreshNow()
        assertNotNull(ctrl.ui.value.activeBrief)

        ctrl.acknowledgeBrief("run-1")
        assertNull(ctrl.ui.value.activeBrief)

        // Reloading the same completed brief run must stay dismissed.
        ctrl.refreshNow()
        assertNull(ctrl.ui.value.activeBrief)

        // A new day's brief run with a new runId becomes active again.
        gateway.currentBrief = DailyBrief("run-2", "brief-task-1", 90_000L, "Daily brief", "Pay rent")
        ctrl.refreshNow()
        assertEquals("run-2", ctrl.ui.value.activeBrief?.runId)
    }

    @Test fun checkDueSyncsBriefRoutesNotificationToCompanionAndRefreshesLatestBrief() = runBlocking {
        val gateway = FakeGateway().apply {
            settings = Settings(timezone = "Asia/Kolkata", briefEnabled = true, proactiveEnabled = true)
            dueNotices = listOf(
                Notice(
                    id = "run-99",
                    title = "Aaj ka daily brief",
                    body = "Aaj ke reminders:\n- Call Mummy (09:00)",
                    eligible = true,
                    reason = "eligible",
                    taskId = "brief-task-1"
                )
            )
            currentBrief = DailyBrief(
                runId = "run-99",
                taskId = "brief-task-1",
                completedAt = 1_796_697_000L,
                title = "Aaj ka daily brief",
                body = "Aaj ke reminders:\n- Call Mummy (09:00)"
            )
        }
        var openedScreen: String? = null
        val ctrl = controller(
            gateway = gateway,
            scope = this,
            showNotice = { _, screen -> openedScreen = screen; "posted" }
        )

        ctrl.checkDueNow()

        assertEquals("Companion", openedScreen)
        assertEquals(listOf("run-99" to "posted"), gateway.ackedNotices)
        assertEquals("run-99", ctrl.ui.value.activeBrief?.runId)
        assertTrue(gateway.calls.indexOf("syncBrief:1796695200") < gateway.calls.indexOf("runDue:1796695200"))
    }

    @Test fun actionReportsSafeErrorWhenSyncFails() = runBlocking {
        val gateway = FakeGateway().apply {
            failOnSync = WingmanException("storage_error", "Storage could not complete the operation.")
        }
        val ctrl = controller(gateway, scope = this)

        ctrl.action { ctrl.refreshNow() }?.join()
        assertEquals("Storage could not complete the operation.", ctrl.ui.value.error)
        assertFalse(ctrl.ui.value.busy)
    }
}
