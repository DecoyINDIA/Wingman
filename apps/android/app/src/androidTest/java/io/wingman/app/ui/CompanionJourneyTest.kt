package io.wingman.app.ui

import android.graphics.Bitmap
import android.os.Build
import android.view.View
import android.view.ViewTreeObserver
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.createEmptyComposeRule
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.espresso.Espresso.onView
import androidx.test.espresso.matcher.RootMatchers.isDialog as isAndroidDialog
import androidx.test.espresso.matcher.ViewMatchers.isRoot as isAndroidRoot
import androidx.test.platform.graphics.HardwareRendererCompat
import androidx.test.platform.app.InstrumentationRegistry
import io.wingman.app.MainActivity
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/** Run in its own freshly cleared development installation; no native storage hooks. */
@RunWith(AndroidJUnit4::class)
class CompanionJourneyTest {
    @get:Rule val compose = createEmptyComposeRule()
    private val instrumentation get() = InstrumentationRegistry.getInstrumentation()
    private val evidence get() = instrumentation.targetContext.filesDir.resolve("ui-journey").apply { mkdirs() }
    private val captures = mutableListOf<String>()
    private val captureModes = linkedMapOf<String, String>()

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
        // test clock. Seek one item at a time, allowing a frame between seeks.
        // performScrollToNode uses an internal animated-scroll loop that cannot
        // progress with our clock paused and cannot be bounded by this wait.
        var nextIndex = 0
        var seeks = 0
        compose.waitUntil(timeoutMillis = 20_000) {
            compose.mainClock.advanceTimeByFrame()
            try {
                compose.onNode(matcher).assertIsDisplayed()
                return@waitUntil true
            } catch (_: AssertionError) {
                // The target can still be outside the composed viewport.
            }
            if (++seeks > 128) {
                throw AssertionError("No displayed node after 128 bounded list seeks: ${matcher.description}")
            }
            val list = compose.onNode(hasScrollToIndexAction())
            val axis = list.fetchSemanticsNode().config[SemanticsProperties.VerticalScrollAxisRange]
            if (axis.value() >= axis.maxValue()) nextIndex = 0
            try {
                // ScrollToIndex calls scrollToItem, not an animated ScrollBy.
                // This is one bounded semantics action, not a search loop.
                list.performScrollToIndex(nextIndex)
                nextIndex += 1
            } catch (error: IllegalArgumentException) {
                // A just-refreshed list can shrink between reading its range
                // and seeking. Restart only for that explicit index boundary.
                if (error.message?.startsWith("Can't scroll to index ") != true) throw error
                nextIndex = 0
            }
            compose.mainClock.advanceTimeByFrame()
            false
        }
    }

    private fun capture(name: String) {
        compose.waitForIdle()
        val dialogPresent = compose.onAllNodes(isDialog()).fetchSemanticsNodes().isNotEmpty()
        val bitmap: Bitmap
        if (dialogPresent && Build.VERSION.SDK_INT < 28) {
            // Compose's public PixelCopy helper explicitly rejects pre-28 dialogs.
            bitmap = captureLegacyDialogDisplay()
            captureModes[name] = "full_display_after_dialog_draw_pre28"
        } else {
            // This pinned public helper forces an actual redraw, waits for OnDraw
            // or frame commit, then waits for PixelCopy. Its waits are bounded.
            val target = if (dialogPresent) compose.onNode(isDialog()) else compose.onRoot()
            bitmap = target.captureToImage().asAndroidBitmap()
            captureModes[name] = if (dialogPresent) "rendered_dialog_window" else "rendered_app_window"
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

    private fun captureLegacyDialogDisplay(): Bitmap {
        var dialogView: View? = null
        onView(isAndroidRoot()).inRoot(isAndroidDialog()).check { view, error ->
            if (error != null) throw error
            dialogView = view
        }
        val view = checkNotNull(dialogView)
        val drawingWasEnabled = HardwareRendererCompat.isDrawingEnabled()
        val drawn = CountDownLatch(1)
        var observer: ViewTreeObserver? = null
        var handled = false
        val listener = ViewTreeObserver.OnDrawListener {
            if (!handled) {
                handled = true
                // Wait for the actual draw and the following Android frame. This
                // does not advance the controlled Compose/snackbar clock.
                view.postOnAnimation { view.post { drawn.countDown() } }
            }
        }
        var captureFailure: Throwable? = null
        try {
            HardwareRendererCompat.setDrawingEnabled(true)
            instrumentation.runOnMainSync {
                observer = view.viewTreeObserver
                observer?.addOnDrawListener(listener)
                view.invalidate()
            }
            check(drawn.await(5, TimeUnit.SECONDS)) { "The pre-28 dialog did not draw within five seconds" }
            return checkNotNull(instrumentation.uiAutomation.takeScreenshot()) {
                "The actual Android dialog display screenshot was unavailable"
            }
        } catch (error: Throwable) {
            captureFailure = error
            throw error
        } finally {
            val cleanupErrors = mutableListOf<Throwable>()
            runCatching {
                instrumentation.runOnMainSync {
                    observer?.takeIf { it.isAlive }?.removeOnDrawListener(listener)
                }
            }.onFailure { cleanupErrors += it }
            runCatching { HardwareRendererCompat.setDrawingEnabled(drawingWasEnabled) }
                .onFailure { cleanupErrors += it }
            val original = captureFailure
            if (original != null) {
                cleanupErrors.forEach { original.addSuppressed(it) }
            } else if (cleanupErrors.isNotEmpty()) {
                val first = cleanupErrors.removeAt(0)
                cleanupErrors.forEach { first.addSuppressed(it) }
                throw first
            }
        }
    }

    private fun navigationTab(destination: String): SemanticsMatcher =
        hasText(destination) and hasClickAction() and
            SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Tab)

    private fun navigate(destination: String) {
        // Material navigation clears the icon's description from merged semantics;
        // users activate the labelled tab, whose role and click action are exposed.
        val tab = navigationTab(destination)
        awaitNode(tab and isEnabled())
        compose.onNode(tab).assertIsDisplayed().performClick()
        awaitNode(tab and isSelected())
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
            val addMemory = hasText("Add a memory") and isEnabled()
            showInList(addMemory)
            compose.onNode(addMemory).performClick()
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
                val editMemory = hasContentDescription("Edit memory") and isEnabled()
                showInList(editMemory)
                compose.onNode(editMemory).performClick()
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
            val reviewReminder = hasText("Review reminder") and isEnabled()
            showInList(reviewReminder)
            compose.onNode(reviewReminder).performClick()
            awaitNode(hasText("Does this look right?"))
            val saveReminder = hasText("Save reminder") and isEnabled()
            awaitNode(saveReminder)
            compose.onNodeWithText("This is a reminder on this device. It does not perform research or contact anyone.").assertExists()
            capture("04-reminder-review")
            compose.onNode(saveReminder).performClick()
            awaitNode(isDialog(), exists = false)
            showInList(hasText("review the UI fixture"))
            compose.onNodeWithText("Scheduled").assertExists()
            capture("05-saved-reminder")

            scenario.recreate()
            awaitNode(navigationTab("Tasks") and isSelected())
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
                .put("capture_modes", JSONObject(captureModes))
                .put("memory_corrections", 2)
                .put("reminder_reviewed_and_saved", true)
                .toString(2) + "\n")
        } finally {
            scenario.close()
            compose.mainClock.autoAdvance = true
        }
    }
}
