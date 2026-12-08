package io.wingman.app.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.wingman.app.WingmanState
import io.wingman.app.core.OpenRouterQuotaStatus
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Pure Compose instrumentation tests covering the India onboarding journey in both English
 * and Hindi, plus the OpenRouter quota meter and free-limit-reached Rung 0 / Rung 1 states.
 */
@RunWith(AndroidJUnit4::class)
class OnboardingJourneyTest {
    @get:Rule val compose = createComposeRule()

    private fun scrollToText(text: String, substring: Boolean = false) {
        compose.onNode(hasScrollToNodeAction()).performScrollToNode(hasText(text, substring = substring))
    }

    @Test fun englishOnboardingRequires18PlusAndSubmitsWithoutAi() {
        var state by mutableStateOf(WingmanState(loading = false, onboardingLanguage = "en"))
        var createdName: String? = null
        var createdLang: String? = null
        var createdSelfTest = false
        var createdOpenAi = true

        compose.setContent {
            WingmanTheme {
                ProvideWingmanLanguage(state.uiLanguage) {
                    WelcomeScreenContent(
                        state = state,
                        onSelectLanguage = { lang -> state = state.copy(onboardingLanguage = lang) },
                        onCreateCompanion = { name, _, _, lang, selfTest, openAi ->
                            createdName = name
                            createdLang = lang
                            createdSelfTest = selfTest
                            createdOpenAi = openAi
                        }
                    )
                }
            }
        }

        compose.onNodeWithText("Who will be at your side?").assertIsDisplayed()

        // Privacy notice in English and toggleable Hindi notice.
        scrollToText("Your privacy on this phone")
        scrollToText("Stays on your phone")
        compose.onNodeWithText("Stays on your phone").assertIsDisplayed()
        scrollToText("हिन्दी में पढ़ें")
        compose.onNodeWithText("हिन्दी में पढ़ें").performClick()
        scrollToText("आपके फ़ोन पर रहता है", substring = true)
        compose.onNodeWithText("आपके फ़ोन पर रहता है", substring = true).assertIsDisplayed()

        // Fill companion name first; CTA must still remain disabled until 18+ is checked.
        scrollToText("Your companion’s name")
        compose.onNode(hasText("Your companion’s name") and hasSetTextAction())
            .performTextReplacement("Asha")

        scrollToText("Start without AI")
        compose.onNodeWithText("Start without AI").assertIsNotEnabled()

        // Confirm 18+ age declaration and opt into the 1-minute self-test reminder.
        scrollToText("I confirm I am 18 years or older")
        compose.onNodeWithText("I confirm I am 18 years or older").performClick()

        scrollToText("Schedule a 1-minute self-test reminder")
        compose.onNodeWithText("Schedule a 1-minute self-test reminder").performClick()

        scrollToText("Start without AI")
        compose.onNodeWithText("Start without AI").assertIsEnabled().performClick()

        assertEquals("Asha", createdName)
        assertEquals("en", createdLang)
        assertTrue(createdSelfTest)
        assertFalse(createdOpenAi)
    }

    @Test fun hindiOnboardingSwitchesUiAndSubmitsWithAgeAndPrivacy() {
        var state by mutableStateOf(WingmanState(loading = false, onboardingLanguage = "en"))
        var createdName: String? = null
        var createdLang: String? = null
        var createdOpenAi = false

        compose.setContent {
            WingmanTheme {
                ProvideWingmanLanguage(state.uiLanguage) {
                    WelcomeScreenContent(
                        state = state,
                        onSelectLanguage = { lang -> state = state.copy(onboardingLanguage = lang) },
                        onCreateCompanion = { name, _, _, lang, _, openAi ->
                            createdName = name
                            createdLang = lang
                            createdOpenAi = openAi
                        }
                    )
                }
            }
        }

        // Switch language to Hindi (हिन्दी) during onboarding.
        compose.onNodeWithText("हिन्दी").performClick()
        compose.onNodeWithText("आपके साथ कौन रहेगा?").assertIsDisplayed()

        // Privacy notice renders in Hindi with English toggle available.
        scrollToText("इस फ़ोन पर आपकी निजता")
        scrollToText("आपके फ़ोन पर रहता है")
        compose.onNodeWithText("आपके फ़ोन पर रहता है").assertIsDisplayed()
        scrollToText("Read in English")
        compose.onNodeWithText("Read in English").performClick()
        scrollToText("Stays on your phone", substring = true)
        compose.onNodeWithText("Stays on your phone", substring = true).assertIsDisplayed()

        // Fill name; Hindi CTA remains blocked until 18+ confirmation is checked.
        scrollToText("आपके साथी का नाम")
        compose.onNode(hasText("आपके साथी का नाम") and hasSetTextAction())
            .performTextReplacement("मित्र")

        scrollToText("बिना AI के शुरू करें")
        compose.onNodeWithText("बिना AI के शुरू करें").assertIsNotEnabled()

        scrollToText("मैं पुष्टि करता/करती हूँ कि मेरी उम्र 18 वर्ष या उससे अधिक है")
        compose.onNodeWithText("मैं पुष्टि करता/करती हूँ कि मेरी उम्र 18 वर्ष या उससे अधिक है").performClick()

        scrollToText("आगे मुफ़्त AI जोड़ें (वैकल्पिक)")
        compose.onNodeWithText("आगे मुफ़्त AI जोड़ें (वैकल्पिक)").assertIsEnabled().performClick()

        assertEquals("मित्र", createdName)
        assertEquals("hi", createdLang)
        assertTrue(createdOpenAi)
    }

    @Test fun quotaMeterAndFreeLimitReachedPanelRenderInEnglishAndHindi() {
        var switchedToRung0 = false
        var uiLang by mutableStateOf("en")

        compose.setContent {
            WingmanTheme {
                ProvideWingmanLanguage(uiLang) {
                    Column(Modifier.verticalScroll(rememberScrollState()).padding(Space.m)) {
                        OpenRouterQuotaMeterPanel(
                            quota = OpenRouterQuotaStatus(
                                used = 50,
                                limit = 50,
                                providerLimitHit = false,
                                nextResetEpochSeconds = 1_796_774_400L
                            )
                        )
                        FreeLimitReachedPanel(
                            busy = false,
                            onSwitchRung0 = { switchedToRung0 = true }
                        )
                    }
                }
            }
        }

        compose.onNodeWithText("Daily free quota").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("0 left today").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("Free daily limit reached (50/50)").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("On-device AI (Rung 1 — coming in U1)").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("Use without AI (Rung 0)").performScrollTo().performClick()
        assertTrue(switchedToRung0)

        uiLang = "hi"
        compose.waitForIdle()
        compose.onNodeWithText("दैनिक मुफ़्त कोटा").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("दैनिक मुफ़्त सीमा पूरी हो गई (50/50)").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("बिना AI के उपयोग करें (Rung 0)").performScrollTo().assertIsDisplayed()
    }
}
