package io.wingman.app.core

import org.json.JSONArray
import org.json.JSONObject
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter

class WingmanException(val code: String, message: String, val retryable: Boolean = false, val retryAfterSeconds: Long? = null) :
    Exception(message)

/** Reject malformed or unsuccessful envelopes; never turn an error into empty successful data. */
object Envelope {
    fun value(raw: String): Any? {
        val envelope = JSONObject(raw)
        if (!envelope.has("ok")) throw WingmanException("invalid_response", "The engine returned an invalid response.")
        if (!envelope.getBoolean("ok")) {
            val error = envelope.getJSONObject("error")
            throw WingmanException(error.getString("code"), error.getString("message"), error.optBoolean("retryable"),
                error.optLongOrNull("retry_after_seconds"))
        }
        if (!envelope.has("data")) throw WingmanException("invalid_response", "The engine response is incomplete.")
        return envelope.get("data").takeUnless { it == JSONObject.NULL }
    }
    fun obj(raw: String): JSONObject = value(raw) as? JSONObject
        ?: throw WingmanException("invalid_response", "Expected an engine record.")
    fun objOrNull(raw: String): JSONObject? = when (val v = value(raw)) {
        null -> null
        is JSONObject -> v
        else -> throw WingmanException("invalid_response", "Expected an engine record.")
    }
    fun array(raw: String): JSONArray = value(raw) as? JSONArray
        ?: throw WingmanException("invalid_response", "Expected engine records.")
}

internal fun <T> JSONArray.records(parse: (JSONObject) -> T): List<T> =
    (0 until length()).map { parse(getJSONObject(it)) }

/** Per-kind outcome counts reported by the native restore (preview and report share the shape). */
data class RestoreKindCounts(
    val add: Long = 0, val replace: Long = 0, val skipExisting: Long = 0, val skipTombstoned: Long = 0,
    val skipExpired: Long = 0, val skipDuplicate: Long = 0, val skipUnsupported: Long = 0
) {
    companion object {
        fun from(j: JSONObject?) = if (j == null) RestoreKindCounts() else RestoreKindCounts(
            j.optLong("add"), j.optLong("replace"), j.optLong("skip_existing"), j.optLong("skip_tombstoned"),
            j.optLong("skip_expired"), j.optLong("skip_duplicate"), j.optLong("skip_unsupported")
        )
    }
}

/** Plain-language totals shown in the restore dialog and notice. */
data class RestoreSummary(
    val addedMemories: Long, val addedConversations: Long, val addedReminders: Long,
    val alreadyPresent: Long, val skippedDeleted: Long, val skippedExpired: Long,
    val pastOneTimePaused: Long, val removedByDeletion: Long, val unsupported: Long,
    /** Memories on this phone that the file replaces with its own newer copy. Not an addition. */
    val replacedMemories: Long = 0
)

/** Counts parsed from either a restore preview or a restore report. */
data class RestoreCounts(
    val memories: RestoreKindCounts, val conversations: RestoreKindCounts, val messages: RestoreKindCounts,
    val tasks: RestoreKindCounts, val runs: RestoreKindCounts, val activity: RestoreKindCounts,
    val tombstones: RestoreKindCounts, val deletedByTombstone: Long, val pastOneTimePaused: Long,
    val companion: String, val settings: String
) {
    val summary: RestoreSummary
        get() = RestoreSummary(
            addedMemories = memories.add,
            addedConversations = conversations.add + conversations.replace,
            addedReminders = tasks.add + tasks.replace,
            alreadyPresent = listOf(memories, conversations, tasks).sumOf { it.skipExisting + it.skipDuplicate },
            skippedDeleted = memories.skipTombstoned,
            skippedExpired = memories.skipExpired,
            pastOneTimePaused = pastOneTimePaused,
            removedByDeletion = deletedByTombstone,
            unsupported = tasks.skipUnsupported + tombstones.skipUnsupported,
            replacedMemories = memories.replace
        )

    companion object {
        fun from(j: JSONObject) = RestoreCounts(
            RestoreKindCounts.from(j.optJSONObject("memories")),
            RestoreKindCounts.from(j.optJSONObject("conversations")),
            RestoreKindCounts.from(j.optJSONObject("messages")),
            RestoreKindCounts.from(j.optJSONObject("tasks")),
            RestoreKindCounts.from(j.optJSONObject("runs")),
            RestoreKindCounts.from(j.optJSONObject("activity")),
            RestoreKindCounts.from(j.optJSONObject("tombstones")),
            j.optLong("deleted_by_tombstone"), j.optLong("past_one_time_paused"),
            j.optString("companion", "none"), j.optString("settings", "none")
        )
    }
}

