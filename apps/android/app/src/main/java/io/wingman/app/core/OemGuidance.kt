package io.wingman.app.core

import android.app.AlarmManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.PowerManager
import android.provider.Settings

enum class OemVendor {
    VIVO_IQOO,
    OPPO_REALME_ONEPLUS,
    XIAOMI_REDMI_POCO,
    SAMSUNG,
    GENERIC
}

data class OemGuidanceInfo(
    val vendor: OemVendor,
    val vendorDisplayName: String,
    val summary: String,
    val steps: List<String>,
    val candidateActivities: List<Pair<String, String>>
)

object OemGuidance {
    fun detectVendor(
        manufacturer: String = Build.MANUFACTURER.orEmpty(),
        brand: String = Build.BRAND.orEmpty()
    ): OemVendor {
        val combined = "${manufacturer.trim()} ${brand.trim()}".lowercase()
        return when {
            combined.contains("vivo") || combined.contains("iqoo") -> OemVendor.VIVO_IQOO
            combined.contains("oppo") || combined.contains("realme") || combined.contains("oneplus") ->
                OemVendor.OPPO_REALME_ONEPLUS
            combined.contains("xiaomi") || combined.contains("redmi") || combined.contains("poco") ->
                OemVendor.XIAOMI_REDMI_POCO
            combined.contains("samsung") -> OemVendor.SAMSUNG
            else -> OemVendor.GENERIC
        }
    }

    fun guidanceFor(vendor: OemVendor = detectVendor()): OemGuidanceInfo = when (vendor) {
        OemVendor.VIVO_IQOO -> OemGuidanceInfo(
            vendor = vendor,
            vendorDisplayName = "vivo / iQOO",
            summary = "FuntouchOS / OriginOS stops background reminders unless high background power usage and autostart are allowed.",
            steps = listOf(
                "Open Battery -> Background power consumption management -> choose Wingman -> allow High background power usage.",
                "In iManager / Settings -> App management -> Autostart -> enable Wingman."
            ),
            candidateActivities = listOf(
                "com.iqoo.secure" to "com.iqoo.secure.ui.phoneoptimize.BgStartUpManager",
                "com.iqoo.secure" to "com.iqoo.secure.ui.phoneoptimize.AddWhiteListActivity",
                "com.vivo.permissionmanager" to "com.vivo.permissionmanager.activity.BgStartUpManagerActivity",
                "com.vivo.permissionmanager" to "com.vivo.permissionmanager.activity.PurviewTabActivity"
            )
        )
        OemVendor.OPPO_REALME_ONEPLUS -> OemGuidanceInfo(
            vendor = vendor,
            vendorDisplayName = "OPPO / Realme / OnePlus",
            summary = "ColorOS / realme UI / OxygenOS pauses background alarms unless background activity and auto-launch are turned on.",
            steps = listOf(
                "Open App info -> Battery usage -> turn on Allow background activity (and Allow foreground activity if shown).",
                "Enable Auto launch / Autostart for Wingman if listed in Battery or App management."
            ),
            candidateActivities = listOf(
                "com.oplus.safecenter" to "com.oplus.safecenter.permission.startup.StartupAppListActivity",
                "com.coloros.safecenter" to "com.coloros.safecenter.permission.startup.StartupAppListActivity",
                "com.coloros.safecenter" to "com.coloros.safecenter.startupapp.StartupAppListActivity",
                "com.oppo.safe" to "com.oppo.safe.permission.startup.StartupAppListActivity"
            )
        )
        OemVendor.XIAOMI_REDMI_POCO -> OemGuidanceInfo(
            vendor = vendor,
            vendorDisplayName = "Xiaomi / Redmi / POCO",
            summary = "MIUI / HyperOS restricts background alarms by default unless Autostart is on and Battery saver is set to No restrictions.",
            steps = listOf(
                "Open App info -> Autostart -> turn on Autostart for Wingman.",
                "Open App info -> Battery saver -> choose No restrictions."
            ),
            candidateActivities = listOf(
                "com.miui.securitycenter" to "com.miui.permcenter.autostart.AutoStartManagementActivity",
                "com.miui.powerkeeper" to "com.miui.powerkeeper.ui.HiddenAppsConfigActivity"
            )
        )
        OemVendor.SAMSUNG -> OemGuidanceInfo(
            vendor = vendor,
            vendorDisplayName = "Samsung",
            summary = "One UI moves quiet apps into Sleeping or Deep sleeping apps, which delays or cancels scheduled reminders.",
            steps = listOf(
                "Open App info -> Battery -> choose Unrestricted.",
                "In Device care -> Battery -> Background usage limits, make sure Wingman is not in Sleeping or Deep sleeping apps."
            ),
            candidateActivities = listOf(
                "com.samsung.android.lool" to "com.samsung.android.sm.battery.ui.BatteryActivity",
                "com.samsung.android.sm" to "com.samsung.android.sm.battery.ui.BatteryActivity"
            )
        )
        OemVendor.GENERIC -> OemGuidanceInfo(
            vendor = vendor,
            vendorDisplayName = "Android",
            summary = "Battery optimization can delay reminders while the phone is idle or in Doze.",
            steps = listOf(
                "Open App info -> App battery usage -> allow unrestricted background usage for Wingman."
            ),
            candidateActivities = emptyList()
        )
    }

