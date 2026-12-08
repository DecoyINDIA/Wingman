package io.wingman.app.ui

import android.graphics.Bitmap
import android.os.Build
import android.view.View
import android.view.ViewTreeObserver
import android.view.inputmethod.InputMethodManager
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.createEmptyComposeRule
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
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
import java.util.concurrent.ExecutionException
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit

/** Run in its own freshly cleared development installation; no native storage hooks. */
@RunWith(AndroidJUnit4::class)
class CompanionJourneyTest {
    @get:Rule val compose = createEmptyComposeRule()
    private val instrumentation get() = InstrumentationRegistry.getInstrumentation()
    private val evidence get() = instrumentation.targetContext.filesDir.resolve("ui-journey").apply { mkdirs() }
    private val captures = mutableListOf<String>()
    private val captureModes = linkedMapOf<String, String>()
    private var correctionAttempt = 0

    private fun awaitNode(matcher: SemanticsMatcher, exists: Boolean = true) {
        compose.waitUntil(timeoutMillis = 20_000) {
            // Keep snackbar time under test control: repeated saves must work while
            // the identical prior success notice is still present.
            compose.mainClock.advanceTimeByFrame()
            compose.onAllNodes(matcher).fetchSemanticsNodes().isNotEmpty() == exists
        }
    }

    private fun dismissKeyboard(scenario: ActivityScenario<MainActivity>) {
        scenario.onActivity { activity ->
            WindowCompat.getInsetsController(activity.window, activity.window.decorView)
                .hide(WindowInsetsCompat.Type.ime())
            // API 30 does not reliably honour the insets-controller IME hide (the
            // keyboard stayed visible on the low-RAM 320dp profile), so also ask the
            // input method manager directly. The wait below still requires it hidden.
            val focused = activity.currentFocus ?: activity.window.decorView
            activity.getSystemService(InputMethodManager::class.java)
                ?.hideSoftInputFromWindow(focused.windowToken, 0)
        }
        compose.waitUntil(timeoutMillis = 5_000) {
            compose.mainClock.advanceTimeByFrame()
            var visible = false
            scenario.onActivity { activity ->
                visible = ViewCompat.getRootWindowInsets(activity.window.decorView)
                    ?.isVisible(WindowInsetsCompat.Type.ime()) == true
            }
            !visible
        }
    }