data class RestorePreview(val digest: String, val schemaVersion: Int, val exportedAt: Long, val counts: RestoreCounts) {
    companion object {
        fun from(j: JSONObject) = RestorePreview(
            j.getString("digest"), j.getInt("schema_version"), j.optLong("exported_at"), RestoreCounts.from(j)
        )
    }
}

data class RestoreReport(val appliedAt: Long, val counts: RestoreCounts) {
    companion object {
        fun from(j: JSONObject) = RestoreReport(j.optLong("applied_at"), RestoreCounts.from(j))
    }
}

/** A previewed export waiting for the user's confirmation. [path] is an app-private temp copy. */
data class PendingRestore(val preview: RestorePreview, val path: String)

data class CompanionProfile(
    val id: String, val name: String, val personality: String,
    val instructions: String, val version: Long
) {
    companion object {
        fun from(j: JSONObject) = CompanionProfile(j.getString("id"), j.getString("name"),
            j.getString("personality"), j.getString("instructions"), j.getLong("version"))
    }
}
data class Conversation(val id: String, val title: String, val updatedAt: Long) {
    companion object {
        fun from(j: JSONObject) = Conversation(j.getString("id"), j.getString("title"), j.getLong("updated_at"))
    }
}
data class ChatMessage(val id: String, val sequence: Long, val role: String, val content: String, val status: String, val createdAt: Long) {
    companion object {
        fun from(j: JSONObject) = ChatMessage(j.getString("id"), j.getLong("sequence"), j.getString("role"),
            j.getString("content"), j.getString("status"), j.getLong("created_at"))
    }
}
data class Memory(
    val id: String, val kind: String, val content: String, val source: String,
    val sensitive: Boolean, val pinned: Boolean, val confirmed: Boolean,
    val confidence: Double, val version: Long, val updatedAt: Long,
    val expiresAt: Long? = null, val archived: Boolean = false
) {
    companion object {
        val kinds = listOf("working", "episodic", "semantic", "procedural", "prospective", "knowledge")
        fun from(j: JSONObject) = Memory(j.getString("id"), j.getString("kind"), j.getString("content"),
            j.getString("source"), j.getBoolean("sensitive"), j.getBoolean("pinned"),
            j.getBoolean("confirmed"), j.getDouble("confidence"), j.getLong("version"), j.getLong("updated_at"),
            j.optLongOrNull("expires_at"), j.getBoolean("archived"))
    }
    fun saveJson() = JSONObject().put("id", id).put("expected_version", version)
        .put("kind", kind).put("content", content).put("source", source)
        .put("sensitive", sensitive).put("pinned", pinned).put("confirmed", confirmed)
        .put("confidence", confidence).put("archived", archived)
        .put("expires_at", expiresAt ?: JSONObject.NULL)
}
fun normalizeBriefLanguage(raw: String): String = when (raw.trim().lowercase()) {
    "hi", "hindi", "hi-in", "hi_in", "हिन्दी", "हिंदी" -> "hi"
    "hinglish", "hi-latn", "hi_latn" -> "hinglish"
    else -> "en"
}

/** UI chrome language follows D17: English ("en") and Hindi ("hi"). Hinglish uses Latin/English UI chrome with Hinglish companion & brief copy. */
fun normalizeUiLanguage(raw: String): String =
    if (normalizeBriefLanguage(raw) == "hi") "hi" else "en"

fun formatBriefMinutes(minutes: Int): String {
    val clamped = minutes.coerceIn(0, 24 * 60 - 1)
    return "%02d:%02d".format(java.util.Locale.US, clamped / 60, clamped % 60)
}

