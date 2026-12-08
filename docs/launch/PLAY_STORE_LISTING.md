# Wingman L1 Google Play Store Listing Draft (India — English & Hindi)

> **Status:** Draft for L1 public launch on Google Play India (`MASTER_PLAN.md` §5.3, M14, D29, D32).
> **Owner action required (B05):** Fill `[OWNER_TODO: ...]` contact/URL fields before Play Console submission.
> **Policy guardrails verified:**
> - **D29:** Never claims reminders are "always on time", "never missed", or "guaranteed on-time". Explicitly states battery/OEM/exact-alarm dependencies and that reminders cannot run while the phone is off.
> - **D02:** Explicitly states **18+ adults only**.
> - **D32:** Accurately describes L1 scope only (no claim of U1 on-device model/voice, U2 spaces/incognito, U3 SQLCipher/auto-backup, or R3 cloud sync).

---

## English Store Listing (Google Play India)

### App Title (<= 30 chars)
```text
Wingman: Personal Companion
```
*(27 characters)*

### Short Description (<= 80 chars)
```text
18+ private Hinglish/Hindi companion for reminders, memory & daily brief.
```
*(73 characters)*

### Full Description (<= 4000 chars)
```text
Wingman is a local-first personal companion for adults (18+) in India. It speaks English, Hindi, and Hinglish, keeps your notes and reminders on your phone, and works offline without an AI key or a Wingman account.

WHAT WORKS OFFLINE FROM DAY ONE (NO AI KEY NEEDED)
• Natural Hinglish, Hindi & English reminders: Set one-time or recurring reminders like "kal subah 8 baje mummy ko call karna", "har 28 din recharge", or "har mahine 5 tarikh EMI" with a confirmation step before saving.
• Daily brief v0: A quiet morning summary built right on your phone from today’s reminders, blocked alerts, paused tasks, and completed items.
• Private memory you control: Save facts, preferences, and plans; search, edit, pin, mark items Private, set auto-expiry (30/90 days), export as JSON, or delete anytime.
• Share-to-Wingman & Scam check v0: Share forwarded text or links from WhatsApp or other apps to check for common Indian scam patterns (KYC/bank-block, OTP requests, digital arrest, parcel fees, lottery, job tasks, UPI collect/APK) offline, with 1930 / cybercrime.gov.in guidance. Scam check v0 is a pattern helper, not a guarantee against all fraud.
• Needs-you queue: Review items awaiting your confirmation or alerts blocked by device settings.
• Reminder health & OEM guidance: Check notification, exact-alarm, and battery settings for vivo/iQOO, OPPO/Realme/OnePlus, Xiaomi/Redmi/POCO, and Samsung devices on one screen, plus a user-sent redacted "Report a problem" flow.

OPTIONAL FREE CLOUD AI (BRING YOUR OWN OPENROUTER KEY)
• "Start without AI" is the default.
• If you want AI chat, follow the 3-step guided setup to connect your own free OpenRouter API key (:free models only, 50 requests/day quota meter). Wingman blocks paid and unknown-price routes and never switches silently to a paid model.

YOUR PRIVACY ON YOUR PHONE
• No Wingman account, no ads, and no third-party analytics or crash SDKs.
• Your companion, memories, conversations, and reminders stay in app-private storage on this phone.

IMPORTANT LIMITATIONS & CAVEATS (L1 LAUNCH)
• 18+ only: Wingman 1.0 is strictly for adults aged 18 and above under India’s DPDP rules.
• Reminder delivery depends on your phone: Android exact-alarm permissions and phone-maker battery/autostart restrictions can delay or stop background reminders. Reminders never fire when your phone is switched off. Use the in-app Reminder health screen to adjust settings for your device.
• Local-only storage (pre-U3): L1 stores your database locally without automatic cloud backup or SQLCipher database encryption (planned for update U3). Losing, resetting, or uninstalling your phone will erase unexported local data. Use Settings -> Export my data to keep a manual JSON copy.
• Coming in monthly updates (U1–U5) & R3: On-device AI model & voice (U1), conversation search/incognito/spaces (U2), encrypted database & automatic backup (U3), restoring from an export file (U3), tools/outputs/skills (U4), proactivity & images (U5), and optional cloud sync while the phone is off (R3). The complete 1.0 feature set arrives with U5; cloud sync stays planned for R3.
• Speed and battery use are so far tested only on emulators (and cloud test phones where available), not measured on real budget phones. Real-phone measurements are planned by U5.
• Provided "as is" without warranties; do not rely on reminders or scam checks as your sole safeguard for critical financial, legal, or medical obligations.
```

