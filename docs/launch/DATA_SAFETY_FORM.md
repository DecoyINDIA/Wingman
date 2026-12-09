# Google Play Data Safety Form Answers (L1 — English & Hindi Notes)

> **Status:** Draft mapped strictly to the Wingman L1 codebase (`apps/android`, `crates/wingman-core`, `crates/wingman-providers`, `crates/wingman-ffi`).
> **Owner action required (B05):** Confirm final Play Console Data Safety questionnaire selections during account setup and legal/DPDP review, and link the hosted Privacy Policy URL (`[OWNER_TODO: Hosted Privacy Policy URL]`).

---

## 1. Overview & Data-Flow Audit (L1 Codebase)

| Data / Flow | Where it lives in L1 code | Leaves the device? | Play Data Safety classification note |
|---|---|---|---|
| **Companion identity, instructions, conversations, memories, reminders, task runs, daily brief, reminder health counts** | Rust-owned SQLite (`noBackupFilesDir/wingman.sqlite3`, `CompanionRepository.kt`, `crates/wingman-core`) | **Only** if user enables optional OpenRouter BYOK Cloud AI (conversation context + non-private memories) or exports JSON manually | Local-only by default. No Wingman server, no Wingman account, no cloud sync in L1 (`D08`). |
| **User-provided OpenRouter API key** | `CredentialVault.kt` (`wingman_credentials_v1`, Android Keystore AES-256-GCM) | Sent over HTTPS TLS **only** to `https://openrouter.ai/api/v1` when user validates key or sends Cloud AI chat | User-initiated BYOK credential sent directly to user's chosen OpenRouter endpoint; never sent to Wingman developer and excluded from exports. |
| **Optional OpenRouter `:free` chat messages & non-private memories** | `WingmanViewModel.kt::send()`, `NativeCore.nativeSend`, `wingman-providers` `Gateway` | Sent over HTTPS TLS **only** when user enters their own OpenRouter key, checks consent, and turns on Cloud AI | **Verify Play Console rule `[OWNER_TODO: Confirm with Play Console help / lawyer whether user-configured BYOK OpenRouter requests count as "Collected" or "User-initiated third-party transfer"]`**: Wingman developer receives **none** of this data; OpenRouter receives chat context only after explicit user BYOK setup and consent. *(Note: `wingman-ffi::nativeSend` routes every chat through `wingman-core::router::route`, which applies `sensitive::redact_with_language` before any remote dispatch (Step 6, `dae4565`); host-tested only until Linux CI, the Android engine build and independent review B06 pass.)* |
| **Report a problem (diagnostics)** | `DiagnosticsReport.kt::buildRedactedReport()` + `launchShareSheet()` | Leaves device **only** if user taps **Report a problem** and sends via Android system share sheet (`Intent.ACTION_SEND`) | Strictly redacted summary (versions, manufacturer/model, permission booleans, aggregate counts). **Zero** conversations, memories, companion text, keys, or reminder text. User-initiated share-sheet action. |
| **Manual JSON export** | `NativeCore.nativeExport` (`crates/wingman-core/src/export.rs`) | Written to user-chosen SAF document URI | User-initiated local file export; API keys excluded (`"credentials_included": false`). |
| **Share-to-Wingman (`ACTION_SEND`) & Scam Check v0** | `MainActivity.kt`, `ShareTargetSheet.kt`, `crates/wingman-core/src/scam.rs` | **No** (processed offline on device) | Deterministic local inspection; never uploaded. |
| **Analytics, Ads, Crash SDKs** | None (`D22`) | **No** | Zero third-party analytics, ads, or crash-reporting SDKs in Gradle/Android dependencies. Google Play Android vitals operates at the Play/OS level. |

---

## 2. Play Console Questionnaire Answers (English)

### Overview
- **Does your app collect or share any of the required user data types?**
  - **Developer-collected or developer-shared data:** **No.** Wingman L1 runs no Wingman backend, has no Wingman account, embeds no analytics/ad/crash SDK, and transmits no user data to the Wingman developer.
  - **Important Play Console nuance to verify (`[OWNER_TODO: Confirm BYOK & share-sheet classification]`):** Under Google Play's Data Safety policy, data sent off-device by the app to a third party (such as user-configured OpenRouter `:free` API requests when the user enables Cloud AI) may require disclosure under **Messages / Other user-generated content** or qualify as a **user-initiated transfer / BYOK** depending on Play's current guidance. Because **Start without AI** is the default and the user provides their own OpenRouter key and endpoint consent:
    - **If Play treats BYOK third-party AI requests as non-exempt collection/transfer:** Declare **Messages (In-app messages)** as *optional*, transmitted only when the user configures their own OpenRouter key and enables Cloud AI, encrypted in transit, not collected by the developer, and used strictly for **App functionality**.
    - **If Play treats explicit user-configured BYOK + share-sheet email as user-initiated transfer:** Answer **No** to "Does your app collect or share any of the required user data types?" and state clearly in the Store Listing and Privacy Policy that optional OpenRouter BYOK requests go directly from the device to OpenRouter.

