package io.wingman.app.ui

import android.Manifest
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings as AndroidSettings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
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
import io.wingman.app.R
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel
import io.wingman.app.background.ReminderNotifications
import io.wingman.app.core.OpenRouterQuota
import io.wingman.app.core.OpenRouterQuotaStatus
import io.wingman.app.core.Settings
import io.wingman.app.core.formatBriefMinutes
import io.wingman.app.core.normalizeBriefLanguage
import java.time.LocalDate
import java.time.ZoneId

@OptIn(ExperimentalLayoutApi::class)
@Composable fun SettingsScreen(
    state: WingmanState,
    vm: WingmanViewModel,
    onBack: () -> Unit,
    onReminderHealth: () -> Unit = {}
) {
    val p = Wingman.palette
    val context = LocalContext.current
    val uriHandler = LocalUriHandler.current
    val settings = state.snapshot?.settings ?: return
    val companion = state.snapshot.companion ?: return
    var identityOpen by remember { mutableStateOf(false) }
    var scheduleOpen by remember { mutableStateOf(false) }
    var disconnectPrompt by remember { mutableStateOf(false) }
    var limitationsOpen by remember { mutableStateOf(false) }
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
    // application/json first; "*/*" lets pickers that mislabel .json files still offer them.
    val restoreLauncher = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        uri?.let(vm::restoreFrom)
    }
    val notifications = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { allowed ->
        notificationDenied = !allowed
        vm.updateSettings(settings.copy(proactiveEnabled = allowed))
    }
    DisposableEffect(Unit) {
        onDispose {
            apiKey = ""
            vm.resetProviderSetup()
        }
    }
    LaunchedEffect(state.connected) {
        if (state.connected) {
            apiKey = ""
            consent = false
        }
    }
    LaunchedEffect(companion.version) { identityOpen = false }
    val setupLocked = state.discovering || state.busy

    Column(Modifier.fillMaxSize().imePadding()) {
        Row(
            Modifier.fillMaxWidth().padding(start = Space.xs, end = Space.margin, top = Space.m, bottom = Space.xs),
            verticalAlignment = Alignment.CenterVertically
        ) {
            GlyphButton(Glyphs.Back, wingmanString(R.string.action_back), onBack)
            ScreenTitle(wingmanString(R.string.settings_title), Modifier.padding(start = Space.xs))
        }
        LazyColumn(
            Modifier.fillMaxSize(),
            contentPadding = PaddingValues(start = Space.margin, end = Space.margin, top = Space.s, bottom = Space.xxl),
            verticalArrangement = Arrangement.spacedBy(Space.m)
        ) {
            item {
                Row(
                    Modifier.fillMaxWidth().background(p.stone, MaterialTheme.shapes.medium).padding(Space.l),
                    verticalAlignment = Alignment.Top,
                    horizontalArrangement = Arrangement.spacedBy(Space.l)
                ) {
                    PairMark(
                        Modifier.padding(top = Space.xs).size(52.dp),
                        if (state.connected && settings.remoteAiEnabled) Presence.Resting else Presence.Away
                    )
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(
                            companion.name,
                            style = MaterialTheme.typography.headlineSmall,
                            color = p.ink,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                        Fine(companion.personality, color = p.inkMuted)
                        QuietAction(
                            wingmanString(R.string.settings_edit_companion),
                            { identityOpen = true },
                            Modifier.offset(x = (-12).dp),
                            enabled = !state.busy,
                            color = p.sageInk
                        )
                    }
                }
            }

            item { Group(wingmanString(R.string.settings_group_ai_provider)) }
            if (state.connectionLocked) {
                item {
                    Panel {
                        Text(wingmanString(R.string.settings_keystore_locked_title), style = MaterialTheme.typography.titleMedium, color = p.ink)
                        Muted(wingmanString(R.string.settings_keystore_locked_body))
                        StoneAction(wingmanString(R.string.settings_keystore_reset_action), { disconnectPrompt = true }, enabled = !state.busy)
                    }
                }
            }
            if ((state.connected && state.connectionProtocol == "open_router") || (!state.connected && protocol == "open_router")) {
                state.quotaStatus?.let { quota ->
                    item { OpenRouterQuotaMeterPanel(quota) }
                }
            }
            if (state.freeLimitReached) {
                item {
                    FreeLimitReachedPanel(
                        busy = state.busy,
                        onSwitchRung0 = vm::switchToRung0
                    )
                }
            }
            if (state.connected) {
                item {
                    Panel {
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.s)) {
                            StatusDot(p.sage)
                            Text(wingmanString(R.string.settings_connected_title), style = MaterialTheme.typography.titleMedium, color = p.ink)
                        }
                        Text(
                            state.connectionModel,
                            style = MaterialTheme.typography.bodyMedium.copy(fontFeatureSettings = "tnum"),
                            color = p.inkMuted
                        )
                        Fine(wingmanString(R.string.settings_connected_keystore_note))
                        Hairline()
                        SettingToggle(
                            wingmanString(R.string.settings_cloud_ai_title),
                            wingmanString(R.string.settings_cloud_ai_detail),
                            settings.remoteAiEnabled,
                            enabled = !state.busy && !state.sending
                        ) {
                            vm.updateSettings(settings.copy(remoteAiEnabled = it))
                        }
                        StoneAction(wingmanString(R.string.settings_disconnect_action), { disconnectPrompt = true }, enabled = !state.busy)
                    }
                }
            } else {
                item { Muted(wingmanString(R.string.settings_byok_intro)) }
                item {
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(Space.s),
                        verticalArrangement = Arrangement.spacedBy(Space.xs)
                    ) {
                        Choice(wingmanString(R.string.settings_protocol_openrouter), protocol == "open_router", {
                            protocol = "open_router"; endpoint = "https://openrouter.ai/api/v1"; apiKey = ""; vm.resetProviderSetup()
                        }, enabled = !setupLocked)
                        Choice(wingmanString(R.string.settings_protocol_custom), protocol == "open_ai_compatible", {
                            protocol = "open_ai_compatible"; endpoint = ""; apiKey = ""; vm.resetProviderSetup()
                        }, enabled = !setupLocked)
                    }
                }
                if (protocol == "open_router") {
                    item {
                        Panel {
                            Text(
                                wingmanString(R.string.settings_openrouter_guide_title),
                                Modifier.semantics { heading() },
                                style = MaterialTheme.typography.titleMedium,
                                color = p.ink
                            )
                            OpenRouterStepRow("1", wingmanString(R.string.settings_openrouter_step1))
                            OpenRouterStepRow("2", wingmanString(R.string.settings_openrouter_step2))
                            OpenRouterStepRow("3", wingmanString(R.string.settings_openrouter_step3))
                            StoneAction(
                                wingmanString(R.string.settings_openrouter_open_keys),
                                { uriHandler.openUri("https://openrouter.ai/settings/keys") },
                                enabled = !setupLocked
                            )
                        }
                    }
                } else {
                    item { Fine(wingmanString(R.string.settings_custom_endpoint_note)) }
                    item {
                        WingmanField(
                            endpoint,
                            { endpoint = it.take(2048); vm.resetProviderSetup() },
                            wingmanString(R.string.settings_custom_endpoint_label),
                            placeholder = wingmanString(R.string.settings_custom_endpoint_placeholder),
                            singleLine = true,
                            enabled = !setupLocked,
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri)
                        )
                    }
                }
                item {
                    WingmanField(
                        apiKey,
                        { apiKey = it.take(16384); vm.resetProviderSetup() },
                        wingmanString(R.string.settings_api_key_label),
                        visualTransformation = PasswordVisualTransformation(),
                        singleLine = true,
                        enabled = !setupLocked,
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, autoCorrectEnabled = false)
                    )
                }
                item {
                    SettingToggle(
                        wingmanString(R.string.settings_consent_title),
                        wingmanString(R.string.settings_consent_detail),
                        consent,
                        enabled = !setupLocked
                    ) { consent = it }
                }
                item {
                    PrimaryAction(
                        text = if (state.discovering) wingmanString(R.string.settings_checking_connection)
                        else if (protocol == "open_router") wingmanString(R.string.settings_validate_openrouter)
                        else wingmanString(R.string.settings_validate_custom),
                        onClick = {
                            val keyChars = apiKey.toCharArray()
                            vm.discover(protocol, endpoint, keyChars, consent)
                        },
                        enabled = consent && apiKey.isNotBlank() && endpoint.isNotBlank() && !state.busy,
                        working = state.discovering,
                        fill = true
                    )
                }
                state.recommendedModel?.let { recommended ->
                    item {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            color = p.sageWash,
                            shape = MaterialTheme.shapes.medium,
                            border = BorderStroke(1.dp, p.line)
                        ) {
                            Column(Modifier.padding(Space.l), verticalArrangement = Arrangement.spacedBy(Space.s)) {
                                Text(wingmanString(R.string.settings_recommended_label), style = MaterialTheme.typography.labelLarge, color = p.sageInk)
                                Text(recommended.name, style = MaterialTheme.typography.titleMedium, color = p.ink)
                                Fine(recommended.id)
                                StoneAction(
                                    wingmanString(R.string.settings_connect_recommended),
                                    { vm.connect(recommended) },
                                    enabled = !state.busy && consent
                                )
                            }
                        }
                    }
                }
                if (state.models.isNotEmpty()) {
                    val eligible = state.models.filter {
                        it.isEligibleZeroPrice() &&
                            (it.id.contains(modelSearch, true) || it.name.contains(modelSearch, true))
                    }
                    item {
                        Column(verticalArrangement = Arrangement.spacedBy(Space.s)) {
                            SectionLabel(wingmanString(R.string.settings_choose_model), Modifier.padding(top = Space.m))
                            WingmanField(
                                modelSearch,
                                { modelSearch = it },
                                wingmanString(R.string.settings_find_model),
                                singleLine = true,
                                leading = Glyphs.Search
                            )
                            Fine(wingmanString(R.string.settings_zero_price_note))
                        }
                    }
                    if (eligible.isEmpty()) item { Muted(wingmanString(R.string.settings_no_free_models)) }
                    if (eligible.isNotEmpty() && !consent) {
                        item { Fine(wingmanString(R.string.settings_consent_before_pick), color = p.inkMuted) }
                    }
                    items(eligible.take(30), key = { it.id }) { model ->
                        Row(
                            Modifier.fillMaxWidth().heightIn(min = Space.touch)
                                .alpha(if (consent) 1f else .5f)
                                .background(p.raised, MaterialTheme.shapes.small)
                                .clickable(enabled = !state.busy && consent, role = Role.Button) { vm.connect(model) }
                                .padding(horizontal = Space.l, vertical = Space.m),
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Column(Modifier.weight(1f)) {
                                Text(model.name, style = MaterialTheme.typography.titleMedium, color = p.ink)
                                Fine(model.id)
                            }
                            Text(wingmanString(R.string.settings_use_this_model), style = MaterialTheme.typography.labelMedium, color = p.sageInk)
                        }
                    }
                    if (eligible.size > 30) item { Fine(wingmanString(R.string.settings_more_matches)) }
                }
            }
            item { Fine(wingmanString(R.string.settings_free_only_footer)) }

            item { Group(wingmanString(R.string.settings_group_memory_privacy)) }
            item {
                Panel {
                    SettingToggle(
                        wingmanString(R.string.settings_use_memories_title),
                        wingmanString(R.string.settings_use_memories_detail),
                        settings.memoryEnabled,
                        enabled = !state.busy
                    ) { vm.updateSettings(settings.copy(memoryEnabled = it)) }
                    Fine(wingmanString(R.string.settings_private_memories_note))
                    Hairline()
                    Fine(wingmanString(R.string.settings_storage_note))
                    StoneAction(
                        wingmanString(R.string.settings_export_action),
                        { exportLauncher.launch("wingman-export-" + LocalDate.now() + ".json") },
                        enabled = !state.busy
                    )
                    Fine(wingmanString(R.string.settings_export_note))
                    StoneAction(
                        wingmanString(R.string.settings_restore_action),
                        { restoreLauncher.launch(arrayOf("application/json", "*/*")) },
                        enabled = !state.busy
                    )
                    Fine(wingmanString(R.string.settings_restore_note))
                    QuietAction(
                        wingmanString(R.string.settings_open_android_settings),
                        {
                            context.startActivity(
                                Intent(
                                    AndroidSettings.ACTION_APPLICATION_DETAILS_SETTINGS,
                                    Uri.fromParts("package", context.packageName, null)
                                )
                            )
                        },
                        Modifier.offset(x = (-12).dp),
                        color = p.sageInk
                    )
                }
            }

            item { Group(wingmanString(R.string.settings_group_reminders)) }
            item {
                Panel {
                    SettingToggle(
                        wingmanString(R.string.settings_reminders_title),
                        wingmanString(R.string.settings_reminders_detail),
                        settings.proactiveEnabled,
                        enabled = !state.busy
                    ) { enabled ->
                        if (enabled && Build.VERSION.SDK_INT >= 33 && !ReminderNotifications.permitted(context)) {
                            notifications.launch(Manifest.permission.POST_NOTIFICATIONS)
                        } else vm.updateSettings(settings.copy(proactiveEnabled = enabled))
                    }
                    if (notificationDenied || (settings.proactiveEnabled && !ReminderNotifications.permitted(context))) {
                        Fine(wingmanString(R.string.settings_notifications_blocked), color = p.danger)
                        QuietAction(
                            wingmanString(R.string.settings_open_notification_settings),
                            {
                                context.startActivity(
                                    Intent(AndroidSettings.ACTION_APP_NOTIFICATION_SETTINGS)
                                        .putExtra(AndroidSettings.EXTRA_APP_PACKAGE, context.packageName)
                                )
                            },
                            Modifier.offset(x = (-12).dp),
                            color = p.sageInk
                        )
                    }
                    Hairline()
                    Row(
                        Modifier.fillMaxWidth().heightIn(min = Space.touch)
                            .clickable(enabled = !state.busy, role = Role.Button) { scheduleOpen = true }
                            .padding(vertical = Space.xs),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(
                                if (settings.quietStart == settings.quietEnd) wingmanString(R.string.settings_quiet_hours_off)
                                else wingmanString(R.string.settings_quiet_hours_range, hour(settings.quietStart), hour(settings.quietEnd)),
                                style = MaterialTheme.typography.titleMedium,
                                color = p.ink
                            )
                            Fine(wingmanString(R.string.settings_timezone_cap, settings.timezone, settings.dailyLimit))
                        }
                        Text(wingmanString(R.string.action_adjust), style = MaterialTheme.typography.labelMedium, color = p.sageInk)
                    }
                    Hairline()
                    QuietAction(
                        wingmanString(R.string.settings_reminder_health_action),
                        onReminderHealth,
                        Modifier.offset(x = (-12).dp),
                        enabled = !state.busy,
                        color = p.sageInk
                    )
                }
            }

            item { Group(wingmanString(R.string.settings_group_daily_brief)) }
            item { DailyBriefSettingsPanel(settings, state.busy, vm::updateSettings) }

            item { Group(wingmanString(R.string.settings_group_known_limitations)) }
            item {
                Panel {
                    Fine(wingmanString(R.string.settings_known_limitations_summary), color = p.ink)
                    StoneAction(
                        wingmanString(R.string.settings_view_known_limitations),
                        { limitationsOpen = true },
                        enabled = !state.busy
                    )
                }
            }
            item { Fine("Wingman " + BuildConfig.VERSION_NAME, Modifier.padding(top = Space.l), color = p.inkMuted) }
        }
    }
    if (identityOpen) {
        CompanionEditor(companion.name, companion.personality, companion.instructions, state.busy, { identityOpen = false }) { name, personality, instructions ->
            vm.createCompanion(name, personality, instructions)
        }
    }
    if (scheduleOpen) {
        NotificationEditor(settings, { scheduleOpen = false }) { updated ->
            vm.updateSettings(updated)
            scheduleOpen = false
        }
    }
    if (disconnectPrompt) {
        WingmanDialog(
            wingmanString(R.string.settings_disconnect_title),
            { disconnectPrompt = false },
            confirm = { QuietAction(wingmanString(R.string.settings_disconnect_confirm), { vm.disconnect(); disconnectPrompt = false }, color = p.danger) },
            dismiss = { QuietAction(wingmanString(R.string.settings_disconnect_keep), { disconnectPrompt = false }) }
        ) {
            Text(wingmanString(R.string.settings_disconnect_body), style = MaterialTheme.typography.bodyMedium)
        }
    }
    if (limitationsOpen) {
        KnownLimitationsDialog { limitationsOpen = false }
    }
    state.pendingRestore?.let { pending ->
        RestoreDialog(
            summary = pending.preview.counts.summary,
            busy = state.busy,
            onConfirm = vm::confirmRestore,
            onCancel = vm::cancelRestore
        )
    }
}

