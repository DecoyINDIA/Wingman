# Wingman L1 Privacy Policy Draft (English & Hindi)

> **Status:** Draft for L1 public launch on Google Play India (`MASTER_PLAN.md` §5.3, M14, B05).
> **Owner action required before production (B05):** Replace every `[OWNER_TODO: ...]` placeholder below with the final publisher name, support/grievance email, privacy contact, hosted URL, and effective date after a lawyer's DPDP Rules 2025 review. Do **not** publish with placeholders intact, and do **not** create a `LICENSE` file without an explicit owner decision.
> **Fact-check note:** Every technical claim below was verified against the Wingman L1 codebase (`apps/android`, `crates/wingman-core`, `crates/wingman-providers`, `crates/wingman-ffi`). Any pre-launch wiring item is noted explicitly in `docs/launch/L1_CHECKLIST.md`.

---

## English Draft

- **Effective Date:** `[OWNER_TODO: Effective Date, e.g., YYYY-MM-DD]`
- **Publisher / Data Fiduciary (if applicable):** `[OWNER_TODO: Publisher / Legal Entity Name]`
- **Grievance & Privacy Contact:** `[OWNER_TODO: Support / Grievance Officer Name and Email]`
- **Privacy Policy URL:** `[OWNER_TODO: Hosted Privacy Policy URL]`
- **Applies to:** Wingman Android app (L1 launch on Google Play India, package `io.wingman.app`)

### 1. Adults Only (18+) — India DPDP Compliance
Wingman is intended strictly for adults **18 years of age or older**. You must confirm that you are 18+ during onboarding before creating a companion. Wingman does not provide a minor/under-18 mode or verifiable parental consent flow in L1 and is not intended for anyone under 18.

### 2. Local-First Design & No Wingman Account
Wingman L1 works without a Wingman account, login, or developer-hosted cloud server:
- **What stays on your phone:** Your companion profile (name, personality, standing instructions), conversations, manually saved memories, scheduled reminders, task runs, daily briefs, and reminder delivery health/lateness counts are stored locally on your device in app-private storage (`noBackupFilesDir/wingman.sqlite3`).
- **No third-party ads or analytics SDKs:** Wingman does not include advertising SDKs, third-party analytics SDKs, or third-party crash-reporting SDKs. If you install Wingman from Google Play, Google Play / Android OS may collect standard OS-level crash and ANR diagnostics (Android vitals) under Google's terms.

### 3. Storage Protection & Pre-U3 Loss-of-Phone Disclosure
- Android app backups and device-to-device data transfers are disabled in the app manifest (`allowBackup="false"`, `fullBackupContent="false"`, and `data_extraction_rules.xml`).
- In Wingman L1, the local SQLite database relies on Android's application sandbox and your device's file-based encryption. Whole-database SQLCipher encryption and encrypted automatic backup are planned for **update U3** and are **not** present in L1.
- **Risk of data loss:** Because L1 has no Wingman cloud sync or automatic backup, losing, damaging, factory-resetting your phone, or uninstalling Wingman will permanently erase your local companion data unless you previously saved a manual JSON export.

### 4. When Data Leaves Your Phone
Nothing leaves your phone when you use Wingman's offline core features (reminders, manual memory, daily brief v0, and Share-to-Wingman scam check v0). Data leaves your phone **only** through explicit user actions:

1. **Optional Free AI Chat (Your Own OpenRouter Key — Rung 2)**
   - Connecting an AI provider is optional; **"Start without AI"** is the default.
   - If you choose to paste your own free OpenRouter API key:
     - Your key is stored locally on your phone using Android Keystore-backed AES-256-GCM encryption (`wingman_credentials_v1`), separate from the SQLite database and excluded from JSON exports.
     - **Key validation & model discovery:** Sends only your API key and HTTPS request metadata to `https://openrouter.ai/api/v1` to verify key metadata and list eligible zero-price (`:free`) models with data collection denied. No chat message is sent during validation.
     - **Sending a chat message (requires Cloud AI enabled + your consent toggle):** Sends your companion's system instructions, active conversation messages, and permitted non-private memories over TLS (with strict HTTPS validation and no redirects) to OpenRouter and its selected `:free` model host (`data_collection: "deny"`, `allow_fallbacks: false`, zero-price enforcement). Memories marked **Private** are excluded from AI context retrieval.
     - **Sensitive-pattern redaction:** Before any chat request reaches OpenRouter (`wingman-ffi::nativeSend` via `wingman-core::router::route` and `sensitive::redact_with_language`), Wingman runs deterministic detection and placeholder redaction for Aadhaar (Verhoeff), PAN, payment card numbers (Luhn), bank account + IFSC, OTP, and UPI PIN phrasing across English, Hindi, and Hinglish (`[AADHAAR]`, `[PAN]`, `[CARD]`, `[BANK_ACCOUNT]`, `[IFSC]`, `[OTP]`, `[UPI_PIN]`) across the prompt, conversation history, companion instructions, and non-private memories, and refuses remote dispatch if you set sensitive chats to stay on-device when no on-device model is available. Still, avoid pasting sensitive financial or ID secrets into cloud chat unnecessarily.
     - Once data is transmitted to OpenRouter or a third-party model host, it is governed by OpenRouter's and the model host's policies and cannot be recalled by deleting local records in Wingman. Review OpenRouter's terms before enabling Cloud AI.

2. **Optional "Report a Problem" Diagnostics (User-Sent Only)**
   - From **Reminder health**, you can preview and share a redacted diagnostics summary.
   - This report contains **only** app/core/schema versions, phone manufacturer/model and OEM profile, Android version/SDK, notification/exact-alarm/battery-optimization permission states, notification policy settings, and aggregate counts (active/pending/delivered/blocked/suppressed reminders, lateness buckets, conversation/memory counts, and whether remote AI is enabled).
   - It **never** includes conversations, memories, companion name/instructions, API keys, or reminder text.
   - It leaves your phone **only** if you tap **Report a problem** and complete sending it through Android's system share sheet to `[OWNER_TODO: Support / Grievance Officer Email]`.

3. **Manual JSON Data Export**
   - In **Settings**, you can export your companion data as a readable JSON file to a destination you choose via Android's document picker. API keys are never included in exports. If you save the export to a cloud-synced folder (such as Google Drive), that copy is governed by that provider's privacy policy.

### 5. Share-to-Wingman & Scam Check v0
When you share text or links from WhatsApp or another app into Wingman, the shared text is inspected **locally on your phone** using deterministic rules (scam check v0, save as memory, or make a reminder). It is not uploaded to any Wingman server or AI provider during scam checking.

### 6. Permissions We Request and Why
- **Notifications (`POST_NOTIFICATIONS`):** To display reminders and daily brief alerts you enable.
- **Exact Alarms (`SCHEDULE_EXACT_ALARM`):** Optional permission to improve reminder timing while the phone is awake/idle (falls back to WorkManager if denied).
- **Run at Startup / Time Changes (`RECEIVE_BOOT_COMPLETED`):** To reschedule pending local reminders after reboot, app update, or time/time-zone changes.
- **Internet (`INTERNET`):** Used **only** if you optionally connect and enable your own OpenRouter API key.

### 7. Your Controls, Retention & Deletion
- **Memories & Conversations:** Inspect, edit, pin, mark **Private** (excluded from AI retrieval), set expiry (30 days, 90 days, or until deleted), or delete memories directly in the app. Deleting a memory removes it and its local full-text search index entry.
- **Disconnecting AI:** Disconnecting your provider in Settings deletes the encrypted API key from Android Keystore storage.
- **Deleting All Data:** You can erase all local Wingman data at any time via Android **Settings → Apps → Wingman → Storage → Clear storage** or by uninstalling the app. Because Wingman L1 stores no user account or user content on developer servers, there is no remote Wingman account to delete.

