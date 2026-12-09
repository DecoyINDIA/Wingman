package io.wingman.app

import io.wingman.app.core.*
import io.wingman.app.security.CredentialVault
import io.wingman.app.security.ProviderConnection
import io.wingman.app.security.VaultCipher
import io.wingman.app.security.VaultStorage
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test
import java.security.SecureRandom
import java.util.Base64
import javax.crypto.AEADBadTagException
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

class IndiaOnboardingAndProviderTest {

    private class FakeBriefStore : BriefDismissalStore {
        private val ids = linkedSetOf<String>()
        override fun acknowledgedIds(): Set<String> = ids.toSet()
        override fun markAcknowledged(runId: String) { ids.add(runId) }
    }

    private class FakeSavedState : SavedStateGateway {
        private var convId: String? = null
        private var draft: String = ""
        override fun getConversationId(): String? = convId
        override fun setConversationId(id: String?) { convId = id }
        override fun getComposer(): String = draft
        override fun setComposer(text: String) { draft = text }
    }

    private class JvmAesGcmCipher : VaultCipher {
        var key: SecretKey = generate()
        var failDecryptWithKeyLoss: Boolean = false

        private fun generate(): SecretKey = KeyGenerator.getInstance("AES").apply { init(256) }.generateKey()

        override fun encrypt(aad: ByteArray, plaintext: ByteArray): Pair<ByteArray, ByteArray> {
            val iv = ByteArray(12).also { SecureRandom().nextBytes(it) }
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.ENCRYPT_MODE, key, GCMParameterSpec(128, iv))
            cipher.updateAAD(aad)
            return iv to cipher.doFinal(plaintext)
        }

