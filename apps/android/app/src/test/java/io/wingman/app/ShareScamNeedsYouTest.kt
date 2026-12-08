package io.wingman.app

import io.wingman.app.core.*
import io.wingman.app.security.ProviderConnection
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.runBlocking
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test

class ShareScamNeedsYouTest {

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
        var settings = Settings(timezone = "Asia/Kolkata", language = "en")
        var failSaveMemory: WingmanException? = null
        var failConfirmTask: WingmanException? = null
        val savedMemories = mutableListOf<Memory>()
        val tasksList = mutableListOf<CompanionTask>()
        val needsYouList = mutableListOf<NeedsYouItem>()
        val acceptedIds = mutableListOf<String>()
        val reopenedCalls = mutableListOf<Pair<String, String>>()
        val scamCheckCalls = mutableListOf<Pair<String, String>>()

        override suspend fun snapshot(): Snapshot = Snapshot(
            companion = CompanionProfile("c1", "Finch", "Calm", "", 1),
            conversations = emptyList(),
            memoryCount = savedMemories.size,
            activeTaskCount = tasksList.count { it.state !in setOf("completed", "failed", "cancelled") },
            pendingNotificationCount = 0,
            settings = settings
        )

        override suspend fun saveCompanion(name: String, personality: String, instructions: String, version: Long?) =
            CompanionProfile("c1", name, personality, instructions, 1)

        override suspend fun memories(query: String, offset: Int): List<Memory> = savedMemories.toList()

        override suspend fun saveMemory(json: JSONObject): Memory {
            failSaveMemory?.let { throw it }
            val m = Memory(
                id = "mem-${savedMemories.size + 1}",
                kind = json.getString("kind"),
                content = json.getString("content"),
                source = json.getString("source"),
                sensitive = json.getBoolean("sensitive"),
                pinned = json.getBoolean("pinned"),
                confirmed = json.getBoolean("confirmed"),
                confidence = json.getDouble("confidence"),
                version = 1,
                updatedAt = 1_796_700_000L
            )
            savedMemories += m
            return m
        }

        override suspend fun deleteMemory(memory: Memory) = Unit
        override suspend fun export(): String = "{}"
        override suspend fun createConversation(title: String): Conversation = Conversation("conv1", title, 100)
        override suspend fun messages(id: String, before: Long): List<ChatMessage> = emptyList()
        override suspend fun tasks(): List<CompanionTask> = tasksList.toList()

        override suspend fun proposeTask(text: String, zone: String): TaskProposal {
            if (!text.contains("tomorrow", ignoreCase = true) && !text.contains("minute", ignoreCase = true)) {
                throw WingmanException("invalid_input", "Specify when this reminder should run.")
            }
            return TaskProposal(
                title = text.take(80),
                recurring = false,
                timezone = zone,
                nextRunAt = 1_796_703_600L,
                json = """{"title":"${text.take(40)}","action":"reminder"}"""
            )
        }

        override suspend fun confirmTask(proposal: TaskProposal): CompanionTask {
            failConfirmTask?.let { throw it }
            val task = CompanionTask(
                id = "task-${tasksList.size + 1}",
                title = proposal.title,
                instructions = proposal.title,
                state = "scheduled",
                timezone = proposal.timezone,
                nextRunAt = proposal.nextRunAt,
                lastResult = null,
                recurring = proposal.recurring
            )
            tasksList += task
            return task
        }

        override suspend fun setTaskState(id: String, state: String): CompanionTask =
            throw UnsupportedOperationException()

        override suspend fun runDue(now: Long): List<Notice> = emptyList()
        override suspend fun acknowledgeNotice(id: String, outcome: String) = Unit
        override suspend fun syncBriefTask(now: Long): CompanionTask? = null
        override suspend fun latestBrief(): DailyBrief? = null
        override suspend fun activity(): List<ActivityEvent> = emptyList()
        override suspend fun saveSettings(settings: Settings): Settings {
            this.settings = settings
            return settings
        }
        override suspend fun discover(config: String): List<ModelChoice> = emptyList()
        override suspend fun send(config: String, conversationId: String, prompt: String, routeState: String) = SendStart("", "rung0")
        override suspend fun poll(handle: String): StreamBatch = StreamBatch(emptyList(), true)
        override suspend fun cancel(handle: String) = Unit

