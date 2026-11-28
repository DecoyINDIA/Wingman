package io.wingman.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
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
import androidx.compose.ui.platform.LocalDensity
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
    var screen by rememberSaveable { mutableStateOf(initialScreen ?: "Home") }
    val snackbar = remember { SnackbarHostState() }
    var snackbarHeightPx by remember { mutableIntStateOf(0) }
    val snackbarClearance = with(LocalDensity.current) { snackbarHeightPx.toDp() }
    LaunchedEffect(state.notice) {
        state.notice?.let { snackbar.showSnackbar(it); vm.clearNotice() }
    }
    BackHandler(screen != "Home") { screen = "Home" }
    val created = state.snapshot?.companion != null
    Scaffold(
        snackbarHost = { SnackbarHost(snackbar, Modifier.onSizeChanged { snackbarHeightPx = it.height }) },
        topBar = {
            if (created) TopAppBar(
                title = { Text(if (screen == "Home") "wingman" else screen, style = MaterialTheme.typography.titleLarge) },
                navigationIcon = {
                    if (screen == "Settings" || screen == "Activity") IconButton(onClick = { screen = "Home" }) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, "Back to home")
                    } else WingMark(Modifier.padding(start = 16.dp, end = 8.dp).size(30.dp))
                },
                actions = {
                    IconButton(onClick = vm::refresh, enabled = !state.busy && !state.sending) { Icon(Icons.Default.Refresh, "Refresh saved state") }
                    if (screen != "Settings") IconButton(onClick = { screen = "Settings" }) { Icon(Icons.Default.Settings, "Settings") }
                },
                colors = TopAppBarDefaults.topAppBarColors(containerColor = MaterialTheme.colorScheme.background))
        },
        bottomBar = {
            if (created && screen !in listOf("Settings", "Activity")) NavigationBar(containerColor = MaterialTheme.colorScheme.surface) {
                listOf("Home" to Icons.Default.Home, "Chat" to Icons.Default.Email,
                    "Memory" to Icons.Default.Favorite, "Tasks" to Icons.Default.DateRange).forEach { (name, icon) ->
                    NavigationBarItem(selected = screen == name, onClick = { screen = name },
                        icon = { Icon(icon, name) }, label = { Text(name) })
                }
            }
        }
    ) { padding ->
        Column(Modifier.fillMaxSize().padding(padding)) {
            state.error?.let { error ->
                Surface(color = MaterialTheme.colorScheme.errorContainer, modifier = Modifier.fillMaxWidth()) {
                    Row(Modifier.padding(start = 16.dp, top = 8.dp, bottom = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                        Text(error, modifier = Modifier.weight(1f), color = MaterialTheme.colorScheme.onErrorContainer,
                            style = MaterialTheme.typography.bodyMedium)
                        IconButton(onClick = vm::clearError) { Icon(Icons.Default.Close, "Dismiss error") }
                    }
                }
            }
            if (state.busy && created) LinearProgressIndicator(Modifier.fillMaxWidth())
            when {
                state.loading -> Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { CircularProgressIndicator() }
                !created -> WelcomeScreen(state, vm)
                screen == "Home" -> HomeScreen(state, onChat = { screen = "Chat" },
                    onSettings = { screen = "Settings" }, onTasks = { screen = "Tasks" },
                    onActivity = { screen = "Activity" }, onConversation = { vm.openConversation(it); screen = "Chat" })
                screen == "Chat" -> ConversationScreen(state, vm)
                screen == "Memory" -> MemoryScreen(state, vm, snackbarClearance)
                screen == "Tasks" -> TasksScreen(state, vm)
                screen == "Settings" -> SettingsScreen(state, vm)
                screen == "Activity" -> ActivityScreen(state)
            }
        }
    }
}
