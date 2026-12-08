package io.wingman.app

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.annotation.StringRes
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import io.wingman.app.ui.*
import kotlinx.coroutines.delay

private data class NavDestination(
    val id: String,
    @param:StringRes val labelRes: Int,
    val glyph: ImageVector
)

private val destinations: List<NavDestination> = listOf(
    NavDestination("Companion", R.string.nav_companion, Glyphs.Companion),
    NavDestination("Memory", R.string.nav_memory, Glyphs.Memory),
    NavDestination("Reminders", R.string.nav_reminders, Glyphs.Reminders),
    NavDestination("Activity", R.string.nav_activity, Glyphs.Activity)
)

class MainActivity : ComponentActivity() {
    private var incomingSharedText by mutableStateOf<String?>(null)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        incomingSharedText = extractSharedText(intent)
        enableEdgeToEdge()
        setContent {
            WingmanTheme {
                WingmanRoot(
                    initialScreen = intent.getStringExtra("open_screen"),
                    incomingSharedText = incomingSharedText,
                    onConsumeSharedText = { incomingSharedText = null }
                )
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        extractSharedText(intent)?.let { incomingSharedText = it }
    }

    private fun extractSharedText(intent: Intent?): String? {
        if (intent?.action != Intent.ACTION_SEND) return null
        val text = intent.getStringExtra(Intent.EXTRA_TEXT)?.trim().orEmpty()
        val subject = intent.getStringExtra(Intent.EXTRA_SUBJECT)?.trim().orEmpty()
        return when {
            text.isNotEmpty() && subject.isNotEmpty() && !text.contains(subject) -> "$subject\n$text"
            text.isNotEmpty() -> text
            subject.isNotEmpty() -> subject
            else -> null
        }
    }
}

@Composable private fun WingmanRoot(
    initialScreen: String?,
    incomingSharedText: String? = null,
    onConsumeSharedText: () -> Unit = {},
    vm: WingmanViewModel = viewModel()
) {
    val state by vm.ui.collectAsStateWithLifecycle()
    ProvideWingmanLanguage(state.uiLanguage) {
        val palette = Wingman.palette
        var screen by rememberSaveable {
            mutableStateOf(if (initialScreen == "Tasks" || initialScreen == "Reminders") "Reminders" else "Companion")
        }
        var returnFromSettings by rememberSaveable { mutableStateOf("Companion") }
        var returnFromReminderHealth by rememberSaveable { mutableStateOf("Reminders") }
        val openSettings = { returnFromSettings = screen; screen = "Settings" }
        val openReminderHealth = { returnFromReminderHealth = screen; screen = ReminderHealthDestination }
        val goBack = {
            screen = when (screen) {
                "Settings" -> returnFromSettings
                ReminderHealthDestination -> returnFromReminderHealth
                else -> "Companion"
            }
        }
        val snackbar = remember { SnackbarHostState() }
        val haptics = LocalHapticFeedback.current
        var snackbarHeightPx by remember { mutableIntStateOf(0) }
        val snackbarClearance = with(LocalDensity.current) { snackbarHeightPx.toDp() }
        LaunchedEffect(state.notice) { state.notice?.let { snackbar.showSnackbar(it); vm.clearNotice() } }
        LaunchedEffect(incomingSharedText) {
            incomingSharedText?.let {
                vm.receiveSharedText(it)
                onConsumeSharedText()
            }
        }
        LaunchedEffect(state.openSettingsAfterCreate) {
            if (state.openSettingsAfterCreate) {
                returnFromSettings = "Companion"
                screen = "Settings"
                vm.consumeOpenSettingsAfterCreate()
            }
        }
        // Reminders run in the background; pick up their results whenever the app returns.
        var resumes by remember { mutableIntStateOf(0) }
        val sendingNow by rememberUpdatedState(state.sending)
        LifecycleResumeEffect(Unit) {
            // Never reload the transcript underneath a reply that is still streaming.
            if (resumes++ > 0 && !sendingNow) vm.refresh()
            onPauseOrDispose { }
        }
        BackHandler(screen != "Companion", onBack = goBack)
        val created = state.snapshot?.companion != null
        val showNavigation = created && !state.loading && screen != "Settings" && screen != ReminderHealthDestination
        val expanded = with(LocalDensity.current) { LocalWindowInfo.current.containerSize.width.toDp() } >= 840.dp
        val select: (String) -> Unit = { name ->
            if (screen != name) { haptics.performHapticFeedback(HapticFeedbackType.SegmentTick); screen = name }
        }
        // Busy indication appears only for work that is long enough to notice.
        var showBusy by remember { mutableStateOf(false) }
        LaunchedEffect(state.busy) { if (state.busy) { delay(350); showBusy = true } else showBusy = false }

        Scaffold(
            containerColor = palette.canvas,
            snackbarHost = {
                SnackbarHost(snackbar, Modifier.onSizeChanged { snackbarHeightPx = it.height }) { data ->
                    Snackbar(data, shape = MaterialTheme.shapes.small, containerColor = palette.ink,
                        contentColor = palette.canvas, actionColor = palette.canvas)
                }
            },
            bottomBar = { if (showNavigation && !expanded) WingmanNavigationBar(screen, select) }
        ) { padding ->
            Row(Modifier.fillMaxSize().padding(padding).consumeWindowInsets(padding)) {
                if (showNavigation && expanded) WingmanRail(screen, select)
                Box(Modifier.weight(1f).fillMaxHeight(), contentAlignment = Alignment.TopCenter) {
                    Column(Modifier.widthIn(max = 720.dp).fillMaxSize()) {
                        Box(Modifier.fillMaxWidth().height(2.dp)) {
                            androidx.compose.animation.AnimatedVisibility(showBusy && created, enter = fadeIn(tween(150)), exit = fadeOut(tween(250))) {
                                LinearProgressIndicator(Modifier.fillMaxWidth().height(2.dp), color = palette.sage, trackColor = palette.stone)
                            }
                        }
                        state.error?.let { error -> ErrorBanner(error, vm::clearError) }
                        val destination = if (state.loading) "Loading" else if (!created) "Welcome" else screen
                        val motion = Wingman.motion
                        val travel = with(LocalDensity.current) { 6.dp.roundToPx() }
                        AnimatedContent(destination, Modifier.weight(1f).fillMaxWidth(), label = "destination",
                            transitionSpec = {
                                if (motion) (fadeIn(tween(200, delayMillis = 40)) + slideInVertically(tween(240)) { travel }) togetherWith
                                    fadeOut(tween(110))
                                else EnterTransition.None togetherWith ExitTransition.None
                            }) { target ->
                            when (target) {
                                "Loading" -> Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                                    PairMark(Modifier.size(56.dp), Presence.Resting, description = wingmanString(R.string.loading_opening_wingman))
                                }
                                "Welcome" -> WelcomeScreen(state, vm)
                                "Companion" -> CompanionScreen(state, vm, onSettings = openSettings,
                                    onReminders = { select("Reminders") }, onMemory = { select("Memory") },
                                    onReminderHealth = openReminderHealth)
                                "Memory" -> MemoryScreen(state, vm, snackbarClearance, onSettings = openSettings)
                                "Reminders" -> RemindersScreen(state, vm, onSettings = openSettings, onReminderHealth = openReminderHealth)
                                "Activity" -> ActivityScreen(state, onSettings = openSettings)
                                "Settings" -> SettingsScreen(state, vm, onBack = goBack, onReminderHealth = openReminderHealth)
                                ReminderHealthDestination -> ReminderHealthRoute(onBack = goBack, onRefresh = { vm.refresh() })
                            }
                        }
                    }
                }
            }
        }
        state.sharedText?.let { shared ->
            ShareTargetSheet(
                sharedText = shared,
                companionCreated = created,
                busy = state.busy,
                scamChecking = state.scamChecking,
                scamResult = state.scamCheckResult,
                reminderProposal = state.shareReminderProposal,
                error = state.shareError,
                onDismiss = vm::dismissShareTarget,
                onSaveAsMemory = vm::saveSharedAsMemory,
                onProposeReminder = vm::proposeSharedReminder,
                onConfirmReminder = vm::confirmSharedReminder,
                onClearReminderProposal = vm::clearShareReminderProposal,
                onScamCheck = vm::runScamCheck
            )
        }
    }
}