### Data Collection & Sharing Breakdown (by Play Category)
- **Location:** Not collected, not shared.
- **Personal info (Name, Email, User IDs, Phone, etc.):** Not collected or shared by Wingman. *(Note: Local companion name and user-saved memories stay on-device unless the user enables optional OpenRouter Cloud AI and includes personal details in chat/non-private memories.)*
- **Financial info:** Not collected, not shared. *(No payments or paid routing in L1; forbidden risk class in `policy.rs` blocks money/UPI/card/trading actions; `sensitive.rs` provides deterministic redaction for Aadhaar/PAN/cards/bank+IFSC/OTP/UPI PIN.)*
- **Health & fitness:** Not collected, not shared.
- **Messages (Emails, SMS/MMS, Other in-app messages):** Not collected by the Wingman developer. Optional user-configured OpenRouter BYOK chat sends user-entered prompts and permitted non-private memories directly to OpenRouter (`openrouter.ai`) over TLS only when enabled by the user.
- **Photos & videos / Audio files / Files & docs / Calendar / Contacts:** Not collected, not shared.
- **App activity / Web browsing / App info & performance / Device or other IDs:** No in-app analytics or crash SDK (`D22`). User-initiated **Report a problem** includes device manufacturer/model, Android SDK, app version, permission states, and aggregate counters only when the user manually sends it via Android's share sheet.

### Security Practices
- **Is all user data encrypted in transit?** **Yes.**
  - `AndroidManifest.xml` enforces `android:usesCleartextTraffic="false"`.
  - `crates/wingman-providers/src/lib.rs` enforces HTTPS on port `443`, `rustls-tls` WebPKI verification, public IP DNS pinning, no redirects (`Policy::none()`), and no URL credentials.
- **Account creation & data deletion:**
  - **Does your app support account creation?** **No** (no Wingman account exists in L1).
  - **How users delete data:** Users can delete individual memories and disconnect their API key inside Wingman, or clear all local app data via Android App Settings / uninstall. Because no user content is stored on Wingman servers, there is no remote Wingman account deletion flow.
- **Independent security review (MASA):** **No** (not claimed for L1; internal OWASP MASVS L1 self-assessment is in `docs/MASVS_L1.md`).

---

## 3. हिन्दी सारांश एवं समीक्षा नोट्स (Hindi Data Safety Notes)

1. **डेवलपर द्वारा कोई डेटा संग्रह नहीं:** Wingman L1 में कोई Wingman खाता, डेवलपर सर्वर, विज्ञापन SDK, एनालिटिक्स SDK या थर्ड-पार्टी क्रैश-रिपोर्टिंग SDK नहीं है।
2. **स्थानीय डेटा (केवल फ़ोन पर):** साथी की पहचान, बातचीत, यादें, रिमाइंडर, दैनिक ब्रीफ़ और रिमाइंडर स्वास्थ्य आंकड़े फ़ोन के निजी स्टोरेज (`wingman.sqlite3`) में रहते हैं। Android ऐप बैकअप और डिवाइस ट्रांसफ़र बंद हैं।
3. **वैकल्पिक OpenRouter BYOK चैट:** "बिना AI के शुरू करें" डिफ़ॉल्ट है। यदि उपयोगकर्ता अपनी मुफ़्त OpenRouter API कुंजी जोड़ता है और क्लाउड AI व सहमति चालू करता है, तो चैट संदेश और गैर-निजी यादें TLS (HTTPS) पर सीधे OpenRouter (`openrouter.ai`) को जाती हैं। कुंजी Android Keystore में एन्क्रिप्टेड रहती है। (`[OWNER_TODO: Play Console नियम के अनुसार BYOK को Data Safety में 'optional App functionality' के रूप में घोषित करना है या user-initiated transfer मानना है, इसकी पुष्टि कानूनी/Play समीक्षा से करें।]`)
4. **समस्या रिपोर्ट करें (केवल उपयोगकर्ता द्वारा भेजी गई):** `DiagnosticsReport` में केवल ऐप/Android संस्करण, फ़ोन मॉडल, अनुमति स्थितियाँ और कुल गिनती होती है — कोई चैट, याद या रिमाइंडर पाठ नहीं। यह केवल तब बाहर जाती है जब उपयोगकर्ता स्वयं Android शेयर शीट से ईमेल भेजता है।
5. **ट्रांज़िट में एन्क्रिप्शन और डेटा हटाना:** क्लियरटेक्स्ट ट्रैफ़िक बंद है (`usesCleartextTraffic="false"`); सभी नेटवर्क कॉल HTTPS (TLS) से होती हैं। उपयोगकर्ता ऐप में यादें हटा सकता है, API कुंजी डिस्कनेक्ट कर सकता है, या Android सेटिंग्स से पूरा ऐप डेटा साफ़ कर सकता है।
