package io.wingman.app.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.wingman.app.core.DailyBrief
import io.wingman.app.core.Settings
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Pure Compose UI checks for Daily Brief controls and resting card; requires no native .so. */
@RunWith(AndroidJUnit4::class)
class BriefUiTest {
    @get:Rule val compose = createComposeRule()

    @Test fun dailyBriefSettingsToggleTimeEditorAndLanguageUpdateState() {
        var current by mutableStateOf(Settings(timezone = "Asia/Kolkata"))
        compose.setContent {
            WingmanTheme {
                Column(Modifier.padding(Space.m)) {
                    Group("Daily brief")
                    DailyBriefSettingsPanel(
                        settings = current,
                        busy = false,
                        onUpdateSettings = { current = it }
                    )
                }
            }
        }

        compose.onNodeWithText("Daily brief").assertIsDisplayed()
        compose.onNodeWithText("Enable daily brief").assertIsDisplayed()
        compose.onNodeWithText("Brief time · 08:00").assertIsDisplayed()

        compose.onNodeWithContentDescription("Enable daily brief").performClick()
        assertTrue(current.briefEnabled)

        compose.onNodeWithText("Brief time · 08:00").performClick()
        compose.onNodeWithText("Daily brief time").assertIsDisplayed()
        compose.onNodeWithText("Hour (0–23)").performTextReplacement("07")
        compose.onNodeWithText("Minute (0–59)").performTextReplacement("30")
        compose.onNodeWithText("Save").performClick()

        assertEquals(7 * 60 + 30, current.briefTimeMinutes)
        compose.onNodeWithText("Brief time · 07:30").assertIsDisplayed()

        compose.onNodeWithText("हिन्दी").performClick()
        assertEquals("hi", current.language)

        compose.onNodeWithText("Hinglish").performClick()
        assertEquals("hinglish", current.language)

        compose.onNodeWithContentDescription("Enable daily brief").performClick()
        assertFalse(current.briefEnabled)
    }

    @Test fun dailyBriefCardDisplaysBriefAndDismissesOnClick() {
        val sample = DailyBrief(
            runId = "run-ui-1",
            taskId = "task-brief-1",
            completedAt = 1_796_697_000L,
            title = "Aaj ka daily brief",
            body = "Aaj ke reminders:\n- Call Mummy (09:00)"
        )
        var active by mutableStateOf<DailyBrief?>(sample)
        var acknowledgedId: String? = null
        compose.setContent {
            WingmanTheme {
                Column(Modifier.padding(Space.m)) {
                    active?.let { brief ->
                        DailyBriefCard(
                            brief = brief,
                            timezone = "Asia/Kolkata",
                            busy = false,
                            onAcknowledge = {
                                acknowledgedId = it
                                active = null
                            }
                        )
                    }
                }
            }
        }

        compose.onNodeWithText("Aaj ka daily brief").assertIsDisplayed()
        compose.onNodeWithText("Call Mummy", substring = true).assertIsDisplayed()
        compose.onNodeWithText("Composed on this phone · no network").assertIsDisplayed()

        compose.onNodeWithText("Dismiss brief").performClick()
        assertEquals("run-ui-1", acknowledgedId)
        assertNull(active)
        compose.onNodeWithText("Aaj ka daily brief").assertDoesNotExist()
    }
}