@Composable private fun ErrorBanner(error: String, dismiss: () -> Unit) {
    val p = Wingman.palette
    Row(Modifier.fillMaxWidth().padding(horizontal = Space.l, vertical = Space.s)
        .background(p.dangerWash, MaterialTheme.shapes.small)
        .semantics { liveRegion = LiveRegionMode.Polite }
        .padding(start = Space.l), verticalAlignment = Alignment.CenterVertically) {
        StatusDot(p.danger)
        Spacer(Modifier.width(Space.m))
        Text(error, Modifier.weight(1f).padding(vertical = Space.m), style = MaterialTheme.typography.bodyMedium, color = p.ink)
        GlyphButton(Glyphs.Close, wingmanString(R.string.action_dismiss_error), dismiss)
    }
}

/** The selected destination is marked by the companion's sage stone, not a pill. */
@Composable private fun TabLabel(name: String, selected: Boolean) {
    Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(3.dp)) {
        Text(name, style = MaterialTheme.typography.labelSmall, maxLines = 1)
        StatusDot(if (selected) Wingman.palette.sage else androidx.compose.ui.graphics.Color.Transparent, size = 4.dp)
    }
}

@Composable private fun WingmanNavigationBar(screen: String, select: (String) -> Unit) {
    val p = Wingman.palette
    Column {
        Hairline()
        NavigationBar(containerColor = p.canvas, tonalElevation = 0.dp) {
            destinations.forEach { dest ->
                val selected = screen == dest.id
                NavigationBarItem(selected, onClick = { select(dest.id) },
                    icon = { Icon(dest.glyph, null, Modifier.size(24.dp)) },
                    label = { TabLabel(wingmanString(dest.labelRes), selected) },
                    colors = NavigationBarItemDefaults.colors(
                        indicatorColor = androidx.compose.ui.graphics.Color.Transparent,
                        selectedIconColor = p.ink, selectedTextColor = p.ink,
                        unselectedIconColor = p.inkMuted, unselectedTextColor = p.inkMuted
                    ))
            }
        }
    }
}

@Composable private fun WingmanRail(screen: String, select: (String) -> Unit) {
    val p = Wingman.palette
    Row {
        NavigationRail(containerColor = p.canvas, header = {
            PairMark(Modifier.padding(vertical = Space.l).size(32.dp))
        }) {
            destinations.forEach { dest ->
                val selected = screen == dest.id
                NavigationRailItem(selected, onClick = { select(dest.id) },
                    icon = { Icon(dest.glyph, null, Modifier.size(24.dp)) }, label = { TabLabel(wingmanString(dest.labelRes), selected) },
                    colors = NavigationRailItemDefaults.colors(
                        indicatorColor = androidx.compose.ui.graphics.Color.Transparent,
                        selectedIconColor = p.ink, selectedTextColor = p.ink,
                        unselectedIconColor = p.inkMuted, unselectedTextColor = p.inkMuted
                    ))
            }
        }
        VerticalDivider(color = p.line)
    }
}