        override fun decrypt(aad: ByteArray, iv: ByteArray, ciphertext: ByteArray): ByteArray {
            if (failDecryptWithKeyLoss) throw AEADBadTagException("Keystore key lost")
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(128, iv))
            cipher.updateAAD(aad)
            return cipher.doFinal(ciphertext)
        }

        override fun deleteKey() {
            key = generate()
        }
    }

    private class InMemoryVaultStorage : VaultStorage {
        var raw: String? = null
        override fun read(): String? = raw
        override fun write(payload: String): Boolean { raw = payload; return true }
        override fun clear(): Boolean { raw = null; return true }
    }

    private class MemoryBackedCredentials(
        var failSave: Boolean = false,
        var failLoad: Exception? = null
    ) : CredentialGateway {
        var saved: ProviderConnection? = null
        var disconnectCalls = 0
        override suspend fun load(): ProviderConnection? {
            failLoad?.let { throw it }
            return saved?.let { ProviderConnection.fromBytes(it.protocol, it.endpoint, it.model, it.requestJson().let { j -> JSONObject(j).getString("api_key").toByteArray() }) }
        }
        override suspend fun save(connection: ProviderConnection) {
            if (failSave) throw IllegalStateException("Vault write failed")
            saved = ProviderConnection.fromBytes(
                connection.protocol,
                connection.endpoint,
                connection.model,
                JSONObject(connection.requestJson()).getString("api_key").toByteArray()
            )
        }
        override suspend fun disconnect() {
            disconnectCalls++
            saved?.clear()
            saved = null
        }
    }

    private class ScriptedGateway : CompanionGateway {
        var settings = Settings(timezone = "Asia/Kolkata")
        var companion: CompanionProfile? = CompanionProfile("c1", "Finch", "Calm", "", 1)
        var memoriesList = mutableListOf(
            Memory("m1", "semantic", "Prefers tea at 4pm", "user", sensitive = false, pinned = true, confirmed = true, confidence = 1.0, version = 1, updatedAt = 100)
        )
        val savedTasks = mutableListOf<String>()
        var discoveredModels: List<ModelChoice> = emptyList()
        var discoverError: Throwable? = null
        var sendError: Throwable? = null
        var pollBatches: MutableList<StreamBatch> = mutableListOf()
        var sendCalls = 0
        var sendRung = "rung2"
        val routeStates = mutableListOf<String>()
        var cancelCalls = 0
        var storedMessages = mutableListOf<ChatMessage>()

        override suspend fun snapshot(): Snapshot = Snapshot(
            companion = companion,
            conversations = listOf(Conversation("conv1", "Main", 100)),
            memoryCount = memoriesList.size,
            activeTaskCount = 0,
            pendingNotificationCount = 0,
            settings = settings
        )

        override suspend fun saveCompanion(name: String, personality: String, instructions: String, version: Long?): CompanionProfile {
            val next = CompanionProfile("c1", name, personality, instructions, (version ?: 0) + 1)
            companion = next
            return next
        }

        override suspend fun memories(query: String, offset: Int): List<Memory> = memoriesList
        override suspend fun saveMemory(json: JSONObject): Memory = memoriesList.first()
        override suspend fun deleteMemory(memory: Memory) { memoriesList.removeAll { it.id == memory.id } }
        override suspend fun export(): String = "{}"
        override suspend fun createConversation(title: String) = Conversation("conv1", title, 100)
        override suspend fun messages(id: String, before: Long) = storedMessages.toList()
        override suspend fun tasks(): List<CompanionTask> = emptyList()
        override suspend fun proposeTask(text: String, zone: String) = TaskProposal("Check Wingman delivery", false, zone, 200L, """{"title":"Check Wingman delivery"}""")
        override suspend fun confirmTask(proposal: TaskProposal): CompanionTask {
            savedTasks += proposal.title
            return CompanionTask("t1", proposal.title, proposal.title, "scheduled", proposal.timezone, proposal.nextRunAt, null, false, "reminder")
        }
        override suspend fun setTaskState(id: String, state: String) = throw UnsupportedOperationException()
        override suspend fun runDue(now: Long) = emptyList<Notice>()
        override suspend fun acknowledgeNotice(id: String, outcome: String) = Unit
        override suspend fun syncBriefTask(now: Long): CompanionTask? = null
        override suspend fun latestBrief(): DailyBrief? = null
        override suspend fun activity(): List<ActivityEvent> = emptyList()
        override suspend fun saveSettings(settings: Settings): Settings {
            this.settings = settings
            return settings
        }
        override suspend fun discover(config: String): List<ModelChoice> {
            discoverError?.let { throw it }
            return discoveredModels
        }
        override suspend fun send(config: String, conversationId: String, prompt: String, routeState: String): SendStart {
            sendCalls++
            routeStates += routeState
            sendError?.let { throw it }
            // Mirrors the native router: the persisted quota decides, local fast paths are exempt.
            val state = JSONObject(routeState)
            val atLimit = state.optBoolean("limit_reached_from_provider") ||
                state.optInt("daily_requests_used") >= OpenRouterQuota.DAILY_LIMIT
            if (atLimit && sendRung == "rung2") {
                throw WingmanException("free_limit_reached", "Daily free limit reached.")
            }
            storedMessages += ChatMessage("u1", 1, "user", prompt, "complete", 100)
            return SendStart("handle-1", sendRung)
        }
        override suspend fun poll(handle: String): StreamBatch {
            return if (pollBatches.isNotEmpty()) pollBatches.removeAt(0) else StreamBatch(emptyList(), true)
        }
        override suspend fun cancel(handle: String) {
            cancelCalls++
        }
    }

    @Test fun sendPollAndCancelStateMachineTransitionsCleanly() = runBlocking {
        val gw = ScriptedGateway().apply {
            settings = Settings(timezone = "Asia/Kolkata", remoteAiEnabled = true)
            pollBatches.addAll(listOf(
                StreamBatch(listOf(JSONObject("""{"type":"delta","text":"Namaste "}""")), done = false),
                StreamBatch(listOf(JSONObject("""{"type":"delta","text":"dost"}"""), JSONObject("""{"type":"done"}""")), done = true)
            ))
        }
        val creds = MemoryBackedCredentials().apply {
            saved = ProviderConnection("open_router", "https://openrouter.ai/api/v1", "meta/llama:free", "test-key")
        }
        val savedState = FakeSavedState().apply {
            setConversationId("conv1")
            setComposer("Hello Wingman")
        }
        val quota = InMemoryOpenRouterQuotaStore()
        val ctrl = WingmanController(
            gateway = gw, briefStore = FakeBriefStore(), credentials = creds,
            savedState = savedState, scope = this, openRouterQuota = quota,
            clock = { 1_796_700_000L }, autoRefresh = false
        )
        ctrl.refreshNow()
        ctrl.send()
        delay(250)

        assertFalse(ctrl.ui.value.sending)
        assertEquals("", ctrl.ui.value.streamingText)
        assertNull(ctrl.ui.value.error)
        assertEquals(1, gw.sendCalls)
        assertEquals(1, ctrl.ui.value.quotaStatus?.used)

        // Now test cancellation mid-stream drains receipt and sets sending=false.
        gw.pollBatches.clear()
        gw.pollBatches.add(StreamBatch(listOf(JSONObject("""{"type":"delta","text":"Partial"}""")), done = false))
        gw.pollBatches.add(StreamBatch(emptyList(), done = false))
        gw.pollBatches.add(StreamBatch(emptyList(), done = true))
        savedState.setComposer("Long prompt")
        ctrl.send()
        delay(40)
        ctrl.cancelSend()
        delay(250)

        assertFalse(ctrl.ui.value.sending)
        assertTrue(gw.cancelCalls >= 1)
    }

    @Test fun credentialVaultCorruptionAndAadMismatchRecoverWhilePreservingMemory() = runBlocking {
        val cipher = JvmAesGcmCipher()
        val storage = InMemoryVaultStorage()
        val aad = "wingman.credentials.v1:io.wingman.app".toByteArray()
        val vault = CredentialVault(
            aad = aad,
            cipher = cipher,
            storage = storage,
            encodeBase64 = { Base64.getEncoder().encodeToString(it) },
            decodeBase64 = { Base64.getDecoder().decode(it) }
        )
        val conn = ProviderConnection("open_router", "https://openrouter.ai/api/v1", "m:free", "secret-key")
        vault.save(conn)
        conn.clear()
        assertTrue(conn.isCleared())
        assertNotNull(vault.load())

        // AAD mismatch fails closed
        val wrongAadVault = CredentialVault(
            aad = "other.package".toByteArray(),
            cipher = cipher,
            storage = storage,
            encodeBase64 = { Base64.getEncoder().encodeToString(it) },
            decodeBase64 = { Base64.getDecoder().decode(it) }
        )
        assertThrows(AEADBadTagException::class.java) { wrongAadVault.load() }

        // Corrupted payload fails closed
        val originalPayload = storage.raw!!
        storage.raw = "{bad json"
        assertThrows(Exception::class.java) { vault.load() }
        storage.raw = originalPayload

        // Keystore loss simulated through WingmanController preserves companion and memory!
        cipher.failDecryptWithKeyLoss = true
        val gw = ScriptedGateway()
        val ctrl = WingmanController(
            gateway = gw,
            briefStore = FakeBriefStore(),
            credentials = object : CredentialGateway {
                override suspend fun load() = vault.load()
                override suspend fun save(connection: ProviderConnection) = vault.save(connection)
                override suspend fun disconnect() = vault.disconnect()
            },
            savedState = FakeSavedState(),
            scope = this,
            autoRefresh = false
        )
        ctrl.refreshNow()

        assertTrue(ctrl.ui.value.connectionLocked)
        assertFalse(ctrl.ui.value.connected)
        assertNotNull(ctrl.ui.value.error)
        assertEquals("Finch", ctrl.ui.value.snapshot?.companion?.name)
        assertEquals(1, ctrl.ui.value.snapshot?.memoryCount)
        assertEquals(1, gw.memoriesList.size)

        // Resetting saved connection recovers cleanly without touching memory.
        ctrl.disconnect()?.join()
        assertFalse(ctrl.ui.value.connectionLocked)
        assertNull(storage.raw)
        assertEquals(1, gw.memoriesList.size)
    }

    @Test fun openRouterQuotaResetsAt0530IstAndBlocksSilentFallback() = runBlocking {
        // 2026-12-08T23:59:59Z == 2026-12-09T05:29:59+05:30
        var now = 1_796_774_399L
        val quota = InMemoryOpenRouterQuotaStore()
        repeat(50) { quota.recordRequest(now) }
        assertEquals(50, quota.status(now).used)
        assertEquals(0, quota.status(now).remaining)
        assertTrue(quota.status(now).isLimitReached)
        assertEquals("05:30 IST (00:00 UTC)", OpenRouterQuota.formatResetTimeIst(now))

        val gw = ScriptedGateway().apply {
            settings = Settings(timezone = "Asia/Kolkata", remoteAiEnabled = true)
        }
        val creds = MemoryBackedCredentials().apply {
            saved = ProviderConnection("open_router", "https://openrouter.ai/api/v1", "m:free", "key")
        }
        val savedState = FakeSavedState().apply { setComposer("Hello at limit") }
        val ctrl = WingmanController(
            gateway = gw, briefStore = FakeBriefStore(), credentials = creds,
            savedState = savedState, scope = this, openRouterQuota = quota,
            clock = { now }, autoRefresh = false
        )
        ctrl.refreshNow()
        assertTrue(ctrl.ui.value.freeLimitReached)

        // 51st request: the persisted count reaches the native router, which refuses it with no
        // silent fallback. The local count explains the refusal, so no provider flag is set.
        ctrl.send()
        delay(80)
        assertEquals(1, gw.sendCalls)
        assertEquals(50, JSONObject(gw.routeStates.last()).getInt("daily_requests_used"))
        assertFalse(JSONObject(gw.routeStates.last()).getBoolean("limit_reached_from_provider"))
        assertEquals(ChatErrorCategory.FREE_LIMIT_REACHED, ctrl.ui.value.chatError?.category)
        assertTrue(ctrl.ui.value.error!!.contains("05:30 IST"))
        assertFalse(quota.status(now).providerLimitHit)
        assertEquals(50, quota.status(now).used)

        // A local fast-path request (Rung 0) still works at the limit and is not counted.
        gw.sendRung = "rung0"
        savedState.setComposer("Remind me to call Amma at 6 pm")
        ctrl.send()
        delay(80)
        assertEquals(2, gw.sendCalls)
        assertNull(ctrl.ui.value.chatError)
        assertEquals(50, quota.status(now).used)
        gw.sendRung = "rung2"

        // User explicitly chooses Rung 0 -> disables remoteAiEnabled, keeps key intact.
        ctrl.switchToRung0()?.join()
        assertFalse(gw.settings.remoteAiEnabled)
        assertNotNull(creds.saved)

        // Advance 1 second to 00:00:00 UTC == 05:30:00 IST -> resets to 50 remaining!
        now += 1
        ctrl.refreshNow()
        assertFalse(ctrl.ui.value.freeLimitReached)
        assertEquals(50, ctrl.ui.value.quotaStatus?.remaining)
    }

    @Test fun chatErrorTaxonomyNeverLeaksRawProviderErrorText() = runBlocking {
        val secretSentinel = "RAW_PROVIDER_BODY_SK_SECRET_999"
        val cases = listOf(
            WingmanException("rate_limited", secretSentinel, retryable = true, retryAfterSeconds = 42) to ChatErrorCategory.RATE_LIMITED,
            WingmanException("free_limit_reached", secretSentinel) to ChatErrorCategory.FREE_LIMIT_REACHED,
            WingmanException("consent_required", secretSentinel) to ChatErrorCategory.CONSENT_NEEDED,
            WingmanException("cancelled", secretSentinel) to ChatErrorCategory.CANCELLED,
            WingmanException("provider_unavailable", secretSentinel) to ChatErrorCategory.ROUTE_UNAVAILABLE,
            WingmanException("unverified_pricing", secretSentinel) to ChatErrorCategory.ROUTE_UNAVAILABLE
        )

        for ((ex, expectedCategory) in cases) {
            val normalized = ChatErrorTaxonomy.classify(ex.code, ex.retryAfterSeconds)
            assertEquals(expectedCategory, normalized.category)
            val enMsg = ChatErrorTaxonomy.formatMessage("en", normalized)
            val hiMsg = ChatErrorTaxonomy.formatMessage("hi", normalized)
            assertFalse(enMsg.contains(secretSentinel))
            assertFalse(hiMsg.contains(secretSentinel))
            if (expectedCategory == ChatErrorCategory.RATE_LIMITED) {
                assertTrue(enMsg.contains("42"))
                assertTrue(hiMsg.contains("42"))
            }
        }

        // Also test live stream error path in WingmanController never leaks raw SSE error text.
        val gw = ScriptedGateway().apply {
            settings = Settings(timezone = "Asia/Kolkata", remoteAiEnabled = true)
            pollBatches.add(
                StreamBatch(
                    listOf(JSONObject("""{"type":"error","code":"rate_limited","message":"$secretSentinel","retry_after_seconds":15}""")),
                    done = true
                )
            )
        }
        val creds = MemoryBackedCredentials().apply {
            saved = ProviderConnection("open_router", "https://openrouter.ai/api/v1", "m:free", "key")
        }
        val savedState = FakeSavedState().apply { setComposer("Hi") }
        val ctrl = WingmanController(
            gateway = gw, briefStore = FakeBriefStore(), credentials = creds,
            savedState = savedState, scope = this, autoRefresh = false
        )
        ctrl.refreshNow()
        ctrl.send()
        delay(120)

        assertEquals(ChatErrorCategory.RATE_LIMITED, ctrl.ui.value.chatError?.category)
        assertEquals(15L, ctrl.ui.value.chatError?.retryAfterSeconds)
        assertFalse(ctrl.ui.value.error!!.contains(secretSentinel))
        assertTrue(ctrl.ui.value.error!!.contains("15"))
    }

    @Test fun keyCharArrayIsZeroedAndPendingConnectionClearsOnlyAfterVaultSave() = runBlocking {
        val gw = ScriptedGateway().apply {
            discoveredModels = listOf(
                ModelChoice("paid/big:free", "Paid", "non_zero", text = true, streaming = true, contextWindow = 128_000),
                ModelChoice("vendor/zero-no-suffix", "NoSuffix", "verified_zero", text = true, streaming = true, contextWindow = 128_000),
                ModelChoice("meta/llama:free", "Llama Free", "verified_zero", text = true, streaming = true, contextWindow = 32_768)
            )
        }
        val creds = MemoryBackedCredentials(failSave = true)
        val ctrl = WingmanController(
            gateway = gw, briefStore = FakeBriefStore(), credentials = creds,
            savedState = FakeSavedState(), scope = this, autoRefresh = false
        )

        val keyChars = "  sk-or-test-key  ".toCharArray()
        ctrl.discover("open_router", "https://openrouter.ai/api/v1", keyChars, consent = true)
        delay(120)

        // Input CharArray must be immediately zeroed.
        assertTrue(keyChars.all { it == '\u0000' })
        // Auto-selection picks verified-zero `:free` model only.
        assertEquals("meta/llama:free", ctrl.ui.value.recommendedModel?.id)

        // Failing vault write must NOT connect and must keep pendingConnection so user can retry without re-pasting.
        ctrl.connect(ctrl.ui.value.recommendedModel!!)?.join()
        assertFalse(ctrl.ui.value.connected)
        assertNotNull(ctrl.ui.value.error)

        // Succeeding vault write connects and clears pendingConnection (a second connect throws validate_again).
        creds.failSave = false
        ctrl.connect(ctrl.ui.value.recommendedModel!!)?.join()
        assertTrue(ctrl.ui.value.connected)
        assertEquals("meta/llama:free", ctrl.ui.value.connectionModel)

        ctrl.connect(ModelChoice("meta/llama:free", "Llama Free", "verified_zero", true, true))?.join()
        assertTrue(ctrl.ui.value.error!!.contains("Validate your connection again"))
    }

    @Test fun onboardingSavesSelectedLanguageAndSchedulesSelfTestHook() = runBlocking {
        val gw = ScriptedGateway().apply { companion = null }
        val ctrl = WingmanController(
            gateway = gw, briefStore = FakeBriefStore(), credentials = MemoryBackedCredentials(),
            savedState = FakeSavedState(), scope = this, defaultZoneId = { "Asia/Kolkata" }, autoRefresh = false
        )
        ctrl.createCompanion(
            name = "Mira",
            personality = "Warm",
            instructions = "",
            language = "hi",
            scheduleSelfTestReminder = true,
            openAiSetupAfter = true
        )?.join()

        assertEquals("hi", gw.settings.language)
        assertEquals("Asia/Kolkata", gw.settings.timezone)
        assertEquals(listOf("Check Wingman delivery"), gw.savedTasks)
        assertTrue(ctrl.ui.value.openSettingsAfterCreate)
    }
}