@Composable private fun RestoreDialog(
    summary: io.wingman.app.core.RestoreSummary,
    busy: Boolean,
    onConfirm: (Boolean) -> Unit,
    onCancel: () -> Unit
) {
    val p = Wingman.palette
    // Off by default: replacing settings is the only part of a restore that overwrites local choices.
    var restoreProfile by remember { mutableStateOf(false) }
    WingmanDialog(
        wingmanString(R.string.restore_dialog_title),
        // Tapping outside or pressing Back must not discard the file while the restore is reading it.
        { if (!busy) onCancel() },
        confirm = { QuietAction(wingmanString(R.string.restore_confirm), { onConfirm(restoreProfile) }, enabled = !busy, color = p.sageInk) },
        dismiss = { QuietAction(wingmanString(R.string.restore_cancel), onCancel, enabled = !busy) }
    ) {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.s)) {
            Text(wingmanString(R.string.restore_dialog_intro), style = MaterialTheme.typography.bodyMedium)
            Text(
                wingmanString(R.string.restore_summary_add, summary.addedMemories, summary.addedConversations, summary.addedReminders),
                style = MaterialTheme.typography.bodyMedium, color = p.ink
            )
            @Composable fun line(res: Int, n: Long, always: Boolean = false) {
                if (always || n > 0) Text(wingmanString(res, n), style = MaterialTheme.typography.bodyMedium, color = p.ink)
            }
            line(R.string.restore_summary_replaced, summary.replacedMemories)
            line(R.string.restore_summary_present, summary.alreadyPresent, always = true)
            line(R.string.restore_summary_deleted, summary.skippedDeleted)
            line(R.string.restore_summary_expired, summary.skippedExpired)
            line(R.string.restore_summary_past_paused, summary.pastOneTimePaused)
            line(R.string.restore_summary_removed, summary.removedByDeletion)
            line(R.string.restore_summary_unsupported, summary.unsupported)
            Row(
                Modifier.fillMaxWidth().heightIn(min = Space.touch)
                    .clickable(role = Role.Checkbox) { restoreProfile = !restoreProfile },
                verticalAlignment = Alignment.CenterVertically
            ) {
                Checkbox(restoreProfile, null)
                Column(Modifier.padding(start = Space.s)) {
                    Text(wingmanString(R.string.restore_profile_checkbox), style = MaterialTheme.typography.bodyMedium, color = p.ink)
                    Fine(wingmanString(R.string.restore_profile_detail))
                }
            }
        }
    }
}

