package io.wingman.app.ui

import android.graphics.Bitmap
import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.createEmptyComposeRule
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.wingman.app.MainActivity
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Run in its own freshly cleared development installation; no native storage hooks. */
@RunWith(AndroidJUnit4::class)
class CompanionJourneyTest {
    @get:Rule val compose = createEmptyComposeRule()
    private val instrumentation get() = InstrumentationRegistry.getInstrumentation()
    private val evidence get() = instrumentation.targetContext.filesDir.resolve("ui-journey").apply { mkdirs() }
    private val captures = mutableListOf<String>()

    private fun awaitNode(matcher: SemanticsMatcher, exists: Boolean = true) {
        compose.waitUntil(timeoutMillis = 20_000) {
            // Keep snackbar time under test control: repeated saves must work while
            // the identical prior success notice is still present.
            compose.mainClock.advanceTimeByFrame()
            compose.onAllNodes(matcher).fetchSemanticsNodes().isNotEmpty() == exists
        }
    }

    private fun showInList(matcher: SemanticsMatcher) {
        // Native reads and the debounced memory query complete outside Compose's
        // test clock. Wait for the actual list item, including lazy composition.
        compose.waitUntil(timeoutMillis = 20_000) {
            compose.mainClock.advanceTimeByFrame()
            try {
                compose.onNode(hasScrollToIndexAction()).performScrollToNode(matcher)
                compose.onNode(matcher).assertIsDisplayed()
                true
            } catch (_: AssertionError) {
                false
            }
        }
    }

    private fun capture(name: String) {
        compose.waitForIdle()
        val bitmap = checkNotNull(instrumentation.uiAutomation.takeScreenshot()) {
            "The actual Android window screenshot was unavailable"
        }
        evidence.resolve("$name.png").outputStream().use { output ->
            check(bitmap.compress(Bitmap.CompressFormat.PNG, 100, output))
        }
        bitmap.recycle()
        val roots = compose.onAllNodes(isRoot(), useUnmergedTree = true)
        val count = roots.fetchSemanticsNodes().size
        evidence.resolve("$name.txt").writeText((0 until count).joinToString("\n\n") {
            roots[it].printToString()
        })
        captures += name
    }

    private fun navigate(destination: String) {
        compose.onNodeWithContentDescription(destination).performClick()
        compose.mainClock.advanceTimeByFrame()
    }

    @Test fun createCorrectTwiceScheduleAndReopenThroughTheRealInterface() {
        compose.mainClock.autoAdvance = false
        var scenario = ActivityScenario.launch(MainActivity::class.java)
        try {
            awaitNode(hasText("One companion.\nOn your terms."))
            capture("01-onboarding")
            val nameField = hasText("Your companion’s name") and hasSetTextAction()
            showInList(nameField)
            compose.onNode(nameField).performTextReplacement("Finch")
            showInList(hasText("Create my companion"))
            compose.onNodeWithText("Create my companion").performClick()
            awaitNode(hasText("Talk to Finch"))
            capture("02-companion-home")

            navigate("Memory")
            awaitNode(hasText("Add a memory"))
            showInList(hasText("Add a memory"))
            compose.onNodeWithText("Add a memory").performClick()
            awaitNode(hasText("What should I remember?"))
            val memoryField = hasText("Memory") and hasSetTextAction()
            compose.onNode(memoryField).performTextReplacement("I prefer quiet mornings.")
            awaitNode(hasText("Save memory") and isEnabled())
            compose.onNodeWithText("Save memory").performClick()
            awaitNode(isDialog(), exists = false)
            awaitNode(hasText("Memory saved."))

            // Both edits occur without dismissing or waiting out the first notice.
            // A dialog tied only to equal snackbar text would remain open here.
            listOf("I prefer quiet evenings.", "I prefer calm afternoons.").forEach { corrected ->
                compose.onNodeWithText("Memory saved.").assertExists()
                showInList(hasContentDescription("Edit memory"))
                compose.onNodeWithContentDescription("Edit memory").performClick()
                awaitNode(hasText("Correct this memory"))
                compose.onNode(memoryField).performTextReplacement(corrected)
                awaitNode(memoryField and hasText(corrected))
                compose.onNodeWithText("Save memory").performClick()
                awaitNode(isDialog(), exists = false)
                showInList(hasText(corrected))
            }
            capture("03-memory-after-two-corrections")

            navigate("Tasks")
            val requestField = hasText("What should I remind you about?") and hasSetTextAction()
            awaitNode(hasText("Make a little\nroom for later."))
            showInList(requestField)
            compose.onNode(requestField).performTextReplacement("Remind me in 1 day to review the UI fixture")
            showInList(hasText("Review reminder"))
            compose.onNodeWithText("Review reminder").performClick()
            awaitNode(hasText("Does this look right?"))
            compose.onNodeWithText("This is a reminder on this device. It does not perform research or contact anyone.").assertExists()
            capture("04-reminder-review")
            compose.onNodeWithText("Save reminder").performClick()
            awaitNode(isDialog(), exists = false)
            showInList(hasText("review the UI fixture"))
            compose.onNodeWithText("Scheduled").assertExists()
            capture("05-saved-reminder")

            scenario.recreate()
            awaitNode(hasContentDescription("Tasks"))
            showInList(hasText("review the UI fixture"))
            compose.onNodeWithText("Scheduled").assertExists()

            // Closing and relaunching creates a new Activity and ViewModel. Data
            // must load from the real store, rather than the previous UI state.
            scenario.close()
            scenario = ActivityScenario.launch(MainActivity::class.java)
            awaitNode(hasText("Talk to Finch"))
            capture("06-reopened-home")
            navigate("Memory")
            awaitNode(hasText("Add a memory"))
            showInList(hasText("I prefer calm afternoons."))
            compose.onNodeWithText("I prefer quiet mornings.").assertDoesNotExist()
            compose.onNodeWithText("I prefer quiet evenings.").assertDoesNotExist()
            capture("07-reopened-memory")
            navigate("Tasks")
            awaitNode(hasText("Make a little\nroom for later."))
            showInList(hasText("review the UI fixture"))
            compose.onNodeWithText("Scheduled").assertExists()
            capture("08-reopened-reminder")
            evidence.resolve("result.json").writeText(JSONObject()
                .put("passed", true)
                .put("scope", "Real packaged Compose interface, native storage, activity recreation and fresh Activity/ViewModel relaunch")
                .put("process_death_test", false)
                .put("live_provider_test", false)
                .put("screenshots", JSONArray(captures.map { "$it.png" }))
                .put("memory_corrections", 2)
                .put("reminder_reviewed_and_saved", true)
                .toString(2) + "\n")
        } finally {
            scenario.close()
            compose.mainClock.autoAdvance = true
        }
    }
}
