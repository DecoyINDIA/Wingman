package io.wingman.app.ui

import android.Manifest
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings as AndroidSettings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import io.wingman.app.BuildConfig
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel
import io.wingman.app.background.ReminderNotifications
import io.wingman.app.core.Settings
import io.wingman.app.core.formatBriefMinutes
import io.wingman.app.core.normalizeBriefLanguage
import java.time.LocalDate
import java.time.ZoneId

@OptIn(ExperimentalLayoutApi::class)
@Composable fun SettingsScreen(state: WingmanState, vm: WingmanViewModel, onBack: () -> Unit) {
    val p = Wingman.palette
    val context = LocalContext.current
    val uriHandler = LocalUriHandler.current
    val settings = state.snapshot?.settings ?: return
    val companion = state.snapshot.companion ?: return
    var identityOpen by remember { mutableStateOf(false) }
    var scheduleOpen by remember { mutableStateOf(false) }
    var disconnectPrompt by remember { mutableStateOf(false) }
    var notificationDenied by remember { mutableStateOf(false) }
    var consent by remember { mutableStateOf(false) }
    var protocol by rememberSaveable { mutableStateOf("open_router") }
    var endpoint by rememberSaveable { mutableStateOf("https://openrouter.ai/api/v1") }
    // An API key is deliberately NOT saveable; it must not enter Activity saved-state bundles.
    var apiKey by remember { mutableStateOf("") }
    var modelSearch by remember { mutableStateOf("") }
    val exportLauncher = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/json")) { uri ->
        uri?.let(vm::exportTo)
    }
    val notifications = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { allowed ->
        notificationDenied = !allowed
        vm.updateSettings(settings.copy(proactiveEnabled = allowed))
    }
    DisposableEffect(Unit) { onDispose { vm.resetProviderSetup() } }
    LaunchedEffect(state.connected) { if (state.connected) { apiKey = ""; consent = false } }
    LaunchedEffect(companion.version) { identityOpen = false }
    val setupLocked = state.discovering || state.busy

    Column(Modifier.fillMaxSize().imePadding()) {
        Row(Modifier.fillMaxWidth().padding(start = Space.xs, end = Space.margin, top = Space.m, bottom = Space.xs),
            verticalAlignment = Alignment.CenterVertically) {
            GlyphButton(Glyphs.Back, "Back", onBack)
            ScreenTitle("Settings", Modifier.padding(start = Space.xs))
        }
        LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(start = Space.margin, end = Space.margin, top = Space.s, bottom = Space.xxl),
            verticalArrangement = Arrangement.spacedBy(Space.m)) {
            item {
                Row(Modifier.fillMaxWidth().background(p.stone, MaterialTheme.shapes.medium).padding(Space.l),
                    verticalAlignment = Alignment.Top, horizontalArrangement = Arrangement.spacedBy(Space.l)) {
                    PairMark(Modifier.padding(top = Space.xs).size(52.dp), if (state.connected && settings.remoteAiEnabled) Presence.Resting else Presence.Away)
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(companion.name, style = MaterialTheme.typography.headlineSmall, color = p.ink,
                            maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Fine(companion.personality, color = p.inkMuted)
                        QuietAction("Edit companion", { identityOpen = true }, Modifier.offset(x = (-12).dp), enabled = !state.busy, color = p.sageInk)
                    }
                }
            }

            item { Group("AI provider") }
            if (state.connectionLocked) item { Panel {
                Text("The saved key needs reconnecting.", style = MaterialTheme.typography.titleMedium, color = p.ink)
                Muted("Android couldn’t unlock the stored credential. Your companion and memories are unaffected.")
                StoneAction("Reset saved connection", { disconnectPrompt = true }, enabled = !state.busy)
            } }
            if (state.connected) item {
                Panel {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.s)) {
                        StatusDot(p.sage)
                        Text("Connected", style = MaterialTheme.typography.titleMedium, color = p.ink)
                    }
                    Text(state.connectionModel, style = MaterialTheme.typography.bodyMedium.copy(fontFeatureSettings = "tnum"), color = p.inkMuted)
                    Fine("Your key is encrypted with Android Keystore. Your companion, history and memory belong to Wingman, not the provider.")
                    Hairline()
                    SettingToggle("Cloud AI", "Send your messages, and relevant memories you allow, to this provider so it can reply.",
                        settings.remoteAiEnabled, enabled = !state.busy && !state.sending) {
                        vm.updateSettings(settings.copy(remoteAiEnabled = it))
                    }
                    StoneAction("Disconnect provider", { disconnectPrompt = true }, enabled = !state.busy)
                }
            } else {
                item { Muted("Bring your own API key. OpenRouter works today, and only models it lists at zero cost for both input and output can be used. A provider may still refuse a request.") }
                item {
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(Space.s)) {
                        Choice("OpenRouter", protocol == "open_router", {
                            protocol = "open_router"; endpoint = "https://openrouter.ai/api/v1"; apiKey = ""; vm.resetProviderSetup()
                        }, enabled = !setupLocked)
                        Choice("Custom endpoint", protocol == "open_ai_compatible", {
                            protocol = "open_ai_compatible"; endpoint = ""; apiKey = ""; vm.resetProviderSetup()
                        }, enabled = !setupLocked)
                    }
                }
                if (protocol == "open_ai_compatible") {
                    item { Fine("A custom endpoint can list its models, but conversation stays blocked until Wingman can verify its pricing and data use.") }
                    item { WingmanField(endpoint, { endpoint = it.take(2048); vm.resetProviderSetup() }, "HTTPS API base URL",
                        placeholder = "https://provider.example/v1", singleLine = true, enabled = !setupLocked,
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri)) }
                }
                item { WingmanField(apiKey, { apiKey = it.take(16384); vm.resetProviderSetup() }, "API key",
                    visualTransformation = PasswordVisualTransformation(), singleLine = true, enabled = !setupLocked,
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, autoCorrectEnabled = false)) }
                item {
                    Column {
                        SettingToggle("I understand what is shared",
                            "Checking sends this key to the address above. Once a model is connected, your messages and relevant memories you allow go to that provider and its model host. Review their terms.",
                            consent, enabled = !setupLocked) { consent = it }
                        if (protocol == "open_router") QuietAction("Create or manage an OpenRouter key",
                            { uriHandler.openUri("https://openrouter.ai/settings/keys") }, Modifier.offset(x = (-12).dp), color = p.sageInk)
                    }
                }
                item {
                    PrimaryAction(if (state.discovering) "Checking connection" else if (protocol == "open_router") "Validate key & discover models" else "Discover models",
                        { vm.discover(protocol, endpoint, apiKey, consent) },
                        enabled = consent && apiKey.isNotBlank() && endpoint.isNotBlank() && !state.busy, working = state.discovering, fill = true)
                }
                if (state.models.isNotEmpty()) {
                    val eligible = state.models.filter {
                        it.price == "verified_zero" && it.text && it.streaming &&
                            (it.id.contains(modelSearch, true) || it.name.contains(modelSearch, true))
                    }
                    item {
                        Column(verticalArrangement = Arrangement.spacedBy(Space.s)) {
                            SectionLabel("Choose a model", Modifier.padding(top = Space.m))
                            WingmanField(modelSearch, { modelSearch = it }, "Find a free model", singleLine = true, leading = Glyphs.Search)
                            Fine("Only zero-price streaming text models are listed. Pricing is checked again before every reply.")
                        }
                    }
                    if (eligible.isEmpty()) item { Muted("No free model matches. Paid and unknown-price models are unavailable.") }
                    if (eligible.isNotEmpty() && !consent) item { Fine("Turn on “I understand what is shared” to choose a model.", color = p.inkMuted) }
                    items(eligible.take(30), key = { it.id }) { model ->
                        Row(Modifier.fillMaxWidth().alpha(if (consent) 1f else .5f).background(p.raised, MaterialTheme.shapes.small)
                            .clickable(enabled = !state.busy && consent, role = Role.Button) { vm.connect(model) }
                            .padding(horizontal = Space.l, vertical = Space.m), verticalAlignment = Alignment.CenterVertically) {
                            Column(Modifier.weight(1f)) {
                                Text(model.name, style = MaterialTheme.typography.titleMedium, color = p.ink)
                                Fine(model.id)
                            }
                            Text("Use this model", style = MaterialTheme.typography.labelMedium, color = p.sageInk)
                        }
                    }
                    if (eligible.size > 30) item { Fine("Showing 30 matches. Search to find another.") }
                }
            }
            item { Fine("Free-only by design: paid and unknown-price replies are blocked, and Wingman never switches provider on its own.") }

            item { Group("Memory and privacy") }
            item { Panel {
                SettingToggle("Use saved memories", "Include relevant memories in conversations while Cloud AI is on.",
                    settings.memoryEnabled, enabled = !state.busy) { vm.updateSettings(settings.copy(memoryEnabled = it)) }
                Fine("Memories marked Private are never included. Anything you type in chat still goes to your provider while Cloud AI is on.")
                Hairline()
                Fine("Your companion, conversations, memories and reminders live in this app’s private storage, protected by Android device encryption. The database itself isn’t separately encrypted, and device backup is off.")
                StoneAction("Export my data", { exportLauncher.launch("wingman-export-" + LocalDate.now() + ".json") }, enabled = !state.busy)
                Fine("The export is readable JSON containing private data. API keys are left out. To erase everything, clear the app’s storage in Android settings.")
                QuietAction("Open Android app settings", {
                    context.startActivity(Intent(AndroidSettings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", context.packageName, null)))
                }, Modifier.offset(x = (-12).dp), color = p.sageInk)
            } }

            item { Group("Reminders") }
            item { Panel {
                SettingToggle("Reminder notifications", "Alert you when a reminder you scheduled comes due. Quiet hours and your daily limit apply.",
                    settings.proactiveEnabled, enabled = !state.busy) { enabled ->
                    if (enabled && Build.VERSION.SDK_INT >= 33 && !ReminderNotifications.permitted(context)) {
                        notifications.launch(Manifest.permission.POST_NOTIFICATIONS)
                    } else vm.updateSettings(settings.copy(proactiveEnabled = enabled))
                }
                if (notificationDenied || (settings.proactiveEnabled && !ReminderNotifications.permitted(context))) {
                    Fine("Android is blocking notifications for Wingman. Reminder results stay in Activity.", color = p.danger)
                    QuietAction("Open Android notification settings", {
                        context.startActivity(Intent(AndroidSettings.ACTION_APP_NOTIFICATION_SETTINGS)
                            .putExtra(AndroidSettings.EXTRA_APP_PACKAGE, context.packageName))
                    }, Modifier.offset(x = (-12).dp), color = p.sageInk)
                }
                Hairline()
                Row(Modifier.fillMaxWidth().clickable(enabled = !state.busy, role = Role.Button) { scheduleOpen = true }.padding(vertical = Space.xs),
                    verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(if (settings.quietStart == settings.quietEnd) "Quiet hours off" else
                            "Quiet " + hour(settings.quietStart) + "–" + hour(settings.quietEnd), style = MaterialTheme.typography.titleMedium, color = p.ink)
                        Fine(settings.timezone + " · at most " + settings.dailyLimit + " a day")
                    }
                    Text("Adjust", style = MaterialTheme.typography.labelMedium, color = p.sageInk)
                }
            } }

            item { Group("Daily brief") }
            item { DailyBriefSettingsPanel(settings, state.busy, vm::updateSettings) }

            item { Group("What runs where") }
            item { Fine("This build runs reminders on this phone. Cloud execution, sync, proactive research, connected apps, voice and attachments aren’t available yet.") }
            item { Fine("Wingman " + BuildConfig.VERSION_NAME, Modifier.padding(top = Space.l), color = p.inkMuted) }
        }
    }
    if (identityOpen) CompanionEditor(companion.name, companion.personality, companion.instructions, state.busy, { identityOpen = false }) { name, personality, instructions ->
        vm.createCompanion(name, personality, instructions)
    }
    if (scheduleOpen) NotificationEditor(settings, { scheduleOpen = false }) { updated -> vm.updateSettings(updated); scheduleOpen = false }
    if (disconnectPrompt) WingmanDialog("Disconnect this provider?", { disconnectPrompt = false },
        confirm = { QuietAction("Disconnect", { vm.disconnect(); disconnectPrompt = false }, color = p.danger) },
        dismiss = { QuietAction("Keep connected", { disconnectPrompt = false }) }) {
        Text("Any reply in progress stops and the saved key is removed from this phone. Your companion, conversations and memories stay.",
            style = MaterialTheme.typography.bodyMedium)
    }
}

