package io.wingman.app.core

import android.content.Context
import android.content.Intent
import android.os.Build
import io.wingman.app.BuildConfig

data class DiagnosticsReportInput(
    val appVersionName: String,
    val appVersionCode: Int,
    val androidRelease: String,
    val sdkInt: Int,
    val manufacturer: String,
    val model: String,
    val detectedVendor: OemVendor,
    val notificationsEnabled: Boolean,
    val notificationBlockedReason: String?,
    val exactAlarmsAllowed: Boolean,
    val ignoringBatteryOptimizations: Boolean,
    val coreDiagnostics: RedactedDiagnosticsSummary
)

object DiagnosticsReport {
    private val ALLOWED_REASON_CODES = setOf(
        "post_notifications_denied",
        "notifications_disabled",
        "channel_blocked",
        "security_exception",
        "proactive_disabled",
        "permission_denied",
        "notifications_blocked",
        "unknown"
    )

    fun sanitizeCode(raw: String?): String {
        val normalized = raw?.trim()?.lowercase().orEmpty()
        return if (normalized in ALLOWED_REASON_CODES) normalized else "none"
    }

    private fun sanitizeDeviceLabel(raw: String, maxLen: Int = 48): String =
        raw.replace(Regex("[\\r\\n\\t\\u0000-\\u001F]"), " ")
            .trim()
            .take(maxLen)
            .ifEmpty { "unknown" }

    fun fromDeviceAndCore(
        context: Context,
        notificationsEnabled: Boolean,
        notificationBlockedReason: String?,
        exactAlarmsAllowed: Boolean,
        ignoringBatteryOptimizations: Boolean,
        coreDiagnostics: RedactedDiagnosticsSummary
    ): DiagnosticsReportInput {
        val manufacturer = Build.MANUFACTURER.orEmpty()
        val model = Build.MODEL.orEmpty()
        return DiagnosticsReportInput(
            appVersionName = BuildConfig.VERSION_NAME,
            appVersionCode = BuildConfig.VERSION_CODE,
            androidRelease = Build.VERSION.RELEASE.orEmpty(),
            sdkInt = Build.VERSION.SDK_INT,
            manufacturer = manufacturer,
            model = model,
            detectedVendor = OemGuidance.detectVendor(manufacturer, Build.BRAND.orEmpty()),
            notificationsEnabled = notificationsEnabled,
            notificationBlockedReason = notificationBlockedReason,
            exactAlarmsAllowed = exactAlarmsAllowed,
            ignoringBatteryOptimizations = ignoringBatteryOptimizations,
            coreDiagnostics = coreDiagnostics
        )
    }

    /**
     * Build a strictly redacted diagnostics summary (D30).
     * Never includes conversations, memories, companion identity, keys, or reminder text.
     */
    fun buildRedactedReport(input: DiagnosticsReportInput): String {
        val health = input.coreDiagnostics.reminderHealth
        val vendorName = OemGuidance.guidanceFor(input.detectedVendor).vendorDisplayName
        val latenessSummary = if (health.latenessSampleCount == 0L) {
            "samples=0"
        } else {
            "samples=${health.latenessSampleCount}, <=2m=${health.within2mCount}, 2-15m=${health.within15mCount}, >15m=${health.over15mCount}, last=${health.lastLatenessSeconds ?: -1}s, max=${health.maxLatenessSeconds ?: -1}s, avg=${health.avgLatenessSeconds ?: -1}s"
        }
        return buildString {
            appendLine("Wingman Diagnostics Report (Redacted)")
            appendLine("Scope: Local device counters and permission states only. No conversations, memories, keys, or reminder text are included.")
            appendLine()
            appendLine("App: ${sanitizeDeviceLabel(input.appVersionName, 40)} (code ${input.appVersionCode})")
            appendLine("Core: ${sanitizeDeviceLabel(input.coreDiagnostics.coreVersion, 32)} (schema v${input.coreDiagnostics.schemaVersion})")
            appendLine("Device: ${sanitizeDeviceLabel(input.manufacturer)} ${sanitizeDeviceLabel(input.model)} (profile: $vendorName)")
            appendLine("Android: ${sanitizeDeviceLabel(input.androidRelease, 24)} (SDK ${input.sdkInt})")
            appendLine()
            appendLine("Reminder Permissions & Policy:")
            appendLine("- Notifications enabled: ${yesNo(input.notificationsEnabled)} (reason: ${sanitizeCode(input.notificationBlockedReason)})")
            appendLine("- Exact alarms allowed: ${yesNo(input.exactAlarmsAllowed)}")
            appendLine("- Battery optimization unrestricted: ${yesNo(input.ignoringBatteryOptimizations)}")
            appendLine("- Proactive notifications setting: ${onOff(input.coreDiagnostics.proactiveEnabled)}")
            appendLine("- Daily notification limit: ${input.coreDiagnostics.dailyNotificationLimit}")
            appendLine("- Quiet hours configured: ${yesNo(input.coreDiagnostics.quietHoursConfigured)}")
            appendLine("- Daily brief enabled: ${yesNo(input.coreDiagnostics.briefEnabled)}")
            appendLine()
            appendLine("Reminder Health Counters (this phone only):")
            appendLine("- Active reminders: ${health.activeReminderCount}")
            appendLine("- Pending notifications: ${health.pendingNotificationCount}")
            appendLine("- Delivered notifications: ${health.postedCount}")
            appendLine("- Blocked notifications: ${health.blockedCount} (last reason: ${sanitizeCode(health.lastBlockedReason)})")
            appendLine("- Policy-suppressed notifications: ${health.suppressedCount}")
            appendLine("- Delivery lateness: $latenessSummary")
            appendLine()
            appendLine("Store Totals (counts only):")
            appendLine("- Conversations: ${input.coreDiagnostics.conversationCount}")
            appendLine("- Memories: ${input.coreDiagnostics.memoryCount}")
            appendLine("- Remote AI enabled: ${yesNo(input.coreDiagnostics.remoteAiEnabled)} (free-only: ${yesNo(input.coreDiagnostics.freeOnly)})")
        }.trimEnd()
    }

    fun launchShareSheet(context: Context, reportText: String): Boolean {
        val sendIntent = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_SUBJECT, "Wingman diagnostics report (redacted)")
            putExtra(Intent.EXTRA_TEXT, reportText)
        }
        val chooser = Intent.createChooser(sendIntent, "Send redacted diagnostics")
        return OemGuidance.launchFirstResolvable(context, listOf(chooser, sendIntent))
    }

    private fun yesNo(value: Boolean) = if (value) "yes" else "no"
    private fun onOff(value: Boolean) = if (value) "on" else "off"
}