### 8. Changes & Grievance Redressal
For privacy questions, corrections, or grievances under India's Digital Personal Data Protection (DPDP) framework, contact `[OWNER_TODO: Grievance Officer Name and Email]` (`[OWNER_TODO: Publisher / Legal Entity Name]`, `[OWNER_TODO: Postal / Contact Address if required]`). We will post updated policy versions at `[OWNER_TODO: Hosted Privacy Policy URL]`.

---

## हिन्दी ड्राफ्ट (Hindi Draft)

- **प्रभावी तिथि:** `[OWNER_TODO: प्रभावी तिथि, जैसे YYYY-MM-DD]`
- **प्रकाशक / डेटा न्यासी (यदि लागू हो):** `[OWNER_TODO: प्रकाशक / कानूनी इकाई का नाम]`
- **शिकायत एवं निजता संपर्क:** `[OWNER_TODO: सहायता / शिकायत अधिकारी का नाम और ईमेल]`
- **निजता नीति URL:** `[OWNER_TODO: होस्ट की गई निजता नीति का URL]`
- **लागू क्षेत्र:** Wingman Android ऐप (Google Play भारत पर L1 रिलीज़, पैकेज `io.wingman.app`)

### 1. केवल वयस्कों (18+) के लिए — भारत DPDP नियम
Wingman केवल **18 वर्ष या उससे अधिक उम्र** के वयस्कों के लिए है। साथी (companion) बनाने से पहले ऑनबोर्डिंग में आपको अपनी आयु 18+ होने की पुष्टि करनी होगी। L1 में नाबालिगों के लिए कोई मोड या अभिभावकीय सहमति (verifiable parental consent) प्रक्रिया नहीं है।

### 2. फ़ोन-आधारित डिज़ाइन और कोई Wingman खाता नहीं
Wingman L1 बिना किसी Wingman खाते, लॉगिन या डेवलपर क्लाउड सर्वर के काम करता है:
- **आपके फ़ोन पर क्या रहता है:** आपका साथी प्रोफ़ाइल (नाम, स्वभाव, स्थायी निर्देश), बातचीत, सहेजी गई यादें, रिमाइंडर, टास्क रन, दैनिक ब्रीफ़ और रिमाइंडर डिलीवरी/देरी के आंकड़े आपके फ़ोन के ऐप-निजी स्टोरेज (`noBackupFilesDir/wingman.sqlite3`) में रहते हैं।
- **कोई विज्ञापन या एनालिटिक्स SDK नहीं:** Wingman में कोई थर्ड-पार्टी विज्ञापन, एनालिटिक्स या क्रैश-रिपोर्टिंग SDK नहीं है। Google Play से इंस्टॉल करने पर, Google Play / Android OS अपनी शर्तों के तहत मानक क्रैश और ANR जानकारी (Android vitals) एकत्र कर सकता है।

### 3. स्टोरेज सुरक्षा और U3 से पहले डेटा खोने का जोखिम
- ऐप मेनिफ़ेस्ट में Android क्लाउड बैकअप और डिवाइस ट्रांसफ़र बंद हैं (`allowBackup="false"`, `fullBackupContent="false"`, `data_extraction_rules.xml`)।
- Wingman L1 में स्थानीय SQLite डेटाबेस Android ऐप सैंडबॉक्स और आपके फ़ोन के डिवाइस एन्क्रिप्शन पर निर्भर करता है। पूर्ण डेटाबेस SQLCipher एन्क्रिप्शन और एन्क्रिप्टेड स्वचालित बैकअप **अपडेट U3** में आएँगे और L1 में उपलब्ध **नहीं** हैं।
- **डेटा खोने का जोखिम:** चूँकि L1 में कोई क्लाउड सिंक या स्वचालित बैकअप नहीं है, फ़ोन खोने, खराब होने, फ़ैक्टरी रीसेट करने या ऐप अनइंस्टॉल करने पर (यदि आपने पहले मैन्युअल JSON निर्यात नहीं सहेजा है तो) आपका स्थानीय डेटा स्थायी रूप से मिट जाएगा।