private fun hour(h: Int) = h.toString().padStart(2, '0') + ":00"

@Composable internal fun Group(title: String) {
    Text(title, Modifier.padding(top = Space.l).semantics { heading() }, style = MaterialTheme.typography.headlineSmall, color = Wingman.palette.ink)
}

@Composable private fun CompanionEditor(
    initialName: String, initialPersonality: String, initialInstructions: String, busy: Boolean,
    dismiss: () -> Unit, save: (String, String, String) -> Unit
) {
    var name by remember { mutableStateOf(initialName) }
    var personality by remember { mutableStateOf(initialPersonality) }
    var instructions by remember { mutableStateOf(initialInstructions) }
    WingmanDialog("Your companion", { if (!busy) dismiss() },
        confirm = { QuietAction(if (busy) "Saving…" else "Save", { save(name, personality, instructions) },
            enabled = name.isNotBlank() && personality.isNotBlank() && !busy) },
        dismiss = { QuietAction("Cancel", dismiss, enabled = !busy, color = Wingman.palette.inkMuted) }) {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.m)) {
            WingmanField(name, { name = it.take(80) }, "Name", singleLine = true)
            WingmanField(personality, { personality = it.take(500) }, "Personality", minLines = 2)
            WingmanField(instructions, { instructions = it.take(4000) }, "Permanent instructions", minLines = 3)
        }
    }
}

