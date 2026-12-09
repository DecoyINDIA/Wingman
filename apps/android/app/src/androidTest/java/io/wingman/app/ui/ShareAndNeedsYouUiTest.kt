package io.wingman.app.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.wingman.app.core.NeedsYouItem
import io.wingman.app.core.ScamCheckResult
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Pure Compose UI checks for Share target sheet, Scam check EN/HI, and Needs-you queue. */
@RunWith(AndroidJUnit4::class)
class ShareAndNeedsYouUiTest {
    @get:Rule val compose = createComposeRule()

    @Test fun shareTargetShowsThreeActionsAndDisplaysScamWarningInEnglishAndHindi() {
        var language by mutableStateOf("en")
        var scamResult by mutableStateOf<ScamCheckResult?>(null)
        var savedMemoryText: String? = null
        var proposedReminderText: String? = null

        compose.setContent {
            WingmanTheme {
                ProvideWingmanLanguage(language) {
                    ShareTargetContent(
                        sharedText = "Urgent: SBI KYC expired. Share OTP at http://sbi-kyc.xyz",
                        companionCreated = true,
                        busy = false,
                        scamChecking = false,
                        scamResult = scamResult,
                        reminderProposal = null,
                        error = null,
                        onDismiss = {},
                        onSaveAsMemory = { savedMemoryText = it },
                        onProposeReminder = { proposedReminderText = it },
                        onConfirmReminder = {},
                        onClearReminderProposal = {},
                        onScamCheck = {
                            scamResult = if (language == "hi") {
                                ScamCheckResult(
                                    riskLevel = "warn",
                                    categories = listOf("kyc_bank_block", "otp_request"),
                                    explanation = "चेतावनी: संभावित धोखाधड़ी। ओटीपी या यूपीआई पिन कभी साझा न करें। 1930 / cybercrime.gov.in",
                                    safetyNotice = "ओटीपी या यूपीआई पिन कभी साझा न करें। 1930 / cybercrime.gov.in",
                                    helpline = "1930 / cybercrime.gov.in"
                                )
                            } else {
                                ScamCheckResult(
                                    riskLevel = "warn",
                                    categories = listOf("kyc_bank_block", "otp_request"),
                                    explanation = "Warning: Likely scam. Never share OTP or UPI PIN. 1930 / cybercrime.gov.in",
                                    safetyNotice = "Never share OTP or UPI PIN. 1930 / cybercrime.gov.in",
                                    helpline = "1930 / cybercrime.gov.in"
                                )
                            }
                        }
                    )
                }
            }
        }

        // All 3 required share actions are visible and actionable
        compose.onNodeWithText("Scam check").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("Save as memory").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("Make a reminder").performScrollTo().assertIsDisplayed()

        // Tap Scam check in English
        compose.onNodeWithText("Scam check").performScrollTo().performClick()
        compose.onNodeWithText("High risk · Likely scam").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("Never share OTP or UPI PIN").performScrollTo().assertIsDisplayed()
        // The helpline string is shown both in the explanation and in the safety card; assert each uniquely.
        compose.onNodeWithText("Report cyber fraud: 1930 / cybercrime.gov.in").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("Warning: Likely scam. Never share OTP or UPI PIN. 1930 / cybercrime.gov.in").performScrollTo().assertIsDisplayed()

        // Switch UI language to Hindi and re-check
        language = "hi"
        compose.onNodeWithText("घोटाला जाँच").performScrollTo().performClick()
        compose.onNodeWithText("ओटीपी या यूपीआई पिन कभी साझा न करें").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("साइबर धोखाधड़ी की रिपोर्ट करें: 1930 / cybercrime.gov.in").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("चेतावनी: संभावित धोखाधड़ी। ओटीपी या यूपीआई पिन कभी साझा न करें। 1930 / cybercrime.gov.in").performScrollTo().assertIsDisplayed()

        // Verify Save as memory and Make a reminder callbacks fire
        compose.onNodeWithText("याद के रूप में सहेजें").performScrollTo().performClick()
        assertTrue(savedMemoryText?.contains("SBI KYC") == true)

        compose.onNodeWithText("रिमाइंडर बनाएँ").performScrollTo().performClick()
        assertTrue(proposedReminderText?.contains("SBI KYC") == true)
    }

    @Test fun needsYouPanelSupportsAcceptReopenWithNoteAndReminderHealthLink() {
        var acceptedId: String? = null
        var reopenedPair: Pair<String, String>? = null
        var healthOpened = false
        val items = listOf(
            NeedsYouItem(
                id = "task:t-1",
                kind = "awaiting_acceptance",
                sourceTable = "tasks",
                sourceId = "t-1",
                taskId = "t-1",
                title = "Prepare monthly budget",
                detail = "Summary prepared for review",
                reasonCode = null,
                createdAt = 1_796_700_000L
            ),
            NeedsYouItem(
                id = "notification:n-1",
                kind = "blocked_reminder",
                sourceTable = "notifications",
                sourceId = "n-1",
                taskId = "t-2",
                title = "Take evening medicine",
                detail = "Reminder channel blocked",
                reasonCode = "channel_blocked",
                createdAt = 1_796_700_010L
            )
        )

        compose.setContent {
            WingmanTheme {
                ProvideWingmanLanguage("en") {
                    Column(Modifier.verticalScroll(rememberScrollState()).padding(Space.m)) {
                        NeedsYouPanel(
                            items = items,
                            busy = false,
                            onAccept = { acceptedId = it },
                            onReopen = { id, note -> reopenedPair = id to note },
                            onOpenReminderHealth = { healthOpened = true }
                        )
                    }
                }
            }
        }

        compose.onNodeWithText("Needs you · 2").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("Prepare monthly budget").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("Take evening medicine").performScrollTo().assertIsDisplayed()

        // Accept action
        compose.onNodeWithText("Accept").performScrollTo().performClick()
        assertEquals("t-1", acceptedId)

        // Reopen action with note dialog
        compose.onNodeWithText("Reopen").performScrollTo().performClick()
        compose.onNodeWithText("Reopen this task?").assertIsDisplayed()
        compose.onNodeWithText("Reopen note").performScrollTo().performTextInput("Add utility bills")
        compose.onNodeWithText("Reopen task").performClick()
        assertEquals("t-1" to "Add utility bills", reopenedPair)

        // Blocked reminder links to Reminder health
        compose.onNodeWithText("Reminder health").performScrollTo().performClick()
        assertTrue(healthOpened)
    }
}
