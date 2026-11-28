package io.wingman.app.ui

import android.Manifest
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings as AndroidSettings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import io.wingman.app.BuildConfig
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel
import io.wingman.app.background.ReminderNotifications
import io.wingman.app.core.Settings
import java.time.LocalDate
import java.time.ZoneId

@OptIn(ExperimentalLayoutApi::class)
@Composable fun SettingsScreen(state: WingmanState, vm: WingmanViewModel, mark: Modifier) {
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
    LazyColumn(Modifier.fillMaxSize().imePadding(), contentPadding = PaddingValues(24.dp),
        verticalArrangement = Arrangement.spacedBy(22.dp)) {
        item { PageHeading("Your companion", "Manage identity, AI access and what stays on this device.") }
        item { PresenceBand(companion.name, state.connected && settings.remoteAiEnabled, mark) }
        item { Panel {
            Text("Identity", style = MaterialTheme.typography.titleLarge)
            Muted(companion.personality)
            TextButton(onClick = { identityOpen = true }, enabled = !state.busy) { Text("Edit companion") }
        } }
        item { SectionTitle("AI connection") }
        if (state.connectionLocked) item { Panel {
            Text("The saved key needs reconnecting.", style = MaterialTheme.typography.titleMedium)
            Muted("Android could not unlock this credential. Your companion and memories are unaffected.")
            OutlinedButton(onClick = { disconnectPrompt = true }, enabled = !state.busy) { Text("Reset saved connection") }
        } }
        if (state.connected) item {
            Panel {
                Text("Connected", style = MaterialTheme.typography.titleMedium, color = MaterialTheme.colorScheme.primary)
                Text(state.connectionModel, style = MaterialTheme.typography.bodyLarge)
                Muted("Your key is encrypted with Android Keystore. Wingman owns your identity, history and memory.")
                SettingToggle("Cloud AI", "Send your conversation and relevant permitted memories to your selected provider.",
                    settings.remoteAiEnabled, enabled = !state.busy && !state.sending) {
                    vm.updateSettings(settings.copy(remoteAiEnabled = it))
                }
                OutlinedButton(onClick = { disconnectPrompt = true }, enabled = !state.busy) { Text("Disconnect provider") }
            }
        } else {
            item { Muted("Use your own API key. OpenRouter is the initial eligible route. Only models whose current catalog lists zero input and output prices can be used; the provider may still refuse a request.") }
            item {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FilterChip(protocol == "open_router", {
                        protocol = "open_router"; endpoint = "https://openrouter.ai/api/v1"; apiKey = ""; vm.resetProviderSetup()
                    }, label = { Text("OpenRouter") }, enabled = !state.discovering && !state.busy)
                    FilterChip(protocol == "open_ai_compatible", {
                        protocol = "open_ai_compatible"; endpoint = ""; apiKey = ""; vm.resetProviderSetup()
                    }, label = { Text("Custom endpoint") }, enabled = !state.discovering && !state.busy)
                }
            }
            if (protocol == "open_ai_compatible") {
                item { Muted("Custom endpoint model discovery is available. Conversation is blocked until trustworthy pricing and data-use support are implemented for that provider.") }
                item { OutlinedTextField(endpoint, { endpoint = it.take(2048); vm.resetProviderSetup() },
                    label = { Text("HTTPS API base URL") }, placeholder = { Text("https://provider.example/v1") },
                    modifier = Modifier.fillMaxWidth(), singleLine = true, enabled = !state.discovering && !state.busy,
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri)) }
            }
            item { OutlinedTextField(apiKey, { apiKey = it.take(16384); vm.resetProviderSetup() },
                label = { Text("API key") }, visualTransformation = PasswordVisualTransformation(),
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, autoCorrectEnabled = false),
                modifier = Modifier.fillMaxWidth(), singleLine = true, enabled = !state.discovering && !state.busy) }
            item {
                SettingToggle("I understand what is shared",
                    "Discovery sends this key to the endpoint above. Connecting a model enables sharing your messages and relevant allowed memories with that provider and its model host. Review their terms.",
                    consent, enabled = !state.discovering && !state.busy) { consent = it }
                if (protocol == "open_router") TextButton(onClick = { uriHandler.openUri("https://openrouter.ai/settings/keys") }) {
                    Text("Create or manage an OpenRouter key")
                }
            }
            item {
                Button(onClick = { vm.discover(protocol, endpoint, apiKey, consent) },
                    enabled = consent && apiKey.isNotBlank() && endpoint.isNotBlank() && !state.discovering && !state.busy) {
                    if (state.discovering) {
                        CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp)
                        Spacer(Modifier.width(8.dp)); Text("Checking connection")
                    } else Text(if (protocol == "open_router") "Validate key & discover models" else "Discover models")
                }
            }
            if (state.models.isNotEmpty()) {
                item {
                    OutlinedTextField(modelSearch, { modelSearch = it }, Modifier.fillMaxWidth(),
                        label = { Text("Find an eligible model") }, singleLine = true)
                    Muted("Choose from zero-price text streaming models. Pricing is checked again before generation.")
                }
                val eligible = state.models.filter {
                    it.price == "verified_zero" && it.text && it.streaming &&
                        (it.id.contains(modelSearch, true) || it.name.contains(modelSearch, true))
                }
                if (eligible.isEmpty()) item { Muted("No eligible model matches. Paid and unknown-price models are unavailable.") }
                items(eligible.take(30), key = { it.id }) { model ->
                    Panel {
                        Text(model.name, style = MaterialTheme.typography.titleMedium)
                        Muted(model.id)
                        TextButton(onClick = { vm.connect(model) }, enabled = !state.busy && consent) { Text("Use this model") }
                    }
                }
                if (eligible.size > 30) item { Muted("Showing 30 matches. Refine the search to find another model.") }
            }
        }
        item { Panel {
            Text("Free-only by design", style = MaterialTheme.typography.titleMedium)
            Muted("Paid and unknown-price generation are blocked in this build. No automatic provider switching is enabled.")
        } }
        item { SectionTitle("Memory & privacy") }
        item { Panel {
            SettingToggle("Use saved memories", "Include relevant saved memories in conversations when cloud AI is enabled.",
                settings.memoryEnabled, enabled = !state.busy) { vm.updateSettings(settings.copy(memoryEnabled = it)) }
            Muted("Saved memories marked Sensitive are excluded from AI context retrieval. Information you type in chat can still go to your selected provider when cloud AI is enabled.")
            HorizontalDivider()
            Muted("Identity, conversations, memories and reminders are stored in this app’s private device storage. Android device encryption protects the device; the SQLite database is not separately encrypted. Device backup is disabled.")
            OutlinedButton(onClick = { exportLauncher.launch("wingman-export-" + LocalDate.now() + ".json") }, enabled = !state.busy) {
                Text("Export my data")
            }
            Muted("Exports contain private data in readable JSON and exclude API keys. Memory deletion is available in Memory. To erase all app data, use Android’s app storage controls.")
            TextButton(onClick = {
                context.startActivity(Intent(AndroidSettings.ACTION_APPLICATION_DETAILS_SETTINGS,
                    Uri.fromParts("package", context.packageName, null)))
            }) { Text("Open Android app settings") }
        } }
        item { SectionTitle("Reminders") }
        item { Panel {
            SettingToggle("Reminder notifications", "Alert you about reminders you explicitly schedule. Quiet hours and your daily limit apply.",
                settings.proactiveEnabled, enabled = !state.busy) { enabled ->
                if (enabled && Build.VERSION.SDK_INT >= 33 && !ReminderNotifications.permitted(context)) {
                    notifications.launch(Manifest.permission.POST_NOTIFICATIONS)
                } else vm.updateSettings(settings.copy(proactiveEnabled = enabled))
            }
            if (notificationDenied || (settings.proactiveEnabled && !ReminderNotifications.permitted(context))) {
                Muted("Android notifications are disabled. Reminder results remain available in Activity.")
                TextButton(onClick = {
                    context.startActivity(Intent(AndroidSettings.ACTION_APP_NOTIFICATION_SETTINGS)
                        .putExtra(AndroidSettings.EXTRA_APP_PACKAGE, context.packageName))
                }) { Text("Open Android notification settings") }
            }
            Text(if (settings.quietStart == settings.quietEnd) "Quiet hours: off" else
                "Quiet hours: " + settings.quietStart.toString().padStart(2, '0') + ":00–" +
                settings.quietEnd.toString().padStart(2, '0') + ":00", style = MaterialTheme.typography.bodyLarge)
            Muted(settings.timezone + " · Up to " + settings.dailyLimit + " notifications per day")
            TextButton(onClick = { scheduleOpen = true }, enabled = !state.busy) { Text("Adjust notification preferences") }
        } }
        item { Panel {
            Text("Execution on this device", style = MaterialTheme.typography.titleMedium)
            Muted("This development build supports local reminders. Cloud execution, synchronization, proactive research, connected apps, voice and attachments are not available yet.")
        } }
        item { Text("Wingman " + BuildConfig.VERSION_NAME, style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant) }
    }
    if (identityOpen) CompanionEditor(companion.name, companion.personality, companion.instructions, state.busy, { identityOpen = false }) { name, personality, instructions ->
        vm.createCompanion(name, personality, instructions)
    }
    if (scheduleOpen) NotificationEditor(settings, { scheduleOpen = false }) { updated -> vm.updateSettings(updated); scheduleOpen = false }
    if (disconnectPrompt) AlertDialog(onDismissRequest = { disconnectPrompt = false },
        title = { Text("Disconnect this provider?") }, text = { Text("This stops the current response and removes its saved key from this device. Your companion, conversations and memories stay.") },
        confirmButton = { TextButton(onClick = { vm.disconnect(); disconnectPrompt = false }) { Text("Disconnect") } },
        dismissButton = { TextButton(onClick = { disconnectPrompt = false }) { Text("Keep connected") } })
}