@Composable private fun OpenRouterStepRow(number: String, text: String) {
    val p = Wingman.palette
    Row(
        Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(Space.m),
        verticalAlignment = Alignment.Top
    ) {
        Box(
            Modifier.size(24.dp).clip(CircleShape).background(p.stone),
            contentAlignment = Alignment.Center
        ) {
            Text(number, style = MaterialTheme.typography.labelMedium, color = p.ink)
        }
        Fine(text, Modifier.weight(1f), color = p.ink)
    }
}

@Composable internal fun OpenRouterQuotaMeterPanel(quota: OpenRouterQuotaStatus, modifier: Modifier = Modifier) {
    val p = Wingman.palette
    val progress = if (quota.limit <= 0) 1f else (quota.used.toFloat() / quota.limit.toFloat()).coerceIn(0f, 1f)
    Panel(modifier) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Text(wingmanString(R.string.quota_title), Modifier.weight(1f), style = MaterialTheme.typography.titleMedium, color = p.ink)
            Text(
                wingmanString(R.string.quota_remaining_count, quota.remaining),
                style = MaterialTheme.typography.labelMedium.copy(fontFeatureSettings = "tnum"),
                color = if (quota.isLimitReached) p.danger else p.sageInk
            )
        }
        LinearProgressIndicator(
            progress = { progress },
            modifier = Modifier.fillMaxWidth().height(6.dp).clip(MaterialTheme.shapes.extraSmall),
            color = if (quota.isLimitReached) p.danger else p.sageInk,
            trackColor = p.stone
        )
        Fine(wingmanString(R.string.quota_usage_count, quota.used, quota.limit), color = p.ink)
        Fine(wingmanString(R.string.quota_reset_note) + " · " + OpenRouterQuota.formatResetTimeIst(quota.nextResetEpochSeconds - 1))
    }
}