---

## हिन्दी स्टोर विवरण (Hindi Store Listing — Google Play India)

### ऐप शीर्षक / Title (<= 30 chars)
```text
Wingman: आपका निजी साथी
```
*(24 characters)*

### संक्षिप्त विवरण / Short Description (<= 80 chars)
```text
18+ निजी हिंग्लिश/हिंदी साथी: रिमाइंडर, यादें और दैनिक ब्रीफ़ बिना खाते के।
```
*(76 characters)*

### पूर्ण विवरण / Full Description (<= 4000 chars)
```text
Wingman भारत में वयस्कों (18+) के लिए एक फ़ोन-आधारित निजी साथी (personal companion) है। यह हिंदी, हिंग्लिश और अंग्रेजी समझता है, आपकी यादें और रिमाइंडर आपके फ़ोन पर रखता है, और बिना किसी AI कुंजी या Wingman खाते के ऑफ़लाइन काम करता है।

पहले दिन से ऑफ़लाइन उपलब्ध सुविधाएँ (बिना AI कुंजी)
• हिंग्लिश, हिंदी और अंग्रेजी में रिमाइंडर: "कल सुबह 8 बजे मम्मी को कॉल करना", "हर 28 दिन रिचार्ज", या "हर महीने 5 तारीख EMI" जैसे एक-बार या दोहराए जाने वाले रिमाइंडर सहेजने से पहले पुष्टि के साथ बनाएँ।
• दैनिक ब्रीफ़ v0: आज के रिमाइंडर, अवरुद्ध अलर्ट, रुके कार्य और पूर्ण काम का संक्षिप्त सार सीधे आपके फ़ोन पर तैयार होता है।
• आपके नियंत्रण में निजी यादें: ज़रूरी बातें, पसंद और योजनाएँ सहेजें; खोजें, सुधारें, पिन करें, 'निजी' चिह्नित करें, 30/90 दिन की अवधि तय करें, JSON में निर्यात करें या कभी भी हटाएँ।
• शेयर-टू-विँगमैन और घोटाला जाँच v0: WhatsApp या अन्य ऐप से मिला संदेश या लिंक साझा करके ऑफ़लाइन जाँचें (KYC/खाता बंद धमकी, OTP मांग, डिजिटल अरेस्ट, पार्सल, लॉटरी, जॉब टास्क, UPI कलेक्ट/APK) और 1930 / cybercrime.gov.in सहायता देखें। यह पैटर्न-आधारित सहायक है, सभी धोखाधड़ी से पूर्ण सुरक्षा की गारंटी नहीं।
• ध्यान दें सूची (Needs-you): आपकी पुष्टि की प्रतीक्षा वाले काम या डिवाइस सेटिंग्स से रुके अलर्ट एक जगह देखें।
• रिमाइंडर स्वास्थ्य और फ़ोन गाइड: vivo/iQOO, OPPO/Realme/OnePlus, Xiaomi/Redmi/POCO और Samsung फ़ोनों के लिए सूचना, सटीक अलार्म और बैटरी सेटिंग्स जाँचें, और केवल आपके भेजने पर संपादित "समस्या रिपोर्ट करें" उपयोग करें।

वैकल्पिक मुफ़्त क्लाउड AI (अपनी OpenRouter कुंजी से)
• "बिना AI के शुरू करें" डिफ़ॉल्ट विकल्प है।
• चैट के लिए आप 3-चरण गाइड से अपनी मुफ़्त OpenRouter API कुंजी जोड़ सकते हैं (केवल शून्य-कीमत :free मॉडल, 50 अनुरोध/दिन मीटर)। Wingman सशुल्क या अज्ञात-कीमत मॉडल पर कभी नहीं जाता।

आपके फ़ोन पर आपकी निजता
• कोई Wingman खाता, विज्ञापन या थर्ड-पार्टी एनालिटिक्स/क्रैश SDK नहीं।
• आपका साथी, यादें, बातचीत और रिमाइंडर इसी फ़ोन के निजी स्टोरेज में रहते हैं।

महत्वपूर्ण सीमाएँ और चेतावनियाँ (L1 रिलीज़)
• केवल 18+ वयस्कों के लिए: भारत के DPDP नियमों के अनुसार Wingman 1.0 केवल 18 वर्ष या अधिक उम्र के उपयोगकर्ताओं के लिए है।
• रिमाइंडर डिलीवरी फ़ोन की सेटिंग्स पर निर्भर है: Android की सटीक अलार्म अनुमति और फ़ोन निर्माता की बैटरी/ऑटोस्टार्ट पाबंदियाँ रिमाइंडर में देरी कर सकती हैं या उन्हें रोक सकती हैं। फ़ोन बंद होने पर रिमाइंडर कभी नहीं चलते। अपने फ़ोन की स्थिति देखने के लिए 'रिमाइंडर स्वास्थ्य' पृष्ठ देखें।
• केवल स्थानीय स्टोरेज (U3 से पहले): L1 में डेटा बिना स्वचालित क्लाउड बैकअप और बिना SQLCipher डेटाबेस एन्क्रिप्शन के फ़ोन में सहेजा जाता है (यह सुविधा अपडेट U3 में आएगी)। फ़ोन खोने, रीसेट होने या ऐप हटाने पर बिना निर्यात किया डेटा मिट जाएगा। बैकअप कॉपी रखने के लिए सेटिंग्स -> मेरा डेटा निर्यात करें उपयोग करें।
• आगामी मासिक अपडेट (U1–U5) और R3: ऑन-डिवाइस AI और वॉइस (U1), बातचीत खोज/इन्कॉग्निटो/स्पेसेस (U2), एन्क्रिप्टेड डेटाबेस और स्वचालित बैकअप (U3), निर्यात फ़ाइल से डेटा वापस लाना (U3), टूल्स/आउटपुट/स्किल्स (U4), सक्रिय सुझाव और इमेज (U5), और फ़ोन बंद होने पर वैकल्पिक क्लाउड सिंक (R3)। पूरा 1.0 फ़ीचर सेट U5 के साथ आएगा; क्लाउड सुविधाएँ R3 के लिए तय हैं।
• गति और बैटरी खपत अभी केवल एमुलेटर (और जहाँ उपलब्ध हो, क्लाउड टेस्ट फ़ोन) पर जाँची गई है, असली बजट फ़ोनों पर मापी नहीं गई। असली फ़ोन पर माप U5 तक तय हैं।
• यह ऐप बिना किसी वारंटी के उपलब्ध है; महत्वपूर्ण वित्तीय, कानूनी या चिकित्सकीय कार्यों के लिए केवल रिमाइंडर या घोटाला जाँच पर निर्भर न रहें।
```