@Composable private fun CompanionEditor(
    initialName: String, initialPersonality: String, initialInstructions: String, busy: Boolean,
    dismiss: () -> Unit, save: (String, String, String) -> Unit
) {
    var name by remember { mutableStateOf(initialName) }
    var personality by remember { mutableStateOf(initialPersonality) }
    var instructions by remember { mutableStateOf(initialInstructions) }
    AlertDialog(onDismissRequest = { if (!busy) dismiss() }, title = { Text("Your companion") }, text = {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            OutlinedTextField(name, { name = it.take(80) }, label = { Text("Name") }, singleLine = true)
            OutlinedTextField(personality, { personality = it.take(500) }, label = { Text("Personality") }, minLines = 2)
            OutlinedTextField(instructions, { instructions = it.take(4000) }, label = { Text("Permanent instructions") }, minLines = 3)
        }
    }, confirmButton = { TextButton(onClick = { save(name, personality, instructions) },
        enabled = name.isNotBlank() && personality.isNotBlank() && !busy) { Text(if (busy) "Saving…" else "Save") } },
        dismissButton = { TextButton(onClick = dismiss, enabled = !busy) { Text("Cancel") } })
}

@Composable private fun NotificationEditor(settings: Settings, dismiss: () -> Unit, save: (Settings) -> Unit) {
    var start by remember { mutableStateOf(settings.quietStart.toString()) }
    var end by remember { mutableStateOf(settings.quietEnd.toString()) }
    var limit by remember { mutableStateOf(settings.dailyLimit.toString()) }
    var timezone by remember { mutableStateOf(settings.timezone) }
    val valid = start.toIntOrNull() in 0..23 && end.toIntOrNull() in 0..23 &&
        limit.toIntOrNull() in 0..100 && timezone in ZoneId.getAvailableZoneIds()
    AlertDialog(onDismissRequest = dismiss, title = { Text("Notification preferences") }, text = {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Muted("Enter hours from 0 to 23. Matching hours turn quiet time off. Existing reminders keep the time zone chosen when they were created.")
            OutlinedTextField(start, { start = it.take(2) }, label = { Text("Quiet hours start") }, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number))
            OutlinedTextField(end, { end = it.take(2) }, label = { Text("Quiet hours end") }, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number))
            OutlinedTextField(limit, { limit = it.take(3) }, label = { Text("Daily notification limit") }, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number))
            OutlinedTextField(timezone, { timezone = it }, label = { Text("IANA time zone") }, supportingText = { Text("For example, Asia/Kolkata") })
        }
    }, confirmButton = { TextButton(onClick = {
        save(settings.copy(quietStart = start.toInt(), quietEnd = end.toInt(), dailyLimit = limit.toInt(), timezone = timezone))
    }, enabled = valid) { Text("Save") } }, dismissButton = { TextButton(onClick = dismiss) { Text("Cancel") } })
}