### 4. फ़ोन से डेटा कब बाहर जाता है
Wingman की ऑफ़लाइन मुख्य सुविधाएँ (रिमाइंडर, यादें, दैनिक ब्रीफ़ v0, और शेयर-टू-विँगमैन घोटाला जाँच v0) उपयोग करते समय कोई भी डेटा फ़ोन से बाहर नहीं जाता। डेटा केवल आपकी स्पष्ट कार्रवाई से बाहर जाता है:

1. **वैकल्पिक मुफ़्त AI चैट (आपकी अपनी OpenRouter कुंजी — Rung 2)**
   - AI प्रदाता जोड़ना वैकल्पिक है; **"बिना AI के शुरू करें"** डिफ़ॉल्ट विकल्प है।
   - यदि आप अपनी मुफ़्त OpenRouter API कुंजी जोड़ते हैं:
     - आपकी कुंजी फ़ोन पर Android Keystore AES-256-GCM एन्क्रिप्शन (`wingman_credentials_v1`) में SQLite डेटाबेस से अलग सुरक्षित रखी जाती है और JSON निर्यात में कभी शामिल नहीं होती।
     - **कुंजी सत्यापन और मॉडल खोज:** केवल आपकी API कुंजी और HTTPS मेटाडेटा `https://openrouter.ai/api/v1` पर भेजे जाते हैं ताकि शून्य-कीमत (`:free`) और डेटा-संग्रह अस्वीकृत मॉडल चुने जा सकें। इस जाँच में कोई चैट संदेश नहीं भेजा जाता।
     - **चैट संदेश भेजना (क्लाउड AI चालू और आपकी सहमति के बाद):** आपके साथी के स्थायी निर्देश, सक्रिय बातचीत और अनुमति वाली (गैर-निजी) यादें TLS पर OpenRouter और चुने गए `:free` मॉडल होस्ट को भेजी जाती हैं (`data_collection: "deny"`, `allow_fallbacks: false`, शून्य-कीमत नियम)। **निजी (Private)** चिह्नित यादें AI संदर्भ में शामिल नहीं की जातीं।
     - **संवेदनशील जानकारी हटाना (Redaction):** किसी भी चैट अनुरोध को OpenRouter भेजने से पहले (`wingman-ffi::nativeSend` में `wingman-core::router::route` और `sensitive::redact_with_language` द्वारा), Wingman अंग्रेजी, हिंदी और हिंग्लिश में आधार (Verhoeff), पैन, कार्ड नंबर (Luhn), बैंक खाता + IFSC, OTP और UPI PIN पहचानकर प्लेसहोल्डर (`[AADHAAR]`, `[PAN]`, `[CARD]`, `[BANK_ACCOUNT]`, `[IFSC]`, `[OTP]`, `[UPI_PIN]`) से बदल देता है (प्रॉम्प्ट, बातचीत इतिहास, निर्देश और गैर-निजी यादों में), और यदि ऑन-डिवाइस मॉडल उपलब्ध न होने पर संवेदनशील चैट स्थानीय रखने का विकल्प चालू है तो रिमोट भेजना अस्वीकार कर देता है। फिर भी क्लाउड चैट में वित्तीय या पहचान-पत्र संख्या अनावश्यक रूप से न लिखें।
     - OpenRouter या मॉडल होस्ट को भेजा जा चुका डेटा उनकी नीतियों के अधीन होता है और Wingman से स्थानीय डेटा हटाने पर वापस नहीं लिया जा सकता।

