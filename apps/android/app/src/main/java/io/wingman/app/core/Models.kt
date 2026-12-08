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
        fun from(j: JSONObject): Snapshot {
            if (j.getInt("schema_version") != 1) throw WingmanException("unsupported_version", "Update Wingman to read this data.")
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
data class ModelChoice(val id: String, val name: String, val price: String, val text: Boolean, val streaming: Boolean) {
    companion object {
        fun from(j: JSONObject): ModelChoice {
            val capabilities = j.getJSONObject("capabilities")
            return ModelChoice(j.getString("id"), j.getString("name"), j.getString("pricing"),
                capabilities.getBoolean("text"), capabilities.getBoolean("streaming"))
        }
    }
}
data class Notice(val id: String, val title: String, val body: String, val eligible: Boolean, val reason: String, val taskId: String = "") {
    companion object {
        fun from(j: JSONObject) = Notice(j.getString("id"), j.getString("title"), j.getString("body"),
            j.getBoolean("eligible"), j.getString("reason"), j.optStringOrNull("task_id") ?: "")
    }
}
data class StreamBatch(val events: List<JSONObject>, val done: Boolean)

internal fun JSONObject.optLongOrNull(key: String): Long? =
    if (!has(key) || isNull(key)) null else getLong(key)

internal fun JSONObject.optStringOrNull(key: String): String? =
    if (!has(key) || isNull(key)) null else optString(key).takeIf { it.isNotBlank() && it != "null" }

fun formatMoment(seconds: Long?, zone: String = ZoneId.systemDefault().id): String =
    seconds?.let {
        val zoneId = runCatching { ZoneId.of(zone) }.getOrDefault(ZoneId.systemDefault())
        DateTimeFormatter.ofPattern("d MMM, h:mm a").withZone(zoneId).format(Instant.ofEpochSecond(it))
    } ?: "No upcoming run"
