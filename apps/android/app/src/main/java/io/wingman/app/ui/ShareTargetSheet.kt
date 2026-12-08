package io.wingman.app.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import io.wingman.app.R
import io.wingman.app.core.ScamCheckResult
import io.wingman.app.core.TaskProposal
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter

@OptIn(ExperimentalMaterial3Api::class)
@Composable fun ShareTargetSheet(
    sharedText: String,
    companionCreated: Boolean,
    busy: Boolean,
    scamChecking: Boolean,
    scamResult: ScamCheckResult?,
    reminderProposal: TaskProposal?,
    error: String?,
    onDismiss: () -> Unit,
    onSaveAsMemory: (String) -> Unit,
    onProposeReminder: (String) -> Unit,
    onConfirmReminder: () -> Unit,
    onClearReminderProposal: () -> Unit,
    onScamCheck: (String) -> Unit
) {
    val p = Wingman.palette
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        containerColor = p.raised,
        dragHandle = { BottomSheetDefaults.DragHandle(color = p.line) }
    ) {
        ShareTargetContent(
            sharedText = sharedText,
            companionCreated = companionCreated,
            busy = busy,
            scamChecking = scamChecking,
            scamResult = scamResult,
            reminderProposal = reminderProposal,
            error = error,
            onDismiss = onDismiss,
            onSaveAsMemory = onSaveAsMemory,
            onProposeReminder = onProposeReminder,
            onConfirmReminder = onConfirmReminder,
            onClearReminderProposal = onClearReminderProposal,
            onScamCheck = onScamCheck
        )
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable fun ShareTargetContent(
    sharedText: String,
    companionCreated: Boolean,
    busy: Boolean,
    scamChecking: Boolean,
    scamResult: ScamCheckResult?,
    reminderProposal: TaskProposal?,
    error: String?,
    onDismiss: () -> Unit,
    onSaveAsMemory: (String) -> Unit,
    onProposeReminder: (String) -> Unit,
    onConfirmReminder: () -> Unit,
    onClearReminderProposal: () -> Unit,
    onScamCheck: (String) -> Unit,
    modifier: Modifier = Modifier
) {
    val p = Wingman.palette
    var draft by rememberSaveable(sharedText) { mutableStateOf(sharedText) }

    Column(
        modifier = modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(start = Space.margin, end = Space.margin, bottom = Space.xl),
        verticalArrangement = Arrangement.spacedBy(Space.m)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Space.s)
        ) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(Space.xs)) {
                Text(
                    wingmanString(R.string.share_sheet_title),
                    modifier = Modifier.semantics { heading() },
                    style = MaterialTheme.typography.headlineSmall,
                    color = p.ink
                )
                Fine(wingmanString(R.string.share_sheet_subtitle), color = p.inkMuted)
            }
            GlyphButton(Glyphs.Close, wingmanString(R.string.share_close), onDismiss)
        }

        WingmanField(
            value = draft,
            onChange = { draft = it.take(32_000) },
            label = wingmanString(R.string.share_text_label),
            minLines = 2,
            maxLines = 5,
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences)
        )

        if (!error.isNullOrBlank()) {
            Surface(
                color = p.dangerWash,
                shape = MaterialTheme.shapes.small,
                modifier = Modifier.fillMaxWidth()
            ) {
                Text(
                    error,
                    modifier = Modifier.padding(Space.m),
                    style = MaterialTheme.typography.bodyMedium,
                    color = p.ink
                )
            }
        }

        FlowRow(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(Space.s),
            verticalArrangement = Arrangement.spacedBy(Space.s)
        ) {
            PrimaryAction(
                text = wingmanString(R.string.share_action_scam_check),
                onClick = { onScamCheck(draft) },
                enabled = draft.isNotBlank() && !busy && !scamChecking,
                working = scamChecking
            )
            StoneAction(
                text = wingmanString(R.string.share_action_save_memory),
                onClick = { onSaveAsMemory(draft) },
                enabled = companionCreated && draft.isNotBlank() && !busy
            )
            StoneAction(
                text = wingmanString(R.string.share_action_make_reminder),
                onClick = { onProposeReminder(draft) },
                enabled = companionCreated && draft.isNotBlank() && !busy
            )
        }

        if (!companionCreated) {
            Fine(wingmanString(R.string.share_onboarding_required_note), color = p.inkMuted)
        }

        if (scamChecking) {
            Fine(wingmanString(R.string.share_scam_checking), color = p.sageInk)
        }

        scamResult?.let { result ->
            ScamCheckResultCard(result)
        }

        reminderProposal?.let { proposal ->
            Surface(
                modifier = Modifier.fillMaxWidth(),
                color = p.stone,
                shape = MaterialTheme.shapes.medium,
                border = BorderStroke(1.dp, p.line)
            ) {
                Column(
                    modifier = Modifier.padding(Space.l),
                    verticalArrangement = Arrangement.spacedBy(Space.s)
                ) {
                    Text(
                        wingmanString(R.string.share_reminder_confirm_title),
                        style = MaterialTheme.typography.titleMedium,
                        color = p.ink
                    )
                    Text(proposal.title, style = MaterialTheme.typography.bodyLarge, color = p.ink)
                    val zone = runCatching { ZoneId.of(proposal.timezone) }.getOrDefault(ZoneId.systemDefault())
                    val whenLabel = DateTimeFormatter.ofPattern("EEEE d MMMM, h:mm\u00A0a")
                        .withZone(zone)
                        .format(Instant.ofEpochSecond(proposal.nextRunAt))
                    Fine("$whenLabel · ${proposal.timezone}", color = p.sageInk)
                    Row(horizontalArrangement = Arrangement.spacedBy(Space.s)) {
                        PrimaryAction(
                            text = wingmanString(R.string.share_reminder_save),
                            onClick = onConfirmReminder,
                            enabled = !busy
                        )
                        QuietAction(
                            text = wingmanString(R.string.share_reminder_edit),
                            onClick = onClearReminderProposal,
                            enabled = !busy,
                            color = p.inkMuted
                        )
                    }
                }
            }
        }
    }
}