2. **वैकल्पिक "समस्या रिपोर्ट करें" (केवल आपके भेजने पर)**
   - **रिमाइंडर स्वास्थ्य** स्क्रीन से आप एक संपादित (redacted) डायग्नोस्टिक्स सारांश देख और साझा कर सकते हैं।
   - इसमें **केवल** ऐप/कोर संस्करण, फ़ोन मॉडल, Android संस्करण, सूचना/सटीक अलार्म/बैटरी अनुमति स्थितियाँ और कुल संख्याएँ (सक्रिय/लंबित/डिलीवर/अवरुद्ध रिमाइंडर, देरी श्रेणी, बातचीत और यादों की संख्या) होती हैं।
   - इसमें बातचीत, यादें, साथी की पहचान, API कुंजियाँ या रिमाइंडर का पाठ **कभी नहीं** होता।
   - यह डेटा फ़ोन से **केवल तभी** बाहर जाता है जब आप Android शेयर शीट के माध्यम से इसे `[OWNER_TODO: सहायता / शिकायत अधिकारी ईमेल]` पर भेजते हैं।

3. **मैन्युअल JSON डेटा निर्यात**
   - आप सेटिंग्स से अपना डेटा पठनीय JSON फ़ाइल के रूप में निर्यात कर सकते हैं। API कुंजियाँ निर्यात में शामिल नहीं होतीं। यदि आप फ़ाइल को किसी क्लाउड फ़ोल्डर में सहेजते हैं, तो उस प्रदाता की नीतियाँ लागू होंगी।

### 5. शेयर-टू-विँगमैन और घोटाला जाँच v0
जब आप WhatsApp या किसी अन्य ऐप से पाठ या लिंक Wingman में साझा करते हैं, तो घोटाला जाँच v0, याद सहेजना और रिमाइंडर बनाना पूरी तरह आपके फ़ोन पर ऑफ़लाइन होता है।

### 6. हम कौन-सी अनुमतियाँ मांगते हैं और क्यों
- **सूचनाएँ (`POST_NOTIFICATIONS`):** आपके द्वारा सेट किए गए रिमाइंडर और दैनिक ब्रीफ़ दिखाने के लिए।
- **सटीक अलार्म (`SCHEDULE_EXACT_ALARM`):** रिमाइंडर समय सुधारने के लिए वैकल्पिक अनुमति (न मिलने पर WorkManager फ़ॉलबैक उपयोग होता है)।
- **रीबूट / समय परिवर्तन (`RECEIVE_BOOT_COMPLETED`):** फ़ोन रीस्टार्ट, ऐप अपडेट या समय/समय-क्षेत्र बदलने के बाद स्थानीय रिमाइंडर फिर से शेड्यूल करने के लिए।
- **इंटरनेट (`INTERNET`):** केवल तब उपयोग होता है जब आप अपनी OpenRouter API कुंजी जोड़कर क्लाउड AI चालू करते हैं।

### 7. आपका नियंत्रण और डेटा हटाना
- आप ऐप के भीतर यादें देख, सुधार, पिन, **निजी** चिह्नित या हटा सकते हैं, और प्रदाता कुंजी डिस्कनेक्ट कर सकते हैं।
- संपूर्ण स्थानीय डेटा हटाने के लिए Android **सेटिंग्स → ऐप्स → Wingman → स्टोरेज → स्टोरेज साफ़ करें** चुनें या ऐप अनइंस्टॉल करें। Wingman L1 में कोई रिमोट खाता नहीं है।

### 8. संपर्क एवं शिकायत निवारण
भारत के DPDP ढांचे के अंतर्गत निजता प्रश्नों या शिकायतों के लिए `[OWNER_TODO: शिकायत अधिकारी का नाम और ईमेल]` (`[OWNER_TODO: प्रकाशक / कानूनी इकाई का नाम]`, `[OWNER_TODO: संपर्क पता]`) पर संपर्क करें। अद्यतन नीति `[OWNER_TODO: होस्ट की गई निजता नीति का URL]` पर प्रकाशित की जाएगी।