@Composable internal fun FreeLimitReachedPanel(
    busy: Boolean,
    onSwitchRung0: () -> Unit,
    modifier: Modifier = Modifier
) {
    val p = Wingman.palette
    Surface(
        modifier = modifier.fillMaxWidth(),
        color = p.dangerWash,
        shape = MaterialTheme.shapes.medium,
        border = BorderStroke(1.dp, p.line)
    ) {
        Column(Modifier.padding(Space.l), verticalArrangement = Arrangement.spacedBy(Space.m)) {
            Text(wingmanString(R.string.free_limit_title), style = MaterialTheme.typography.titleMedium, color = p.ink)
            Fine(wingmanString(R.string.free_limit_body), color = p.ink)
            StoneAction(
                text = wingmanString(R.string.free_limit_rung0_action),
                onClick = onSwitchRung0,
                enabled = !busy
            )
            Column(
                Modifier.fillMaxWidth().background(p.raised, MaterialTheme.shapes.small).padding(Space.m),
                verticalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                Text(wingmanString(R.string.free_limit_rung1_label), style = MaterialTheme.typography.labelLarge, color = p.sageInk)
                Fine(wingmanString(R.string.free_limit_rung1_detail), color = p.inkMuted)
            }
        }
    }
}

@Composable private fun KnownLimitationsDialog(dismiss: () -> Unit) {
    val p = Wingman.palette
    WingmanDialog(
        wingmanString(R.string.known_limitations_title),
        dismiss,
        confirm = { QuietAction(wingmanString(R.string.known_limitations_close), dismiss) }
    ) {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.s)) {
            Text(wingmanString(R.string.known_limitations_intro), style = MaterialTheme.typography.bodyMedium, color = p.ink)
            Fine(wingmanString(R.string.known_limitations_item_ondevice), color = p.ink)
            Fine(wingmanString(R.string.known_limitations_item_voice), color = p.ink)
            Fine(wingmanString(R.string.known_limitations_item_spaces), color = p.ink)
            Fine(wingmanString(R.string.known_limitations_item_encryption), color = p.ink)
            Fine(wingmanString(R.string.known_limitations_item_tools_proactivity), color = p.ink)
            Fine(wingmanString(R.string.known_limitations_item_cloud), color = p.ink)
            Fine(wingmanString(R.string.known_limitations_item_device_testing), color = p.ink)
            Fine(wingmanString(R.string.known_limitations_item_reminders), color = p.ink)
        }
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
    WingmanDialog(
        wingmanString(R.string.settings_companion_dialog_title),
        { if (!busy) dismiss() },
        confirm = {
            QuietAction(
                if (busy) wingmanString(R.string.action_saving) else wingmanString(R.string.action_save),
                { save(name, personality, instructions) },
                enabled = name.isNotBlank() && personality.isNotBlank() && !busy
            )
        },
        dismiss = { QuietAction(wingmanString(R.string.action_cancel), dismiss, enabled = !busy, color = Wingman.palette.inkMuted) }
    ) {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.m)) {
            WingmanField(name, { name = it.take(80) }, wingmanString(R.string.settings_companion_name), singleLine = true)
            WingmanField(personality, { personality = it.take(500) }, wingmanString(R.string.settings_companion_personality), minLines = 2)
            WingmanField(instructions, { instructions = it.take(4000) }, wingmanString(R.string.settings_companion_instructions), minLines = 3)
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
    WingmanDialog(
        wingmanString(R.string.settings_notif_dialog_title),
        dismiss,
        confirm = {
            QuietAction(
                wingmanString(R.string.action_save),
                { save(settings.copy(quietStart = start.toInt(), quietEnd = end.toInt(), dailyLimit = limit.toInt(), timezone = timezone)) },
                enabled = valid
            )
        },
        dismiss = { QuietAction(wingmanString(R.string.action_cancel), dismiss, color = Wingman.palette.inkMuted) }
    ) {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.m)) {
            Fine(wingmanString(R.string.settings_notif_dialog_hint))
            Row(horizontalArrangement = Arrangement.spacedBy(Space.s)) {
                WingmanField(start, { start = it.filter(Char::isDigit).take(2) }, wingmanString(R.string.settings_quiet_from), Modifier.weight(1f), singleLine = true, keyboardOptions = number)
                WingmanField(end, { end = it.filter(Char::isDigit).take(2) }, wingmanString(R.string.settings_quiet_until), Modifier.weight(1f), singleLine = true, keyboardOptions = number)
            }
            WingmanField(limit, { limit = it.filter(Char::isDigit).take(3) }, wingmanString(R.string.settings_max_per_day), singleLine = true, keyboardOptions = number)
            WingmanField(timezone, { timezone = it }, wingmanString(R.string.settings_timezone_label), singleLine = true, supporting = wingmanString(R.string.settings_timezone_supporting))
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
            wingmanString(R.string.settings_enable_daily_brief),
            wingmanString(R.string.settings_enable_daily_brief_detail),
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
                    wingmanString(R.string.settings_brief_time_row, formatBriefMinutes(settings.briefTimeMinutes)),
                    style = MaterialTheme.typography.titleMedium.copy(fontFeatureSettings = "tnum"),
                    color = p.ink
                )
                Fine(wingmanString(R.string.settings_brief_time_hint, settings.timezone))
            }
            Text(wingmanString(R.string.action_adjust), style = MaterialTheme.typography.labelMedium, color = p.sageInk)
        }
        Hairline()
        Column(verticalArrangement = Arrangement.spacedBy(Space.s)) {
            Text(wingmanString(R.string.settings_brief_language), style = MaterialTheme.typography.titleMedium, color = p.ink)
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(Space.s),
                verticalArrangement = Arrangement.spacedBy(Space.xs)
            ) {
                Choice(wingmanString(R.string.lang_english), normalizedLanguage == "en", {
                    onUpdateSettings(settings.copy(language = "en"))
                }, enabled = !busy)
                Choice(wingmanString(R.string.lang_hindi), normalizedLanguage == "hi", {
                    onUpdateSettings(settings.copy(language = "hi"))
                }, enabled = !busy)
                Choice(wingmanString(R.string.lang_hinglish), normalizedLanguage == "hinglish", {
                    onUpdateSettings(settings.copy(language = "hinglish"))
                }, enabled = !busy)
            }
            Fine(wingmanString(R.string.settings_brief_language_note))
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
        wingmanString(R.string.settings_brief_dialog_title),
        dismiss,
        confirm = {
            QuietAction(wingmanString(R.string.action_save), { save(hour!! * 60 + minute!!) }, enabled = valid)
        },
        dismiss = {
            QuietAction(wingmanString(R.string.action_cancel), dismiss, color = Wingman.palette.inkMuted)
        }
    ) {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.m)) {
            Fine(wingmanString(R.string.settings_brief_dialog_hint, settings.timezone))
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
                WingmanField(hourText, { hourText = it.filter(Char::isDigit).take(2) }, wingmanString(R.string.settings_brief_hour), Modifier.weight(1f), singleLine = true, keyboardOptions = number)
                WingmanField(minuteText, { minuteText = it.filter(Char::isDigit).take(2) }, wingmanString(R.string.settings_brief_minute), Modifier.weight(1f), singleLine = true, keyboardOptions = number)
            }
        }
    }
}