@Composable internal fun ScamCheckResultCard(result: ScamCheckResult, modifier: Modifier = Modifier) {
    val p = Wingman.palette
    val containerColor = when (result.riskLevel) {
        "warn" -> p.dangerWash
        "caution" -> p.stone
        else -> p.sageWash
    }
    val dotColor = when (result.riskLevel) {
        "warn", "caution" -> p.danger
        else -> p.sage
    }
    val riskHeadline = when (result.riskLevel) {
        "warn" -> wingmanString(R.string.share_scam_risk_warn)
        "caution" -> wingmanString(R.string.share_scam_risk_caution)
        else -> wingmanString(R.string.share_scam_risk_clear)
    }

    Surface(
        modifier = modifier.fillMaxWidth(),
        color = containerColor,
        shape = MaterialTheme.shapes.medium,
        border = BorderStroke(1.dp, p.line)
    ) {
        Column(
            modifier = Modifier.padding(Space.l),
            verticalArrangement = Arrangement.spacedBy(Space.s)
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(Space.s)
            ) {
                StatusDot(dotColor)
                Text(
                    riskHeadline,
                    modifier = Modifier.semantics { heading() },
                    style = MaterialTheme.typography.titleMedium,
                    color = if (result.isFlagged) p.danger else p.ink
                )
            }
            if (result.categories.isNotEmpty()) {
                val categoryLabels = result.categories.map { categoryLabel(it) }
                Fine(categoryLabels.joinToString(" · "), color = p.ink)
            }
            Text(
                result.explanation,
                style = MaterialTheme.typography.bodyMedium,
                color = p.ink
            )
            if (result.isFlagged) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(p.raised, MaterialTheme.shapes.small)
                        .padding(Space.m),
                    verticalArrangement = Arrangement.spacedBy(Space.xs)
                ) {
                    Text(
                        wingmanString(R.string.share_scam_safety_advice),
                        style = MaterialTheme.typography.labelLarge,
                        color = p.danger
                    )
                    Text(
                        wingmanString(R.string.share_scam_helpline),
                        style = MaterialTheme.typography.bodySmall,
                        color = p.ink
                    )
                }
            }
        }
    }
}

@Composable private fun categoryLabel(code: String): String = when (code) {
    "kyc_bank_block" -> wingmanString(R.string.share_scam_cat_kyc_bank_block)
    "otp_request" -> wingmanString(R.string.share_scam_cat_otp_request)
    "digital_arrest" -> wingmanString(R.string.share_scam_cat_digital_arrest)
    "parcel_courier" -> wingmanString(R.string.share_scam_cat_parcel_courier)
    "lottery_prize" -> wingmanString(R.string.share_scam_cat_lottery_prize)
    "job_task_prepaid" -> wingmanString(R.string.share_scam_cat_job_task_prepaid)
    "upi_collect_or_apk" -> wingmanString(R.string.share_scam_cat_upi_collect_or_apk)
    "urgent_payment_impersonation" -> wingmanString(R.string.share_scam_cat_urgent_payment_impersonation)
    else -> code.replace('_', ' ')
}