---

## L1 deferral list (D35)

The store copy above and the in-app known-limitations dialog disclose every L1 deferral in `releases/release_scopes.json`. Target releases are monthly updates (U1–U5) or R3 (cloud). No target is a promise of a date.

| Item | Target | Decision | In-app key |
| --- | --- | --- | --- |
| G2, S06: on-device AI and switching one companion between two AI routes | U1 | D32 | known_limitations_item_ondevice |
| G3 (voice part): voice | U1 | D32 | known_limitations_item_voice |
| G3: past-conversation search, incognito mode, spaces | U2 | D32 | known_limitations_item_spaces |
| G4, S19 (restore part): memory suggestions, restoring from an export file, SQLCipher encryption, encrypted automatic backup | U3 | D32 | known_limitations_item_encryption |
| G5: multi-step tasks, tools, outputs, skills | U4 | D32 | known_limitations_item_tools_proactivity |
| G7, G8, G9, S07: proactive nudges, calendar and email-draft tools, image input | U5 | D32 | known_limitations_item_tools_proactivity |
| S21, S22: speed and battery on real phones (today measured only on emulators) | U5 | D28 | known_limitations_item_device_testing |
| G11: complete 1.0 feature set | U5 | D27 | known_limitations_intro |
| G6, S10, S11, S16 (cloud part), S17 (cloud part): cloud execution and sync | R3 | D08 | known_limitations_item_cloud |

## Owner Console Metadata Checklist (B05)
- **Developer / Publisher Name:** `[OWNER_TODO: Publisher / Legal Entity Name]`
- **Support Email:** `[OWNER_TODO: Support & Grievance Email]`
- **Privacy Policy URL:** `[OWNER_TODO: Hosted Privacy Policy URL]`
- **App Category:** Productivity (Tools / Personal Assistant)
- **Content / Target Audience:** **18+ / Adults only** (Do not target children in Play Console Target Audience & Content section)
- **Country Availability (L1):** India (`IN`)
- **Pricing:** Free, No Ads, No In-App Purchases