@Composable private fun NotificationEditor(settings: Settings, dismiss: () -> Unit, save: (Settings) -> Unit) {
    var start by remember { mutableStateOf(settings.quietStart.toString()) }
    var end by remember { mutableStateOf(settings.quietEnd.toString()) }
    var limit by remember { mutableStateOf(settings.dailyLimit.toString()) }
    var timezone by remember { mutableStateOf(settings.timezone) }
    val valid = start.toIntOrNull() in 0..23 && end.toIntOrNull() in 0..23 &&
        limit.toIntOrNull() in 0..100 && timezone in ZoneId.getAvailableZoneIds()
    val number = KeyboardOptions(keyboardType = KeyboardType.Number)
    WingmanDialog("Notification preferences", dismiss,
        confirm = { QuietAction("Save", {
            save(settings.copy(quietStart = start.toInt(), quietEnd = end.toInt(), dailyLimit = limit.toInt(), timezone = timezone))
        }, enabled = valid) },
        dismiss = { QuietAction("Cancel", dismiss, color = Wingman.palette.inkMuted) }) {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.m)) {
            Fine("Hours run from 0 to 23. Set start and end to the same hour to turn quiet hours off. Existing reminders keep the time zone they were made in.")
            Row(horizontalArrangement = Arrangement.spacedBy(Space.s)) {
                WingmanField(start, { start = it.filter(Char::isDigit).take(2) }, "Quiet from", Modifier.weight(1f), singleLine = true, keyboardOptions = number)
                WingmanField(end, { end = it.filter(Char::isDigit).take(2) }, "Until", Modifier.weight(1f), singleLine = true, keyboardOptions = number)
            }
            WingmanField(limit, { limit = it.filter(Char::isDigit).take(3) }, "Most notifications per day", singleLine = true, keyboardOptions = number)
            WingmanField(timezone, { timezone = it }, "Time zone", singleLine = true, supporting = "IANA name, for example Asia/Kolkata")
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable internal fun DailyBriefSettingsPanel(
    settings: Settings,
    busy: Boolean,
    onUpdateSettings: (Settings) -> Unit
) {
    val p = Wingman.palette
    var briefTimeOpen by remember { mutableStateOf(false) }
    val normalizedLanguage = normalizeBriefLanguage(settings.language)
    Panel {
        SettingToggle(
            "Enable daily brief",
            "Summarize today’s reminders, blocked alerts, paused tasks and completed work on this phone. Uses no AI or network.",
            settings.briefEnabled,
            enabled = !busy
        ) { enabled ->
            onUpdateSettings(settings.copy(briefEnabled = enabled))
        }
        Hairline()
        Row(
            Modifier
                .fillMaxWidth()
                .heightIn(min = Space.touch)
                .clickable(enabled = !busy, role = Role.Button) { briefTimeOpen = true }
                .padding(vertical = Space.xs),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(
                    "Brief time · " + formatBriefMinutes(settings.briefTimeMinutes),
                    style = MaterialTheme.typography.titleMedium.copy(fontFeatureSettings = "tnum"),
                    color = p.ink
                )
                Fine(settings.timezone + " · once per local day, respecting quiet hours")
            }
            Text("Adjust", style = MaterialTheme.typography.labelMedium, color = p.sageInk)
        }
        Hairline()
        Column(verticalArrangement = Arrangement.spacedBy(Space.s)) {
            Text("Brief language", style = MaterialTheme.typography.titleMedium, color = p.ink)
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(Space.s),
                verticalArrangement = Arrangement.spacedBy(Space.xs)
            ) {
                Choice("English", normalizedLanguage == "en", {
                    onUpdateSettings(settings.copy(language = "en"))
                }, enabled = !busy)
                Choice("हिन्दी", normalizedLanguage == "hi", {
                    onUpdateSettings(settings.copy(language = "hi"))
                }, enabled = !busy)
                Choice("Hinglish", normalizedLanguage == "hinglish", {
                    onUpdateSettings(settings.copy(language = "hinglish"))
                }, enabled = !busy)
            }
            Fine("Used for daily brief headings and status labels. The brief card stays available on Companion even if notifications are off.")
        }
    }
    if (briefTimeOpen) {
        BriefTimeEditor(settings, { briefTimeOpen = false }) { minutes ->
            onUpdateSettings(settings.copy(briefTimeMinutes = minutes))
            briefTimeOpen = false
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable internal fun BriefTimeEditor(
    settings: Settings,
    dismiss: () -> Unit,
    save: (Int) -> Unit
) {
    val initialMinutes = settings.briefTimeMinutes.coerceIn(0, 24 * 60 - 1)
    var hourText by remember(initialMinutes) { mutableStateOf((initialMinutes / 60).toString().padStart(2, '0')) }
    var minuteText by remember(initialMinutes) { mutableStateOf((initialMinutes % 60).toString().padStart(2, '0')) }
    val hour = hourText.toIntOrNull()
    val minute = minuteText.toIntOrNull()
    val valid = hour in 0..23 && minute in 0..59
    val number = KeyboardOptions(keyboardType = KeyboardType.Number)
    val selectedMinutes = if (valid) hour!! * 60 + minute!! else -1
    val presets = listOf(7 * 60 to "07:00", 8 * 60 to "08:00", 9 * 60 to "09:00", 20 * 60 to "20:00")
    WingmanDialog(
        "Daily brief time",
        dismiss,
        confirm = {
            QuietAction("Save", { save(hour!! * 60 + minute!!) }, enabled = valid)
        },
        dismiss = {
            QuietAction("Cancel", dismiss, color = Wingman.palette.inkMuted)
        }
    ) {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.m)) {
            Fine("Choose the local wall time for your daily brief in " + settings.timezone + ". If nothing is due, no brief is posted.")
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(Space.s),
                verticalArrangement = Arrangement.spacedBy(Space.xs)
            ) {
                presets.forEach { (presetMinutes, label) ->
                    Choice(label, selectedMinutes == presetMinutes, {
                        hourText = (presetMinutes / 60).toString().padStart(2, '0')
                        minuteText = (presetMinutes % 60).toString().padStart(2, '0')
                    })
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(Space.s)) {
                WingmanField(hourText, { hourText = it.filter(Char::isDigit).take(2) }, "Hour (0–23)", Modifier.weight(1f), singleLine = true, keyboardOptions = number)
                WingmanField(minuteText, { minuteText = it.filter(Char::isDigit).take(2) }, "Minute (0–59)", Modifier.weight(1f), singleLine = true, keyboardOptions = number)
            }
        }
    }
}
