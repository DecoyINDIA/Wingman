package io.wingman.app.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel

/** Ways a companion can talk. The stored personality is the sentence, so it stays editable later. */
internal val Temperaments = listOf(
    "Calm and practical" to "Calm, thoughtful and practical. Gets to the point and keeps things in proportion.",
    "Warm and encouraging" to "Warm and encouraging. Notices progress and is kind about setbacks.",
    "Brief and direct" to "Brief and direct. Short answers first, detail only when asked.",
    "Curious and playful" to "Curious and playful. Asks good questions and enjoys an idea."
)

@Composable fun WelcomeScreen(state: WingmanState, vm: WingmanViewModel) {
    val p = Wingman.palette
    var name by rememberSaveable { mutableStateOf("") }
    var temperament by rememberSaveable { mutableIntStateOf(0) }
    var ownWords by rememberSaveable { mutableStateOf("") }
    var instructionsOpen by rememberSaveable { mutableStateOf(false) }
    var instructions by rememberSaveable { mutableStateOf("") }
    val custom = temperament == Temperaments.size
    val personality = if (custom) ownWords.trim() else Temperaments[temperament].second
    val ready = name.isNotBlank() && personality.isNotBlank() && !state.busy

    LazyColumn(Modifier.fillMaxSize().imePadding(),
        contentPadding = PaddingValues(start = Space.margin, end = Space.margin, top = Space.xxl, bottom = Space.xl),
        verticalArrangement = Arrangement.spacedBy(Space.l)) {
        item {
            Column(verticalArrangement = Arrangement.spacedBy(Space.l)) {
                PairMark(Modifier.size(64.dp), description = "Wingman")
                Text("Who will be at your side?", Modifier.semantics { heading() },
                    style = MaterialTheme.typography.displaySmall, color = p.ink)
                Muted("Give your companion a name and choose how it talks with you. What you share stays on this phone until you connect an AI provider.")
            }
        }
        item { Spacer(Modifier.height(Space.xs)) }
        item {
            WingmanField(name, { name = it.take(80) }, "Your companion’s name", singleLine = true,
                placeholder = "For example, Finch",
                keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Words, imeAction = ImeAction.Done))
        }
        item { SectionLabel("How should it talk with you?", Modifier.padding(top = Space.s)) }
        item {
            Column(Modifier.selectableGroup(), verticalArrangement = Arrangement.spacedBy(Space.s)) {
                (Temperaments.map { it.first } + "In my own words").forEachIndexed { index, label ->
                    TemperamentRow(label, if (index < Temperaments.size) Temperaments[index].second.substringAfter(". ") else
                        "Describe its personality yourself.", temperament == index) { temperament = index }
                }
            }
        }
        item {
            AnimatedVisibility(custom) {
                WingmanField(ownWords, { ownWords = it.take(500) }, "Its personality, in your words", minLines = 2, maxLines = 4,
                    placeholder = "Patient, a little dry, good at plans")
            }
        }
        item {
            if (!instructionsOpen) QuietAction("Add standing instructions", { instructionsOpen = true }, Modifier.offset(x = (-12).dp), color = p.sageInk)
            else WingmanField(instructions, { instructions = it.take(4000) }, "Permanent instructions", minLines = 3, maxLines = 6,
                supporting = "Optional. For example: call me Sam; use metric units.")
        }
        item {
            Column(Modifier.padding(top = Space.s), verticalArrangement = Arrangement.spacedBy(Space.m)) {
                PrimaryAction(if (state.busy) "Creating companion…" else "Create my companion",
                    { vm.createCompanion(name, personality, instructions) }, enabled = ready, working = state.busy, fill = true)
                Fine("No account needed. You can rename it, change how it talks, or connect your own AI key at any time in Settings.")
            }
        }
    }
}

@Composable private fun TemperamentRow(label: String, detail: String, selected: Boolean, onSelect: () -> Unit) {
    val p = Wingman.palette
    Row(Modifier.fillMaxWidth().heightIn(min = 60.dp)
        .background(if (selected) p.stone else p.canvas, MaterialTheme.shapes.small)
        .border(1.dp, if (selected) p.stone else p.line, MaterialTheme.shapes.small)
        .selectable(selected, role = Role.RadioButton, onClick = onSelect)
        .padding(horizontal = Space.l, vertical = Space.m),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.m)) {
        Box(Modifier.size(18.dp).border(1.5.dp, if (selected) p.sageInk else p.inkFaint, androidx.compose.foundation.shape.CircleShape),
            contentAlignment = Alignment.Center) {
            if (selected) StatusDot(p.sageInk, size = 9.dp)
        }
        Column(Modifier.weight(1f)) {
            Text(label, style = MaterialTheme.typography.titleMedium, color = p.ink)
            Fine(detail)
        }
    }
}
