package io.wingman.app

import android.os.Bundle
import android.animation.ValueAnimator
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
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
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import io.wingman.app.ui.*

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { WingmanTheme { WingmanRoot(intent.getStringExtra("open_screen")) } }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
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
    var snackbarHeightPx by remember { mutableIntStateOf(0) }
    val snackbarClearance = with(LocalDensity.current) { snackbarHeightPx.toDp() }
    LaunchedEffect(state.notice) {
        state.notice?.let { snackbar.showSnackbar(it); vm.clearNotice() }
    }
    BackHandler(screen != "Home", onBack = goBack)
    val created = state.snapshot?.companion != null
    Scaffold(
        snackbarHost = { SnackbarHost(snackbar, Modifier.onSizeChanged { snackbarHeightPx = it.height }) },
        topBar = {
            if (created) TopAppBar(
                title = { Text(if (screen == "Home") "wingman" else screen, style = MaterialTheme.typography.titleLarge) },
                navigationIcon = {
                    if (screen == "Settings" || screen == "Activity") IconButton(onClick = goBack) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, "Back")
                    } else WingMark(Modifier.padding(start = 16.dp, end = 8.dp).size(30.dp))
                },
                actions = {
                    IconButton(onClick = vm::refresh, enabled = !state.busy && !state.sending) { Icon(Icons.Default.Refresh, "Refresh saved state") }
                    if (screen != "Settings") IconButton(onClick = openSettings) { Icon(Icons.Default.Settings, "Settings") }
                },
                colors = TopAppBarDefaults.topAppBarColors(containerColor = MaterialTheme.colorScheme.background))
        },
        bottomBar = {
            if (created && screen !in listOf("Settings", "Activity")) NavigationBar(containerColor = MaterialTheme.colorScheme.surface) {
                listOf("Home" to Icons.Default.Home, "Chat" to Icons.Default.Email,
                    "Memory" to Icons.Default.Favorite, "Tasks" to Icons.Default.DateRange).forEach { (name, icon) ->
                    NavigationBarItem(selected = screen == name, onClick = { screen = name },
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
        Box(Modifier.fillMaxSize().padding(padding).consumeWindowInsets(padding), contentAlignment = Alignment.TopCenter) {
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
            key(destination) {
                var entered by remember { mutableStateOf(!ValueAnimator.areAnimatorsEnabled()) }
                LaunchedEffect(Unit) { entered = true }
                val offset by animateFloatAsState(
                    if (entered) 0f else 1f,
                    spring(dampingRatio = Spring.DampingRatioNoBouncy, stiffness = Spring.StiffnessMediumLow),
                    label = "Destination entrance"
                )
                val travel = with(LocalDensity.current) { 8.dp.toPx() }
                Box(Modifier.fillMaxSize().graphicsLayer { translationY = offset * travel }) {
            when {
                state.loading -> Column(Modifier.align(Alignment.Center), horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(16.dp)) {
                    WingMark(Modifier.size(56.dp))
                    LinearProgressIndicator(Modifier.width(88.dp))
                    Muted("Opening Wingman…")
                }
                !created -> WelcomeScreen(state, vm)
                screen == "Home" -> HomeScreen(state, onChat = { screen = "Chat" },
                    onSettings = openSettings, onTasks = { screen = "Tasks" },
                    onActivity = { screen = "Activity" }, onConversation = { vm.openConversation(it); screen = "Chat" })
                screen == "Chat" -> ConversationScreen(state, vm, onSettings = openSettings)
                screen == "Memory" -> MemoryScreen(state, vm, snackbarClearance)
                screen == "Tasks" -> TasksScreen(state, vm)
                screen == "Settings" -> SettingsScreen(state, vm)
                screen == "Activity" -> ActivityScreen(state)
            }
                }
            }
        }
        }
    }
}