data class Settings(
    val memoryEnabled: Boolean = true, val proactiveEnabled: Boolean = false,
    val timezone: String = ZoneId.systemDefault().id, val quietStart: Int = 22,
    val quietEnd: Int = 8, val dailyLimit: Int = 3, val pausedUntil: Long? = null,
    val shareSensitive: Boolean = false, val remoteAiEnabled: Boolean = false,
    val freeOnly: Boolean = true, val autonomy: String = "manual",
    val briefEnabled: Boolean = false, val briefTimeMinutes: Int = DEFAULT_BRIEF_TIME_MINUTES,
    val language: String = "en"
) {
    fun json(): JSONObject = JSONObject().put("memory_enabled", memoryEnabled)
        .put("proactive_enabled", proactiveEnabled).put("timezone", timezone)
        .put("quiet_start_hour", quietStart).put("quiet_end_hour", quietEnd)
        .put("daily_notification_limit", dailyLimit).put("paused_until", pausedUntil ?: JSONObject.NULL)
        .put("share_sensitive", shareSensitive).put("remote_ai_enabled", remoteAiEnabled)
        .put("free_only", freeOnly).put("autonomy", autonomy)
        .put("brief_enabled", briefEnabled)
        .put("brief_time_minutes", briefTimeMinutes)
        .put("language", normalizeBriefLanguage(language))
    companion object {
        const val DEFAULT_BRIEF_TIME_MINUTES = 8 * 60
        fun from(j: JSONObject) = Settings(j.getBoolean("memory_enabled"), j.getBoolean("proactive_enabled"),
            j.getString("timezone"), j.getInt("quiet_start_hour"), j.getInt("quiet_end_hour"),
            j.getInt("daily_notification_limit"), j.optLongOrNull("paused_until"),
            j.getBoolean("share_sensitive"), j.getBoolean("remote_ai_enabled"), j.getBoolean("free_only"),
            j.getString("autonomy"), j.optBoolean("brief_enabled", false),
            j.optInt("brief_time_minutes", DEFAULT_BRIEF_TIME_MINUTES),
            normalizeBriefLanguage(j.optStringOrNull("language") ?: "en"))
    }
}
data class Snapshot(
    val companion: CompanionProfile?, val conversations: List<Conversation>, val memoryCount: Int,
    val activeTaskCount: Int, val pendingNotificationCount: Int, val settings: Settings
) {
    companion object {
        const val SUPPORTED_SCHEMA_VERSION = 2
        fun from(j: JSONObject): Snapshot {
            if (j.getInt("schema_version") != SUPPORTED_SCHEMA_VERSION) throw WingmanException("unsupported_version", "Update Wingman to read this data.")
            return Snapshot(j.optJSONObject("companion")?.let(CompanionProfile::from),
                j.getJSONArray("conversations").records(Conversation::from), j.getInt("memory_count"),
                j.getInt("active_task_count"), j.getInt("pending_notification_count"),
                Settings.from(j.getJSONObject("settings")))
        }
    }
}
data class TaskProposal(val title: String, val recurring: Boolean, val timezone: String, val nextRunAt: Long, val json: String) {
    companion object {
        fun from(j: JSONObject) = TaskProposal(j.getString("title"), j.getJSONObject("trigger").getString("kind") == "daily",
            j.getString("timezone"), j.getLong("next_run_at"), j.toString())
    }
}
data class CompanionTask(
    val id: String, val title: String, val instructions: String, val state: String,
    val timezone: String, val nextRunAt: Long?, val lastResult: String?, val recurring: Boolean,
    val action: String = "reminder"
) {
    companion object {
        fun from(j: JSONObject) = CompanionTask(j.getString("id"), j.getString("title"),
            j.getString("instructions"), j.getString("state"), j.getString("timezone"),
            j.optLongOrNull("next_run_at"), j.optString("last_result").takeIf { it.isNotBlank() && it != "null" },
            j.getJSONObject("trigger").getString("kind") == "daily",
            j.optStringOrNull("action") ?: "reminder")
    }
}
data class DailyBrief(
    val runId: String, val taskId: String, val completedAt: Long, val title: String, val body: String
) {
    companion object {
        fun from(j: JSONObject) = DailyBrief(
            j.getString("run_id"), j.getString("task_id"), j.getLong("completed_at"),
            j.getString("title"), j.getString("body")
        )
    }
}
data class ActivityEvent(val id: String, val kind: String, val summary: String, val createdAt: Long) {
    companion object {
        fun from(j: JSONObject) = ActivityEvent(j.getString("id"), j.getString("kind"), j.getString("summary"), j.getLong("created_at"))
    }
}
data class ModelChoice(
    val id: String,
    val name: String,
    val price: String,
    val text: Boolean,
    val streaming: Boolean,
    val contextWindow: Long? = null
) {
    fun isEligibleZeroPrice(): Boolean = price == "verified_zero" && text && streaming

    fun isEligibleOpenRouterFree(): Boolean = id.endsWith(":free") && isEligibleZeroPrice()

    companion object {
        fun from(j: JSONObject): ModelChoice {
            val capabilities = j.getJSONObject("capabilities")
            return ModelChoice(
                id = j.getString("id"),
                name = j.getString("name"),
                price = j.getString("pricing"),
                text = capabilities.getBoolean("text"),
                streaming = capabilities.getBoolean("streaming"),
                contextWindow = j.optLongOrNull("context_window")
            )
        }

        /** Auto-selects the best verified-zero `:free` text+streaming model deterministically. */
        fun selectOpenRouterFree(models: List<ModelChoice>): ModelChoice? =
            models.filter { it.isEligibleOpenRouterFree() }
                .sortedWith(
                    compareByDescending<ModelChoice> { it.contextWindow ?: 0L }
                        .thenBy { it.id }
                )
                .firstOrNull()
    }
}
data class Notice(val id: String, val title: String, val body: String, val eligible: Boolean, val reason: String, val taskId: String = "") {
    companion object {
        fun from(j: JSONObject) = Notice(j.getString("id"), j.getString("title"), j.getString("body"),
            j.getBoolean("eligible"), j.getString("reason"), j.optStringOrNull("task_id") ?: "")
    }
}
data class ReminderHealthSummary(
    val activeReminderCount: Long = 0,
    val pendingNotificationCount: Long = 0,
    val postedCount: Long = 0,
    val blockedCount: Long = 0,
    val suppressedCount: Long = 0,
    val lastBlockedReason: String? = null,
    val latenessSampleCount: Long = 0,
    val within2mCount: Long = 0,
    val within15mCount: Long = 0,
    val over15mCount: Long = 0,
    val lastLatenessSeconds: Long? = null,
    val maxLatenessSeconds: Long? = null,
    val avgLatenessSeconds: Long? = null
) {
    companion object {
        fun from(j: JSONObject) = ReminderHealthSummary(
            activeReminderCount = j.optLong("active_reminder_count", 0),
            pendingNotificationCount = j.optLong("pending_notification_count", 0),
            postedCount = j.optLong("posted_count", 0),
            blockedCount = j.optLong("blocked_count", 0),
            suppressedCount = j.optLong("suppressed_count", 0),
            lastBlockedReason = j.optStringOrNull("last_blocked_reason"),
            latenessSampleCount = j.optLong("lateness_sample_count", 0),
            within2mCount = j.optLong("within_2m_count", 0),
            within15mCount = j.optLong("within_15m_count", 0),
            over15mCount = j.optLong("over_15m_count", 0),
            lastLatenessSeconds = j.optLongOrNull("last_lateness_seconds"),
            maxLatenessSeconds = j.optLongOrNull("max_lateness_seconds"),
            avgLatenessSeconds = j.optLongOrNull("avg_lateness_seconds")
        )
    }
}
data class RedactedDiagnosticsSummary(
    val schemaVersion: Int,
    val coreVersion: String,
    val memoryCount: Long,
    val conversationCount: Long,
    val proactiveEnabled: Boolean,
    val quietHoursConfigured: Boolean,
    val dailyNotificationLimit: Int,
    val briefEnabled: Boolean,
    val remoteAiEnabled: Boolean,
    val freeOnly: Boolean,
    val reminderHealth: ReminderHealthSummary
) {
    companion object {
        fun from(j: JSONObject) = RedactedDiagnosticsSummary(
            schemaVersion = j.getInt("schema_version"),
            coreVersion = j.getString("core_version"),
            memoryCount = j.getLong("memory_count"),
            conversationCount = j.getLong("conversation_count"),
            proactiveEnabled = j.getBoolean("proactive_enabled"),
            quietHoursConfigured = j.getBoolean("quiet_hours_configured"),
            dailyNotificationLimit = j.getInt("daily_notification_limit"),
            briefEnabled = j.getBoolean("brief_enabled"),
            remoteAiEnabled = j.getBoolean("remote_ai_enabled"),
            freeOnly = j.getBoolean("free_only"),
            reminderHealth = ReminderHealthSummary.from(j.getJSONObject("reminder_health"))
        )
    }
}
data class StreamBatch(val events: List<JSONObject>, val done: Boolean)