        override suspend fun scamCheck(text: String, language: String): ScamCheckResult {
            scamCheckCalls += text to language
            return if (text.contains("KYC", ignoreCase = true) || text.contains("OTP", ignoreCase = true)) {
                val hi = language == "hi"
                ScamCheckResult(
                    riskLevel = "warn",
                    categories = listOf("kyc_bank_block"),
                    explanation = if (hi) {
                        "चेतावनी: संभावित धोखाधड़ी। ओटीपी या यूपीआई पिन कभी साझा न करें। 1930 / cybercrime.gov.in"
                    } else {
                        "Warning: Likely scam. Never share OTP or UPI PIN. Report at 1930 / cybercrime.gov.in"
                    },
                    safetyNotice = if (hi) {
                        "ओटीपी या यूपीआई पिन कभी साझा न करें। 1930 / cybercrime.gov.in"
                    } else {
                        "Never share OTP or UPI PIN. Report at 1930 / cybercrime.gov.in"
                    },
                    helpline = "1930 / cybercrime.gov.in"
                )
            } else {
                ScamCheckResult(
                    riskLevel = "clear",
                    categories = emptyList(),
                    explanation = "No obvious scam patterns matched.",
                    safetyNotice = null,
                    helpline = null
                )
            }
        }

        override suspend fun needsYouQueue(): List<NeedsYouItem> = needsYouList.toList()

        override suspend fun acceptTask(id: String): CompanionTask {
            acceptedIds += id
            needsYouList.removeAll { it.taskId == id }
            return CompanionTask(id, "Accepted task", "", "completed", settings.timezone, null, "Done", false)
        }

