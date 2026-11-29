package io.wingman.app

import android.animation.ValueAnimator
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.ExperimentalSharedTransitionApi
import androidx.compose.animation.SharedTransitionLayout
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.*
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.*
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import io.wingman.app.ui.*

private val primaryDestinations = listOf(
    "Home" to Icons.Default.Home, "Chat" to Icons.Default.Email,
    "Memory" to Icons.Default.Favorite, "Tasks" to Icons.Default.DateRange
)

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { WingmanTheme { WingmanRoot(intent.getStringExtra("open_screen")) } }
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalSharedTransitionApi::class)
@Composable private fun WingmanRoot(initialScreen: String?, vm: WingmanViewModel = viewModel()) {
    val state by vm.ui.collectAsStateWithLifecycle()
    var screen by rememberSaveable { mutableStateOf(if (initialScreen == "Tasks") "Tasks" else "Home") }
    var returnFromSettings by rememberSaveable { mutableStateOf("Home") }
    val openSettings = {
        returnFromSettings = screen
        screen = "Settings"
    }
    val goBack = { screen = if (screen == "Settings") returnFromSettings else "Home" }
    val snackbar = remember { SnackbarHostState() }
    val haptics = LocalHapticFeedback.current
    var snackbarHeightPx by remember { mutableIntStateOf(0) }
    val snackbarClearance = with(LocalDensity.current) { snackbarHeightPx.toDp() }
    LaunchedEffect(state.notice) {
        state.notice?.let { snackbar.showSnackbar(it); vm.clearNotice() }
    }
    BackHandler(screen != "Home", onBack = goBack)
    val created = state.snapshot?.companion != null
    val showNavigation = created && screen != "Settings" && screen != "Activity"
    val expanded = LocalConfiguration.current.screenWidthDp >= 840
    val selectDestination: (String) -> Unit = { name ->
        if (screen != name) {
            haptics.performHapticFeedback(HapticFeedbackType.SegmentTick)
            screen = name
        }
    }
    Scaffold(
        snackbarHost = { SnackbarHost(snackbar, Modifier.onSizeChanged { snackbarHeightPx = it.height }) },
        topBar = {
            if (created) TopAppBar(
                title = { Text(if (screen == "Home") "wingman" else screen, style = MaterialTheme.typography.titleLarge) },
                navigationIcon = {
                    if (screen == "Settings" || screen == "Activity") IconButton(onClick = goBack) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, "Back")
                    } else WingMark(Modifier.padding(start = 16.dp, end = 8.dp).size(30.dp), small = true)
                },
                actions = {
                    IconButton(onClick = vm::refresh, enabled = !state.busy && !state.sending) { Icon(Icons.Default.Refresh, "Refresh saved state") }
                    if (screen != "Settings") IconButton(onClick = openSettings) { Icon(Icons.Default.Settings, "Settings") }
                },
                colors = TopAppBarDefaults.topAppBarColors(containerColor = MaterialTheme.colorScheme.background))
        },
        bottomBar = {
            if (showNavigation && !expanded) NavigationBar(containerColor = MaterialTheme.colorScheme.surface) {
                primaryDestinations.forEach { (name, icon) ->
                    NavigationBarItem(selected = screen == name, onClick = { selectDestination(name) },
                        icon = { Icon(icon, null) }, label = { Text(name) },
                        colors = NavigationBarItemDefaults.colors(
                            indicatorColor = MaterialTheme.colorScheme.primaryContainer,
                            selectedIconColor = MaterialTheme.colorScheme.onPrimaryContainer,
                            selectedTextColor = MaterialTheme.colorScheme.primary
                        ))
                }
            }
        }
    ) { padding ->
        Row(Modifier.fillMaxSize().padding(padding).consumeWindowInsets(padding)) {
            if (showNavigation && expanded) NavigationRail(containerColor = MaterialTheme.colorScheme.surfaceContainerLow) {
                primaryDestinations.forEach { (name, icon) ->
                    NavigationRailItem(
                        selected = screen == name,
                        onClick = { selectDestination(name) },
                        icon = { Icon(icon, null) },
                        label = { Text(name) },
                        colors = NavigationRailItemDefaults.colors(
                            indicatorColor = MaterialTheme.colorScheme.primaryContainer,
                            selectedIconColor = MaterialTheme.colorScheme.onPrimaryContainer,
                            selectedTextColor = MaterialTheme.colorScheme.primary
                        )
                    )
                }
            }
            Box(Modifier.weight(1f).fillMaxHeight(), contentAlignment = Alignment.TopCenter) {
                Column(Modifier.widthIn(max = 680.dp).fillMaxSize()) {
                    state.error?.let { error ->
                        Surface(color = MaterialTheme.colorScheme.errorContainer, modifier = Modifier.fillMaxWidth()
                            .semantics { liveRegion = LiveRegionMode.Polite }) {
                            Row(Modifier.padding(start = 16.dp, top = 8.dp, bottom = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                                Text(error, modifier = Modifier.weight(1f), color = MaterialTheme.colorScheme.onErrorContainer,
                                    style = MaterialTheme.typography.bodyMedium)
                                IconButton(onClick = vm::clearError) { Icon(Icons.Default.Close, "Dismiss error") }
                            }
                        }
                    }
                    if (state.busy && created) LinearProgressIndicator(Modifier.fillMaxWidth())
                    val destination = if (state.loading) "Loading" else if (!created) "Welcome" else screen
                    val travel = with(LocalDensity.current) { 8.dp.roundToPx() }
                    val motionEnabled = ValueAnimator.areAnimatorsEnabled()
                    SharedTransitionLayout(Modifier.weight(1f).fillMaxWidth()) {
                        AnimatedContent(destination, Modifier.fillMaxSize(), label = "Wingman destination",
                            transitionSpec = {
                                if (motionEnabled) {
                                    (fadeIn(tween(180)) + slideInVertically(spring(
                                        dampingRatio = Spring.DampingRatioNoBouncy,
                                        stiffness = Spring.StiffnessMediumLow
                                    )) { travel }) togetherWith fadeOut(tween(105))
                                } else {
                                    EnterTransition.None togetherWith ExitTransition.None
                                }
                            }) { target ->
                            val mark = if (motionEnabled && target in listOf("Welcome", "Home", "Chat", "Settings")) {
                                Modifier.sharedElement(rememberSharedContentState("companion-wing"), this@AnimatedContent)
                            } else Modifier
                            when (target) {
                                "Loading" -> Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                                    Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(16.dp)) {
                                        WingMark(Modifier.size(56.dp), decorative = true)
                                        LinearProgressIndicator(Modifier.width(88.dp))
                                        Muted("Opening Wingman…")
                                    }
                                }
                                "Welcome" -> WelcomeScreen(state, vm, mark)
                                "Home" -> HomeScreen(
                                    state, mark, onChat = { screen = "Chat" }, onSettings = openSettings,
                                    onMemory = { screen = "Memory" }, onTasks = { screen = "Tasks" },
                                    onActivity = { screen = "Activity" },
                                    onConversation = { vm.openConversation(it); screen = "Chat" }
                                )
                                "Chat" -> ConversationScreen(state, vm, mark, onSettings = openSettings)
                                "Memory" -> MemoryScreen(state, vm, snackbarClearance)
                                "Tasks" -> TasksScreen(state, vm)
                                "Settings" -> SettingsScreen(state, vm, mark)
                                "Activity" -> ActivityScreen(state)
                            }
                        }
                    }
                }
            }
        }
    }
}
