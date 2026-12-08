package io.wingman.app.core

import android.annotation.SuppressLint
import android.content.Context
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter

/**
 * Tracks OpenRouter's 50 requests/day `:free` quota on-device without touching the Rust SQLite file.
 * Resets at 00:00 UTC, which is always 05:30 IST (Asia/Kolkata has no daylight saving time).
 */
object OpenRouterQuota {
    const val DAILY_LIMIT: Int = 50
    const val SECONDS_PER_DAY: Long = 86_400L
    val IST_ZONE: ZoneId = ZoneId.of("Asia/Kolkata")
    val UTC_ZONE: ZoneId = ZoneId.of("UTC")

    fun utcDay(epochSeconds: Long): Long = Math.floorDiv(epochSeconds, SECONDS_PER_DAY)

    fun nextResetEpochSeconds(epochSeconds: Long): Long =
        (utcDay(epochSeconds) + 1L) * SECONDS_PER_DAY

    fun formatResetTimeIst(epochSeconds: Long): String {
        val reset = Instant.ofEpochSecond(nextResetEpochSeconds(epochSeconds))
        val ist = DateTimeFormatter.ofPattern("HH:mm", java.util.Locale.US).withZone(IST_ZONE).format(reset)
        val utc = DateTimeFormatter.ofPattern("HH:mm", java.util.Locale.US).withZone(UTC_ZONE).format(reset)
        return "$ist IST ($utc UTC)"
    }
}

data class OpenRouterQuotaStatus(
    val used: Int,
    val limit: Int = OpenRouterQuota.DAILY_LIMIT,
    val providerLimitHit: Boolean = false,
    val nextResetEpochSeconds: Long
) {
    val remaining: Int
        get() = if (providerLimitHit) 0 else (limit - used).coerceAtLeast(0)

    val isLimitReached: Boolean
        get() = providerLimitHit || (limit > 0 && used >= limit)

    /** Route state for the native router, which enforces the daily limit. */
    fun routeStateJson(): String =
        org.json.JSONObject()
            .put("daily_requests_used", used.coerceAtLeast(0))
            .put("limit_reached_from_provider", providerLimitHit)
            .toString()
}

interface OpenRouterQuotaStore {
    fun status(nowEpochSeconds: Long): OpenRouterQuotaStatus
    fun recordRequest(nowEpochSeconds: Long): OpenRouterQuotaStatus
    fun markProviderLimitHit(nowEpochSeconds: Long): OpenRouterQuotaStatus
    fun clearProviderLimitFlag(nowEpochSeconds: Long)
}

class InMemoryOpenRouterQuotaStore : OpenRouterQuotaStore {
    private var day: Long = Long.MIN_VALUE
    private var used: Int = 0
    private var providerLimitHit: Boolean = false

    @Synchronized
    private fun rollover(nowEpochSeconds: Long) {
        val currentDay = OpenRouterQuota.utcDay(nowEpochSeconds)
        if (currentDay != day) {
            day = currentDay
            used = 0
            providerLimitHit = false
        }
    }

    @Synchronized
    override fun status(nowEpochSeconds: Long): OpenRouterQuotaStatus {
        rollover(nowEpochSeconds)
        return OpenRouterQuotaStatus(
            used = used,
            limit = OpenRouterQuota.DAILY_LIMIT,
            providerLimitHit = providerLimitHit,
            nextResetEpochSeconds = OpenRouterQuota.nextResetEpochSeconds(nowEpochSeconds)
        )
    }

    @Synchronized
    override fun recordRequest(nowEpochSeconds: Long): OpenRouterQuotaStatus {
        rollover(nowEpochSeconds)
        used = (used + 1).coerceAtMost(OpenRouterQuota.DAILY_LIMIT)
        return status(nowEpochSeconds)
    }

    @Synchronized
    override fun markProviderLimitHit(nowEpochSeconds: Long): OpenRouterQuotaStatus {
        rollover(nowEpochSeconds)
        providerLimitHit = true
        return status(nowEpochSeconds)
    }

    @Synchronized
    override fun clearProviderLimitFlag(nowEpochSeconds: Long) {
        rollover(nowEpochSeconds)
        providerLimitHit = false
    }
}

class SharedPrefsOpenRouterQuotaStore(context: Context) : OpenRouterQuotaStore {
    private val prefs = context.getSharedPreferences("wingman_openrouter_quota_v1", Context.MODE_PRIVATE)

    @Synchronized
    private fun readForDay(nowEpochSeconds: Long): Pair<Int, Boolean> {
        val currentDay = OpenRouterQuota.utcDay(nowEpochSeconds)
        val savedDay = prefs.getLong(KEY_UTC_DAY, Long.MIN_VALUE)
        return if (savedDay != currentDay) {
            0 to false
        } else {
            prefs.getInt(KEY_USED, 0).coerceIn(0, OpenRouterQuota.DAILY_LIMIT) to
                prefs.getBoolean(KEY_PROVIDER_LIMIT_HIT, false)
        }
    }

    @SuppressLint("UseKtx")
    @Synchronized
    private fun writeForDay(nowEpochSeconds: Long, used: Int, providerHit: Boolean) {
        prefs.edit()
            .putLong(KEY_UTC_DAY, OpenRouterQuota.utcDay(nowEpochSeconds))
            .putInt(KEY_USED, used.coerceIn(0, OpenRouterQuota.DAILY_LIMIT))
            .putBoolean(KEY_PROVIDER_LIMIT_HIT, providerHit)
            .commit()
    }

    @Synchronized
    override fun status(nowEpochSeconds: Long): OpenRouterQuotaStatus {
        val (used, hit) = readForDay(nowEpochSeconds)
        return OpenRouterQuotaStatus(
            used = used,
            limit = OpenRouterQuota.DAILY_LIMIT,
            providerLimitHit = hit,
            nextResetEpochSeconds = OpenRouterQuota.nextResetEpochSeconds(nowEpochSeconds)
        )
    }

    @Synchronized
    override fun recordRequest(nowEpochSeconds: Long): OpenRouterQuotaStatus {
        val (used, hit) = readForDay(nowEpochSeconds)
        val nextUsed = (used + 1).coerceAtMost(OpenRouterQuota.DAILY_LIMIT)
        writeForDay(nowEpochSeconds, nextUsed, hit)
        return status(nowEpochSeconds)
    }

    @Synchronized
    override fun markProviderLimitHit(nowEpochSeconds: Long): OpenRouterQuotaStatus {
        val (used, _) = readForDay(nowEpochSeconds)
        writeForDay(nowEpochSeconds, used, true)
        return status(nowEpochSeconds)
    }

    @Synchronized
    override fun clearProviderLimitFlag(nowEpochSeconds: Long) {
        val (used, _) = readForDay(nowEpochSeconds)
        writeForDay(nowEpochSeconds, used, false)
    }

    private companion object {
        const val KEY_UTC_DAY = "utc_day"
        const val KEY_USED = "used"
        const val KEY_PROVIDER_LIMIT_HIT = "provider_limit_hit"
    }
}