        override suspend fun reopenTask(id: String, note: String): CompanionTask {
            reopenedCalls += id to note
            needsYouList.removeAll { it.taskId == id }
            return CompanionTask(id, "Reopened task", "", "scheduled", settings.timezone, 1_796_703_600L, "Reopened: $note", false)
        }
    }

    @Test fun modelParsersCoverScamCheckNeedsYouAndActionPolicy() {
        val scamJson = JSONObject("""{
            "risk_level": "warn",
            "categories": ["kyc_bank_block", "otp_request"],
            "explanation": "Warning: Never share OTP or UPI PIN. 1930 / cybercrime.gov.in",
            "safety_notice": "Never share OTP or UPI PIN",
            "helpline": "1930 / cybercrime.gov.in",
            "signals": ["kyc_or_account_block_urgency"]
        }""")
        val scam = ScamCheckResult.from(scamJson)
        assertTrue(scam.isFlagged)
        assertEquals("warn", scam.riskLevel)
        assertEquals(listOf("kyc_bank_block", "otp_request"), scam.categories)
        assertEquals("1930 / cybercrime.gov.in", scam.helpline)

        val needsYouJson = JSONObject("""{
            "id": "task:t-1",
            "kind": "awaiting_acceptance",
            "source_table": "tasks",
            "source_id": "t-1",
            "task_id": "t-1",
            "title": "Review lease summary",
            "detail": "Drafted 3 bullet summary",
            "reason_code": null,
            "created_at": 1796700000
        }""")
        val item = NeedsYouItem.from(needsYouJson)
        assertTrue(item.isAwaitingAcceptance)
        assertFalse(item.isBlockedReminder)
        assertNull(item.reasonCode)

        val policyJson = JSONObject("""{
            "allowed": false,
            "risk_class": "forbidden",
            "forbidden_category": "payments_and_upi_collect_or_approve",
            "registered": true,
            "reason": "Action is permanently forbidden."
        }""")
        val policy = ActionPolicyEvaluation.from(policyJson)
        assertFalse(policy.allowed)
        assertEquals("forbidden", policy.riskClass)
        assertEquals("payments_and_upi_collect_or_approve", policy.forbiddenCategory)
    }

    @Test fun shareActionsSaveMemoryProposeReminderAndRunScamCheckInEnAndHi() = runBlocking {
        val gateway = FakeGateway()
        val controller = WingmanController(
            gateway = gateway,
            briefStore = FakeBriefStore(),
            credentials = FakeCredentials(),
            savedState = FakeSavedState(),
            scope = CoroutineScope(coroutineContext),
            clock = { 1_796_700_000L },
            autoRefresh = false
        )
        controller.refreshNow()

        // 1. Receive shared suspicious message & run scam check in EN
        controller.receiveSharedText("Urgent: SBI KYC expired, share OTP now")
        assertEquals("Urgent: SBI KYC expired, share OTP now", controller.ui.value.sharedText)
        val checkJobEn = controller.run { runScamCheck(ui.value.sharedText!!) }
        kotlinx.coroutines.delay(50)
        assertNotNull(controller.ui.value.scamCheckResult)
        assertTrue(controller.ui.value.scamCheckResult!!.isFlagged)
        assertTrue(controller.ui.value.scamCheckResult!!.explanation.contains("Never share OTP or UPI PIN"))
        assertEquals("1930 / cybercrime.gov.in", controller.ui.value.scamCheckResult!!.helpline)
        assertNotNull(checkJobEn)

        // 2. Switch language to HI and verify Hindi scam check result
        gateway.settings = gateway.settings.copy(language = "hi")
        controller.refreshNow()
        controller.receiveSharedText("आपका बैंक KYC बंद होगा, OTP भेजें")
        controller.runScamCheck(controller.ui.value.sharedText!!)
        kotlinx.coroutines.delay(50)
        val hiRes = controller.ui.value.scamCheckResult!!
        assertTrue(hiRes.explanation.contains("ओटीपी या यूपीआई पिन कभी साझा न करें"))
        assertTrue(hiRes.explanation.contains("1930 / cybercrime.gov.in"))

        // 3. Save shared text as memory
        controller.saveSharedAsMemory("Important policy reference: cybercrime.gov.in")?.join()
        assertNull(controller.ui.value.sharedText)
        assertEquals(1, gateway.savedMemories.size)
        assertEquals("share", gateway.savedMemories.first().source)

        // 4. Propose and confirm reminder from shared text (including error recovery on non-time text)
        controller.receiveSharedText("Pay electricity bill")
        controller.proposeSharedReminder("Pay electricity bill")
        kotlinx.coroutines.delay(50)
        assertNull(controller.ui.value.shareReminderProposal)
        assertNotNull(controller.ui.value.shareError)

        controller.proposeSharedReminder("Remind me tomorrow at 9 to pay electricity bill")
        kotlinx.coroutines.delay(50)
        assertNotNull(controller.ui.value.shareReminderProposal)
        controller.confirmSharedReminder()?.join()
        assertNull(controller.ui.value.sharedText)
        assertEquals(1, gateway.tasksList.size)

        // 5. Errors from saveSharedAsMemory and confirmSharedReminder surface in shareError (not hidden behind sheet)
        gateway.failSaveMemory = WingmanException("storage_error", "Memory write failed.")
        controller.receiveSharedText("Important note")
        controller.saveSharedAsMemory("Important note")?.join()
        assertEquals("Memory write failed.", controller.ui.value.shareError)
        assertNull(controller.ui.value.error)
        assertEquals("Important note", controller.ui.value.sharedText)
        gateway.failSaveMemory = null

        gateway.failConfirmTask = WingmanException("invalid_input", "The proposed time has passed.")
        controller.proposeSharedReminder("Remind me tomorrow at 9 to call clinic")?.join()
        controller.confirmSharedReminder()?.join()
        assertEquals("The proposed time has passed.", controller.ui.value.shareError)
        assertNull(controller.ui.value.error)
        assertNotNull(controller.ui.value.sharedText)
    }

    @Test fun needsYouAcceptAndReopenUpdateStateAndQueue() = runBlocking {
        val gateway = FakeGateway()
        gateway.needsYouList += NeedsYouItem(
            id = "task:t-await-1",
            kind = "awaiting_acceptance",
            sourceTable = "tasks",
            sourceId = "t-await-1",
            taskId = "t-await-1",
            title = "Draft email to landlord",
            detail = "Draft ready for review",
            reasonCode = null,
            createdAt = 1_796_700_000L
        )
        gateway.needsYouList += NeedsYouItem(
            id = "task:t-await-2",
            kind = "awaiting_acceptance",
            sourceTable = "tasks",
            sourceId = "t-await-2",
            taskId = "t-await-2",
            title = "Check water bill",
            detail = "Summary ready",
            reasonCode = null,
            createdAt = 1_796_700_010L
        )
        gateway.needsYouList += NeedsYouItem(
            id = "notification:n-blk-1",
            kind = "blocked_reminder",
            sourceTable = "notifications",
            sourceId = "n-blk-1",
            taskId = "t-rem-1",
            title = "Take medicine",
            detail = "Alert blocked",
            reasonCode = "channel_blocked",
            createdAt = 1_796_700_020L
        )

        val controller = WingmanController(
            gateway = gateway,
            briefStore = FakeBriefStore(),
            credentials = FakeCredentials(),
            savedState = FakeSavedState(),
            scope = CoroutineScope(coroutineContext),
            clock = { 1_796_700_050L },
            autoRefresh = false
        )
        controller.refreshNow()
        assertEquals(3, controller.ui.value.needsYou.size)

        controller.acceptTask("t-await-1")?.join()
        assertEquals(listOf("t-await-1"), gateway.acceptedIds)
        assertEquals(2, controller.ui.value.needsYou.size)

        controller.reopenTask("t-await-2", "Add previous meter reading")?.join()
        assertEquals(listOf("t-await-2" to "Add previous meter reading"), gateway.reopenedCalls)
        assertEquals(1, controller.ui.value.needsYou.size)
        assertTrue(controller.ui.value.needsYou.single().isBlockedReminder)
    }
}