/** A started send. Only `rung2` reached the remote provider and counts against the daily quota. */
data class SendStart(val handle: String, val rung: String) {
    val usedRemoteQuota: Boolean get() = rung == "rung2"
}

data class ScamCheckResult(
    val riskLevel: String,
    val categories: List<String>,
    val explanation: String,
    val safetyNotice: String?,
    val helpline: String?,
    val signals: List<String> = emptyList()
) {
    val isFlagged: Boolean get() = riskLevel == "warn" || riskLevel == "caution"

    companion object {
        fun from(j: JSONObject): ScamCheckResult {
            val cats = j.optJSONArray("categories")?.let { arr ->
                (0 until arr.length()).map { arr.getString(it) }
            }.orEmpty()
            val sigs = j.optJSONArray("signals")?.let { arr ->
                (0 until arr.length()).map { arr.getString(it) }
            }.orEmpty()
            return ScamCheckResult(
                riskLevel = j.getString("risk_level"),
                categories = cats,
                explanation = j.getString("explanation"),
                safetyNotice = j.optStringOrNull("safety_notice"),
                helpline = j.optStringOrNull("helpline"),
                signals = sigs
            )
        }
    }
}

data class NeedsYouItem(
    val id: String,
    val kind: String,
    val sourceTable: String,
    val sourceId: String,
    val taskId: String,
    val title: String,
    val detail: String,
    val reasonCode: String?,
    val createdAt: Long
) {
    val isAwaitingAcceptance: Boolean get() = kind == "awaiting_acceptance"
    val isBlockedReminder: Boolean get() = kind == "blocked_reminder"

    companion object {
        fun from(j: JSONObject) = NeedsYouItem(
            id = j.getString("id"),
            kind = j.getString("kind"),
            sourceTable = j.getString("source_table"),
            sourceId = j.getString("source_id"),
            taskId = j.getString("task_id"),
            title = j.getString("title"),
            detail = j.getString("detail"),
            reasonCode = j.optStringOrNull("reason_code"),
            createdAt = j.getLong("created_at")
        )
    }
}

data class ActionPolicyEvaluation(
    val allowed: Boolean,
    val riskClass: String,
    val forbiddenCategory: String?,
    val registered: Boolean,
    val reason: String
) {
    companion object {
        fun from(j: JSONObject) = ActionPolicyEvaluation(
            allowed = j.getBoolean("allowed"),
            riskClass = j.getString("risk_class"),
            forbiddenCategory = j.optStringOrNull("forbidden_category"),
            registered = j.getBoolean("registered"),
            reason = j.getString("reason")
        )
    }
}

internal fun JSONObject.optLongOrNull(key: String): Long? =
    if (!has(key) || isNull(key)) null else getLong(key)

internal fun JSONObject.optStringOrNull(key: String): String? =
    if (!has(key) || isNull(key)) null else optString(key).takeIf { it.isNotBlank() && it != "null" }

fun formatMoment(seconds: Long?, zone: String = ZoneId.systemDefault().id): String =
    seconds?.let {
        val zoneId = runCatching { ZoneId.of(zone) }.getOrDefault(ZoneId.systemDefault())
        DateTimeFormatter.ofPattern("d MMM, h:mm a").withZone(zoneId).format(Instant.ofEpochSecond(it))
    } ?: "No upcoming run"
