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
import io.wingman.app.R
import io.wingman.app.WingmanState
import io.wingman.app.WingmanViewModel
import io.wingman.app.core.normalizeBriefLanguage

@Composable fun WelcomeScreen(state: WingmanState, vm: WingmanViewModel) {
    WelcomeScreenContent(
        state = state,
        onSelectLanguage = vm::setOnboardingLanguage,
        onCreateCompanion = { name, personality, instructions, language, selfTest, openAiSetupAfter ->
            vm.createCompanion(
                name = name,
                personality = personality,
                instructions = instructions,
                language = language,
                scheduleSelfTestReminder = selfTest,
                openAiSetupAfter = openAiSetupAfter
            )
        }
    )
}

@OptIn(ExperimentalLayoutApi::class)
@Composable internal fun WelcomeScreenContent(
    state: WingmanState,
    onSelectLanguage: (String) -> Unit,
    onCreateCompanion: (
        name: String,
        personality: String,
        instructions: String,
        language: String,
        selfTestReminder: Boolean,
        openAiSetupAfter: Boolean
    ) -> Unit
) {
    val p = Wingman.palette
    val selectedLang = normalizeBriefLanguage(state.onboardingLanguage)
    var name by rememberSaveable { mutableStateOf("") }
    var temperament by rememberSaveable { mutableIntStateOf(0) }
    var ownWords by rememberSaveable { mutableStateOf("") }
    var instructionsOpen by rememberSaveable { mutableStateOf(false) }
    var instructions by rememberSaveable { mutableStateOf("") }
    var ageConfirmed by rememberSaveable { mutableStateOf(false) }
    var selfTestReminder by rememberSaveable { mutableStateOf(false) }
    var showAlternatePrivacy by rememberSaveable { mutableStateOf(false) }

    val temperaments = listOf(
        wingmanString(R.string.onboarding_temperament_calm_title) to wingmanString(R.string.onboarding_temperament_calm_sentence),
        wingmanString(R.string.onboarding_temperament_warm_title) to wingmanString(R.string.onboarding_temperament_warm_sentence),
        wingmanString(R.string.onboarding_temperament_brief_title) to wingmanString(R.string.onboarding_temperament_brief_sentence),
        wingmanString(R.string.onboarding_temperament_curious_title) to wingmanString(R.string.onboarding_temperament_curious_sentence)
    )
    val custom = temperament == temperaments.size
    val personality = if (custom) ownWords.trim() else temperaments[temperament].second
    val ready = ageConfirmed && name.isNotBlank() && personality.isNotBlank() && !state.busy

    LazyColumn(
        Modifier.fillMaxSize().imePadding(),
        contentPadding = PaddingValues(start = Space.margin, end = Space.margin, top = Space.xxl, bottom = Space.xl),
        verticalArrangement = Arrangement.spacedBy(Space.l)
    ) {
        item {
            Column(verticalArrangement = Arrangement.spacedBy(Space.l)) {
                PairMark(Modifier.size(64.dp), description = wingmanString(R.string.app_name))
                Text(
                    wingmanString(R.string.onboarding_title),
                    Modifier.semantics { heading() },
                    style = MaterialTheme.typography.displaySmall,
                    color = p.ink
                )
                Muted(wingmanString(R.string.onboarding_subtitle))
            }
        }

        item {
            Column(verticalArrangement = Arrangement.spacedBy(Space.s)) {
                SectionLabel(wingmanString(R.string.onboarding_language_label))
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(Space.s),
                    verticalArrangement = Arrangement.spacedBy(Space.xs)
                ) {
                    Choice(wingmanString(R.string.lang_english), selectedLang == "en", {
                        showAlternatePrivacy = false
                        onSelectLanguage("en")
                    }, enabled = !state.busy)
                    Choice(wingmanString(R.string.lang_hindi), selectedLang == "hi", {
                        showAlternatePrivacy = false
                        onSelectLanguage("hi")
                    }, enabled = !state.busy)
                    Choice(wingmanString(R.string.lang_hinglish), selectedLang == "hinglish", {
                        showAlternatePrivacy = false
                        onSelectLanguage("hinglish")
                    }, enabled = !state.busy)
                }
                Fine(wingmanString(R.string.onboarding_language_hint))
            }
        }

        item {
            Panel {
                Text(
                    wingmanString(R.string.onboarding_privacy_heading),
                    Modifier.semantics { heading() },
                    style = MaterialTheme.typography.titleMedium,
                    color = p.ink
                )
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(wingmanString(R.string.onboarding_privacy_stays_title), style = MaterialTheme.typography.labelLarge, color = p.sageInk)
                    Fine(wingmanString(R.string.onboarding_privacy_stays_body), color = p.ink)
                }
                Hairline()
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(wingmanString(R.string.onboarding_privacy_leaves_title), style = MaterialTheme.typography.labelLarge, color = p.sageInk)
                    Fine(wingmanString(R.string.onboarding_privacy_leaves_body), color = p.ink)
                }
                val alternateLanguage = if (state.uiLanguage == "hi") "en" else "hi"
                QuietAction(
                    wingmanString(R.string.onboarding_privacy_toggle_other),
                    { showAlternatePrivacy = !showAlternatePrivacy },
                    Modifier.offset(x = (-12).dp),
                    color = p.sageInk
                )
                AnimatedVisibility(showAlternatePrivacy) {
                    ProvideWingmanLanguage(alternateLanguage) {
                        Column(
                            Modifier.fillMaxWidth().background(p.stone, MaterialTheme.shapes.small).padding(Space.m),
                            verticalArrangement = Arrangement.spacedBy(Space.xs)
                        ) {
                            Text(wingmanString(R.string.onboarding_privacy_heading), style = MaterialTheme.typography.labelLarge, color = p.ink)
                            Fine(wingmanString(R.string.onboarding_privacy_stays_title) + ": " + wingmanString(R.string.onboarding_privacy_stays_body), color = p.ink)
                            Fine(wingmanString(R.string.onboarding_privacy_leaves_title) + ": " + wingmanString(R.string.onboarding_privacy_leaves_body), color = p.ink)
                        }
                    }
                }
            }
        }

        item {
            Panel {
                WingmanCheckboxRow(
                    title = wingmanString(R.string.onboarding_age_title),
                    detail = wingmanString(R.string.onboarding_age_detail),
                    checked = ageConfirmed,
                    onCheckedChange = { ageConfirmed = it },
                    enabled = !state.busy
                )
            }
        }

        item {
            WingmanField(
                name,
                { name = it.take(80) },
                wingmanString(R.string.onboarding_name_label),
                singleLine = true,
                placeholder = wingmanString(R.string.onboarding_name_placeholder),
                keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Words, imeAction = ImeAction.Done)
            )
        }

        item { SectionLabel(wingmanString(R.string.onboarding_temperament_label), Modifier.padding(top = Space.s)) }
        item {
            Column(Modifier.selectableGroup(), verticalArrangement = Arrangement.spacedBy(Space.s)) {
                (temperaments.map { it.first } + wingmanString(R.string.onboarding_temperament_custom_title)).forEachIndexed { index, label ->
                    TemperamentRow(
                        label = label,
                        detail = if (index < temperaments.size) temperaments[index].second.substringAfter(". ")
                        else wingmanString(R.string.onboarding_temperament_custom_detail),
                        selected = temperament == index
                    ) { temperament = index }
                }
            }
        }

        item {
            AnimatedVisibility(custom) {
                WingmanField(
                    ownWords,
                    { ownWords = it.take(500) },
                    wingmanString(R.string.onboarding_personality_label),
                    minLines = 2,
                    maxLines = 4,
                    placeholder = wingmanString(R.string.onboarding_personality_placeholder)
                )
            }
        }

        item {
            if (!instructionsOpen) QuietAction(
                wingmanString(R.string.onboarding_instructions_add),
                { instructionsOpen = true },
                Modifier.offset(x = (-12).dp),
                color = p.sageInk
            )
            else WingmanField(
                instructions,
                { instructions = it.take(4000) },
                wingmanString(R.string.onboarding_instructions_label),
                minLines = 3,
                maxLines = 6,
                supporting = wingmanString(R.string.onboarding_instructions_supporting)
            )
        }

        item {
            WingmanCheckboxRow(
                title = wingmanString(R.string.onboarding_selftest_title),
                detail = wingmanString(R.string.onboarding_selftest_detail),
                checked = selfTestReminder,
                onCheckedChange = { selfTestReminder = it },
                enabled = !state.busy
            )
        }

        item {
            Column(Modifier.padding(top = Space.s), verticalArrangement = Arrangement.spacedBy(Space.m)) {
                PrimaryAction(
                    text = if (state.busy) wingmanString(R.string.onboarding_cta_creating)
                    else wingmanString(R.string.onboarding_cta_start_without_ai),
                    onClick = {
                        onCreateCompanion(
                            name,
                            personality,
                            instructions,
                            selectedLang,
                            selfTestReminder,
                            false
                        )
                    },
                    enabled = ready,
                    working = state.busy,
                    fill = true
                )
                QuietAction(
                    text = wingmanString(R.string.onboarding_cta_add_free_ai),
                    onClick = {
                        onCreateCompanion(
                            name,
                            personality,
                            instructions,
                            selectedLang,
                            selfTestReminder,
                            true
                        )
                    },
                    modifier = Modifier.offset(x = (-12).dp),
                    enabled = ready,
                    color = p.sageInk
                )
                if (!ageConfirmed || name.isBlank()) {
                    Fine(wingmanString(R.string.onboarding_age_required_hint), color = p.inkMuted)
                }
                Fine(wingmanString(R.string.onboarding_footer_note))
            }
        }
    }
}

@Composable private fun TemperamentRow(label: String, detail: String, selected: Boolean, onSelect: () -> Unit) {
    val p = Wingman.palette
    Row(
        Modifier.fillMaxWidth().heightIn(min = 60.dp)
            .background(if (selected) p.stone else p.canvas, MaterialTheme.shapes.small)
            .border(1.dp, if (selected) p.stone else p.line, MaterialTheme.shapes.small)
            .selectable(selected, role = Role.RadioButton, onClick = onSelect)
            .padding(horizontal = Space.l, vertical = Space.m),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.m)
    ) {
        Box(
            Modifier.size(18.dp).border(1.5.dp, if (selected) p.sageInk else p.inkFaint, androidx.compose.foundation.shape.CircleShape),
            contentAlignment = Alignment.Center
        ) {
            if (selected) StatusDot(p.sageInk, size = 9.dp)
        }
        Column(Modifier.weight(1f)) {
            Text(label, style = MaterialTheme.typography.titleMedium, color = p.ink)
            Fine(detail)
        }
    }
}
