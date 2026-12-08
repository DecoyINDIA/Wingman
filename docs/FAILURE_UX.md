# Failure UX and bilingual recovery matrix (English / हिन्दी)

Status: **Implemented** for I6/M1b/M2 chat, provider, key-vault, and reminder failure copy (`apps/android/app/src/main/res/values/strings.xml`, `values-hi/strings.xml`, `ChatErrorTaxonomy.kt`). Reminder/OEM health flows (`exact_alarms_denied`, `battery_restriction_detected`) and on-device model download/eligibility flows (`model_not_downloaded`, `phone_not_eligible` in U1) share the same canonical bilingual copy and recovery actions.

## Rules

1. **Never show raw provider error bodies, URLs, or secrets.** Every provider/transport failure maps deterministically to the normalized taxonomy (`rate_limited`, `free_limit_reached`, `route_unavailable`, `consent_needed`, `cancelled`).
2. **No silent fallback.** When OpenRouter hits the 50/day free limit (or any other failure), Wingman never switches to a paid route or unknown-price route, and never falls back to another provider silently.
3. **Preserve user identity and memory.** Keystore unlock failures, provider disconnects, cancellations, and free-limit exhaustion never delete companion identity, conversations, memories, or reminders.
4. **Honest partial state.** When streaming is interrupted or cancelled after partial tokens arrived, keep the partial text marked `interrupted` rather than `complete`.

## Error and state matrix

| Code / state | Normalized category | English user copy | हिन्दी (Hindi) user copy | Recovery action |
|---|---|---|---|---|
| `free_limit_reached` | `free_limit_reached` | Daily free AI limit reached (50 requests/day). Resets at 05:30 IST (00:00 UTC). Switch to phone-only mode (Rung 0) or use on-device AI when available. | दैनिक मुफ़्त AI सीमा पूरी हो गई है (50 अनुरोध/दिन)। यह 05:30 IST (00:00 UTC) पर रीसेट होती है। फ़ोन-ओनली मोड (Rung 0) चुनें या उपलब्ध होने पर ऑन-डिवाइस AI उपयोग करें। | Offer Rung 0 ("Use without AI") and Rung 1 ("On-device AI — coming in U1"); no silent fallback. |
| `rate_limited` | `rate_limited` | The provider rate limit was reached. Wait before trying again. No fallback provider was used. *(If `Retry-After` > 0: "Try again in N seconds.")* | प्रदाता की दर सीमा पूरी हो गई है। दोबारा कोशिश करने से पहले प्रतीक्षा करें। कोई फ़ॉलबैक प्रदाता उपयोग नहीं हुआ। *(यदि `Retry-After` > 0: "N सेकंड में फिर कोशिश करें।")* | Retain unsent draft or partial text; show `Retry-After` seconds when supplied; user retries manually. |
| `route_unavailable` | `route_unavailable` | This AI route is unavailable or could not be verified as free right now. Your companion, memories, and reminders still work on this phone. | यह AI मार्ग अभी उपलब्ध नहीं है या मुफ़्त के रूप में सत्यापित नहीं हो सका। आपका साथी, यादें और रिमाइंडर इस फ़ोन पर काम करते रहेंगे। | Check network/endpoint, verify key or choose a verified-zero `:free` model in Settings, or continue in Rung 0. |
| `consent_needed` | `consent_needed` | Turn on Cloud AI and confirm data sharing in Settings before sending messages to an AI provider. | AI प्रदाता को संदेश भेजने से पहले सेटिंग्स में क्लाउड AI चालू करें और डेटा साझा करने की सहमति दें। | Open Settings → AI provider, review what leaves the phone, and confirm consent. |
| `cancelled` | `cancelled` | Response stopped. Any text already received is kept as interrupted; the provider may have finished processing it remotely. | उत्तर रोक दिया गया। पहले से प्राप्त पाठ अधूरे रूप में सहेजा गया है; हो सकता है प्रदाता ने इसे रिमोट पर पूरा कर लिया हो। | Keep partial assistant message as `interrupted`; user can edit or send a new prompt. |
| `model_not_downloaded` | `route_unavailable` | The on-device model is not downloaded on this phone yet. Download it over Wi-Fi in Settings (available from U1) or use Wingman without AI. | ऑन-डिवाइस मॉडल अभी इस फ़ोन पर डाउनलोड नहीं है। सेटिंग्स में Wi-Fi से डाउनलोड करें (U1 से उपलब्ध) या बिना AI के Wingman उपयोग करें। | Offer Wi-Fi model download (when U1 ships) or switch to Rung 0 / Rung 2. |
| `phone_not_eligible` | `route_unavailable` | This phone does not meet the memory requirement for the on-device model. Reminders, memory, and daily brief still work offline, or you can add a free OpenRouter key. | यह फ़ोन ऑन-डिवाइस मॉडल की मेमोरी आवश्यकता को पूरा नहीं करता। रिमाइंडर, यादें और दैनिक ब्रीफ़ ऑफ़लाइन काम करते रहेंगे, या आप मुफ़्त OpenRouter कुंजी जोड़ सकते हैं। | Stay on Rung 0 offline tools or optionally configure Rung 2 (OpenRouter `:free`). |
| `exact_alarms_denied` | local_reminder | Exact alarm permission is off. Android may deliver reminders late while idle; nothing runs while the phone is off. | सटीक अलार्म अनुमति बंद है। फ़ोन निष्क्रिय रहने पर Android रिमाइंडर देर से दिखा सकता है; फ़ोन बंद होने पर कुछ नहीं चलता। | Open Android exact-alarm settings from Reminder health; keep honest "may be late" badge. |
| `battery_restriction_detected` | local_reminder | Battery optimization is restricting Wingman. Your phone vendor may delay or stop background reminders. | बैटरी अनुकूलन Wingman को सीमित कर रहा है। आपका फ़ोन निर्माता बैकग्राउंड रिमाइंडर में देरी कर सकता है या उन्हें रोक सकता है। | Open Reminder health OEM guide for vivo/OPPO/Xiaomi/Realme/Samsung battery & autostart settings. |
| `connection_locked` | `route_unavailable` | Android could not unlock the saved API key. Your companion and memories are safe. Reset the saved connection in Settings and paste your key again. | Android सहेजी गई API कुंजी अनलॉक नहीं कर सका। आपका साथी और यादें सुरक्षित हैं। सेटिंग्स में सहेजा गया कनेक्शन रीसेट करें और कुंजी दोबारा पेस्ट करें। | Tap "Reset saved connection" in Settings; clears Keystore entry without touching SQLite companion/memory. |

## Effect and stream states

| State | English label | हिन्दी label | User recovery |
|---|---|---|---|
| `interrupted` | Response interrupted | उत्तर बीच में रुक गया | Partial text preserved; user decides whether to re-ask. |
| `failed` | Response failed | उत्तर विफल रहा | Normalized taxonomy error shown; no automatic resend. |
| `blocked` (reminder) | Alert blocked by device settings | डिवाइस सेटिंग्स द्वारा अलर्ट रोका गया | Result stays visible in Activity; user fixes permission in Reminder health. |
| `awaiting_acceptance` | Needs your confirmation | आपकी पुष्टि आवश्यक है | User reviews and accepts or reopens (no silent completion). |