    private fun showInList(matcher: SemanticsMatcher, clearOfMemoryNotice: Boolean = false) {
        // Native reads and the debounced memory query complete outside Compose's
        // test clock. Seek one item at a time, allowing a frame between seeks.
        // performScrollToNode uses an internal animated-scroll loop that cannot
        // progress with our clock paused and cannot be bounded by this wait.
        var nextIndex = 0
        var seeks = 0
        compose.waitUntil(timeoutMillis = 20_000) {
            compose.mainClock.advanceTimeByFrame()
            val target = try {
                compose.onNode(matcher).assertIsDisplayed().fetchSemanticsNode()
            } catch (_: AssertionError) {
                // The target can still be outside the composed viewport.
                null
            }
            if (target != null) {
                if (!clearOfMemoryNotice) return@waitUntil true
                val bounds = target.boundsInRoot
                val fullyVisible = bounds.width + 0.5f >= target.size.width &&
                    bounds.height + 0.5f >= target.size.height
                // Keep the entire edit control exposed, with one pixel for touch
                // rounding, while the unchanged success notice remains visible.
                if (fullyVisible && bounds.bottom + 1f <= memoryNoticeSurfaceBounds().top) {
                    return@waitUntil true
                }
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

    private fun memoryNoticeSurfaceBounds(): Rect {
        val notice = compose.onNodeWithText("Memory saved.").assertIsDisplayed().fetchSemanticsNode()
        val host = compose.onNode(
            SemanticsMatcher.keyIsDefined(SemanticsProperties.LiveRegion) and
                hasAnyDescendant(hasText("Memory saved."))
        ).fetchSemanticsNode()
        // The emitted Material semantics have a live-region host with one painted
        // Surface child containing the notice. Host padding is not that surface.
        return host.children.single { it.boundsInRoot.contains(notice.boundsInRoot.center) }.boundsInRoot
    }

    private fun recordMemoryTouch(matcher: SemanticsMatcher) {
        compose.onNodeWithText("Memory saved.").assertIsDisplayed()
        val target = compose.onNode(matcher).assertIsDisplayed().fetchSemanticsNode()
        val bounds = target.boundsInRoot
        val surface = memoryNoticeSurfaceBounds()
        check(bounds.width + 0.5f >= target.size.width && bounds.height + 0.5f >= target.size.height) {
            "The edit control is clipped before its physical tap"
        }
        check(bounds.bottom + 1f <= surface.top) { "The success notice covers the edit control" }
        fun rectangle(value: Rect) = JSONObject().put("left", value.left).put("top", value.top)
            .put("right", value.right).put("bottom", value.bottom)
        evidence.resolve("edit-$correctionAttempt-before-touch.json").writeText(JSONObject()
            .put("coordinate_space", "same Compose root pixels")
            .put("button", rectangle(bounds)).put("snackbar_surface", rectangle(surface))
            .put("touch_center_x", bounds.center.x).put("touch_center_y", bounds.center.y)
            .put("unchanged_notice_visible", true).put("physical_touch", true).toString(2) + "\n")
        writeSemantics("edit-$correctionAttempt-before-touch")
        // Neither geometry collection nor scrolling may age out the regression.
        compose.onNodeWithText("Memory saved.").assertIsDisplayed()
    }

    private fun writeSemantics(name: String) {
        val roots = compose.onAllNodes(isRoot(), useUnmergedTree = true)
        val count = roots.fetchSemanticsNodes().size
        evidence.resolve("$name.txt").writeText((0 until count).joinToString("\n\n") {
            roots[it].printToString()
        })
    }

    private fun capture(name: String) {
        compose.mainClock.advanceTimeBy(480)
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
        writeSemantics(name)
        captures += name
    }

    private fun retainFailureEvidence(original: Throwable) {
        // Diagnostic collection must not replace the failed assertion or hold the
        // test indefinitely if the UI itself has stopped responding.
        val recorder = Executors.newSingleThreadExecutor { action ->
            Thread(action, "wingman-ui-failure").apply { isDaemon = true }
        }
        val pending = recorder.submit {
            evidence.resolve("99-failure.json").writeText(JSONObject()
                .put("error_type", original.javaClass.name).put("message", original.message)
                .put("last_memory_correction", correctionAttempt).toString(2) + "\n")
            writeSemantics("99-failure")
            capture("99-failure")
        }
        try {
            pending.get(10, TimeUnit.SECONDS)
        } catch (error: ExecutionException) {
            original.addSuppressed(error.cause ?: error)
        } catch (error: InterruptedException) {
            original.addSuppressed(error)
            Thread.currentThread().interrupt()
        } catch (error: Exception) {
            original.addSuppressed(error)
        } finally {
            pending.cancel(true)
            recorder.shutdownNow()
        }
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
        // Exiting and entering destinations can both expose scroll semantics
        // until the shared transition settles.
        compose.mainClock.advanceTimeBy(560)
    }

    @Test fun createCorrectTwiceScheduleAndReopenThroughTheRealInterface() {
        compose.mainClock.autoAdvance = false
        var scenario = ActivityScenario.launch(MainActivity::class.java)
        var failure: Throwable? = null
        try {
            awaitNode(hasText("Who will be at your side?"))
            capture("01-onboarding")
            val ageCheck = hasText("I confirm I am 18 years or older") and hasClickAction()
            showInList(ageCheck)
            compose.onNode(ageCheck).performClick()
            val nameField = hasText("Your companion’s name") and hasSetTextAction()
            showInList(nameField)
            compose.onNode(nameField).performTextReplacement("Finch")
            dismissKeyboard(scenario)
            showInList(hasText("Start without AI"))
            compose.onNodeWithText("Start without AI").performClick()
            awaitNode(hasText("On this phone only"))
            awaitNode(nameField, exists = false)
            compose.onNode(hasText("Finch") and !hasSetTextAction()).assertIsDisplayed()
            compose.onNodeWithText("Connect a provider").assertExists()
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
            listOf("I prefer quiet evenings.", "I prefer calm afternoons.").forEachIndexed { index, corrected ->
                correctionAttempt = index + 1
                compose.onNodeWithText("Memory saved.").assertExists()
                val editMemory = hasContentDescription("Edit memory") and isEnabled()
                showInList(editMemory, clearOfMemoryNotice = true)
                recordMemoryTouch(editMemory)
                compose.onNode(editMemory).performClick()
                awaitNode(hasText("Correct this memory"))
                compose.onNode(memoryField).performTextReplacement(corrected)
                awaitNode(memoryField and hasText(corrected))
                compose.onNodeWithText("Save memory").performClick()
                awaitNode(isDialog(), exists = false)
                showInList(hasText(corrected))
            }
            capture("03-memory-after-two-corrections")

            navigate("Reminders")
            val requestField = hasText("What should I remind you about?") and hasSetTextAction()
            awaitNode(hasText("Reminders"))
            showInList(requestField)
            compose.onNode(requestField).performTextReplacement("Remind me in 1 day to review the UI fixture")
            val reviewReminder = hasText("Review reminder") and isEnabled()
            showInList(reviewReminder)
            compose.onNode(reviewReminder).performClick()
            awaitNode(hasText("Does this look right?"))
            val saveReminder = hasText("Save reminder") and isEnabled()
            awaitNode(saveReminder)
            compose.onNode(hasText("review the UI fixture") and hasAnyAncestor(isDialog()))
                .assertIsDisplayed()
            compose.onNodeWithText("One-time reminder").assertIsDisplayed()
            compose.onNodeWithText("This is a reminder on this device. It does not perform research or contact anyone.").assertExists()
            capture("04-reminder-review")
            compose.onNode(saveReminder).performClick()
            awaitNode(isDialog(), exists = false)
            showInList(hasText("review the UI fixture"))
            compose.onNodeWithText("Scheduled").assertExists()
            capture("05-saved-reminder")

            scenario.recreate()
            awaitNode(navigationTab("Reminders") and isSelected())
            showInList(hasText("review the UI fixture"))
            compose.onNodeWithText("Scheduled").assertExists()

            // Closing and relaunching creates a new Activity and ViewModel. Data
            // must load from the real store, rather than the previous UI state.
            scenario.close()
            scenario = ActivityScenario.launch(MainActivity::class.java)
            awaitNode(hasText("On this phone only"))
            compose.onNode(hasText("Finch") and !hasSetTextAction()).assertExists()
            capture("06-reopened-home")
            navigate("Memory")
            awaitNode(hasText("Add a memory"))
            showInList(hasText("I prefer calm afternoons."))
            compose.onNodeWithText("I prefer quiet mornings.").assertDoesNotExist()
            compose.onNodeWithText("I prefer quiet evenings.").assertDoesNotExist()
            capture("07-reopened-memory")
            navigate("Reminders")
            awaitNode(hasText("Reminders"))
            showInList(hasText("review the UI fixture"))
            compose.onNodeWithText("Scheduled").assertExists()
            capture("08-reopened-reminder")
            navigate("Companion")
            awaitNode(hasText("Connect a provider"))
            compose.onNodeWithContentDescription("Send message").assertIsNotEnabled()
            capture("09-chat-empty")
            compose.onNodeWithContentDescription("Conversation history").performClick()
            awaitNode(hasText("No conversations yet."))
            capture("10-chat-history")
            instrumentation.sendKeyDownUpSync(android.view.KeyEvent.KEYCODE_BACK)
            awaitNode(hasText("No conversations yet."), exists = false)
            awaitNode(navigationTab("Companion") and isSelected())
            val connectProvider = hasText("Connect a provider") and isEnabled()
            compose.onNode(connectProvider).assertIsDisplayed().performClick()
            awaitNode(hasText("Edit companion"))
            capture("11-settings")
            showInList(hasText("Enable daily brief"))
            val briefToggle = hasContentDescription("Enable daily brief") and isEnabled()
            awaitNode(briefToggle)
            compose.onNode(briefToggle).performClick()
            val briefTimeRow = hasText("Brief time · 08:00") and hasClickAction() and isEnabled()
            showInList(briefTimeRow)
            awaitNode(briefTimeRow)
            compose.onNode(briefTimeRow).performClick()
            awaitNode(hasText("Daily brief time"))
            compose.onNodeWithText("09:00").performClick()
            compose.onNodeWithText("Save").performClick()
            awaitNode(isDialog(), exists = false)
            val updatedBriefTime = hasText("Brief time · 09:00") and hasClickAction() and isEnabled()
            showInList(updatedBriefTime)
            awaitNode(updatedBriefTime)
            val hinglishChip = hasText("Hinglish") and isEnabled()
            showInList(hinglishChip)
            compose.onNode(hinglishChip).performClick()
            awaitNode(hinglishChip and isSelected())
            showInList(hasText("Edit companion") and isEnabled())
            compose.onNodeWithText("Edit companion").performClick()
            awaitNode(hasText("Permanent instructions") and hasSetTextAction())
            capture("12-companion-editor")
            compose.onNodeWithText("Cancel").performClick()
            awaitNode(isDialog(), exists = false)
            compose.onNodeWithContentDescription("Back").performClick()
            awaitNode(navigationTab("Companion") and isSelected())
            navigate("Activity")
            awaitNode(hasText("What was saved", substring = true))
            capture("13-activity")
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
        } catch (error: Throwable) {
            failure = error
            runCatching { retainFailureEvidence(error) }.onFailure { error.addSuppressed(it) }
            throw error
        } finally {
            try {
                scenario.close()
            } catch (cleanup: Throwable) {
                val original = failure
                if (original != null) original.addSuppressed(cleanup) else throw cleanup
            } finally {
                compose.mainClock.autoAdvance = true
            }
        }
    }
}