    fun isIgnoringBatteryOptimizations(context: Context): Boolean = runCatching {
        context.getSystemService(PowerManager::class.java)
            ?.isIgnoringBatteryOptimizations(context.packageName) == true
    }.getOrDefault(false)

    fun canScheduleExactAlarms(context: Context): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.S ||
            runCatching {
                context.getSystemService(AlarmManager::class.java)?.canScheduleExactAlarms() == true
            }.getOrDefault(false)

    fun openNotificationSettings(context: Context): Boolean {
        val intents = listOf(
            Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
                .putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName),
            appDetailsIntent(context)
        )
        return launchFirstResolvable(context, intents)
    }

    fun openExactAlarmSettings(context: Context): Boolean {
        val intents = buildList {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                add(
                    Intent(
                        Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM,
                        Uri.fromParts("package", context.packageName, null)
                    )
                )
            }
            add(appDetailsIntent(context))
        }
        return launchFirstResolvable(context, intents)
    }

    fun openBatteryOptimizationSettings(context: Context): Boolean {
        val intents = listOf(
            Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS),
            appDetailsIntent(context)
        )
        return launchFirstResolvable(context, intents)
    }

    fun openOemAutostartOrBatterySettings(
        context: Context,
        vendor: OemVendor = detectVendor()
    ): Boolean {
        val guidance = guidanceFor(vendor)
        val intents = buildList {
            guidance.candidateActivities.forEach { (pkg, cls) ->
                add(Intent().setComponent(ComponentName(pkg, cls)))
            }
            add(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS))
            add(appDetailsIntent(context))
        }
        return launchFirstResolvable(context, intents)
    }

    private fun appDetailsIntent(context: Context): Intent =
        Intent(
            Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
            Uri.fromParts("package", context.packageName, null)
        )

    internal fun launchFirstResolvable(
        context: Context,
        candidates: List<Intent>,
        canResolve: (Intent) -> Boolean = { intent ->
            runCatching {
                context.packageManager.resolveActivity(intent, PackageManager.MATCH_DEFAULT_ONLY) != null
            }.getOrDefault(false)
        },
        starter: (Intent) -> Unit = { intent ->
            val launchIntent = Intent(intent).apply {
                if (context !is android.app.Activity) {
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                }
            }
            context.startActivity(launchIntent)
        }
    ): Boolean {
        for (candidate in candidates) {
            if (!canResolve(candidate)) continue
            val launched = runCatching { starter(candidate) }.isSuccess
            if (launched) return true
        }
        return false
    }
}
