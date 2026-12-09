# Wingman development build guide

This guide describes the implemented development build. It is not an announcement of a production release. Read the [known limitations](KNOWN_LIMITATIONS.md) before using it with important information. Official release approval, live-provider certification and physical-device testing are still pending.

## Install and first use

The build declares API26 as its minimum and packages ARM64 and x86-64 native libraries. The exact development APK from [CI46143582324](https://github.com/DecoyINDIA/Wingman/actions/runs/46143582324) passed seven foundation cases, a real companion/memory/reminder journey and cleared first launch on both API26 and API36 emulators. Physical-device validation and the broader product gates remain pending. The development package is `io.wingman.app.dev`; it is separate from the future production package. A debug APK is installable. The unsigned release APK and Android App Bundle are build outputs for review and signing, not ready-to-install official packages.

For development testing, use an APK built by the canonical repository's CI, or build it using [TESTING.md](TESTING.md). Check the SHA-256 recorded with that exact artifact and the build/runtime evidence for its source revision. A successful packaging job alone does not establish runtime compatibility. For an explicitly selected test device with Android development tools:

```sh
adb -s YOUR_TEST_DEVICE_SERIAL install -r app-debug.apk
```

An upgrade requires the same application ID and signing certificate. Debug certificates can differ between build machines. If Android reports a signature mismatch, do not uninstall an existing copy containing data you need: export that data first. Import/restore is not implemented, so an export is a readable record rather than an automated migration. The automated emulator test helper clears test data and refuses physical devices; it is not an installer for a personal phone.

Open Wingman, enter your companion’s name, choose how it should talk with you (or describe it in your own words), optionally add standing instructions, then choose **Create my companion**. The page scrolls on smaller screens. No Wingman account is required. Identity, manually saved memories and local reminders work without an AI connection.

## Connect an AI provider

Open **Settings** (the sliders glyph at the top of any tab) and go to **AI provider**, or choose **Connect a provider** on the Companion tab. The currently enabled generation route is OpenRouter, restricted to models whose live catalog lists zero prices. A free model is not guaranteed to be available or have remaining quota. Other provider support remains subject to the [gateway policy](API_PROVIDERS.md).

1. Enter your own OpenRouter API key in the app. Do not put the key in a GitHub issue, source file, screenshot or chat transcript.
2. Read the sharing explanation and enable **I understand what is shared**. Discovery sends the credential to the selected endpoint. Conversation additionally sends the selected conversation context and allowed memories to the router and model provider.
3. Choose **Validate key & discover models**. A successful catalog request alone is not proof that generation will succeed.
4. Search the returned eligible models and choose **Use this model**.
5. Open a conversation. Responses stream as they arrive; cancellation preserves an interrupted response rather than marking it complete.

The API key is stored separately using Android Keystore encryption. **Cloud AI** controls remote conversation processing. **Disconnect provider** stops the current response and removes the saved connection while retaining companion identity, conversations and memories. Reconnect to select a different model. This build does not maintain simultaneous provider configurations or silently fall back to paid models.

Custom HTTPS endpoints currently support discovery only. Unknown-price and paid generation are blocked. Gemini consumer generation is held closed under the documented terms review. These restrictions are enforced by the Rust gateway, not only by the screen.

## Manage memory

Open **Memory**, choose **Add a memory**, enter the information and choose its category. You can mark it sensitive, pin it or set a retention period. Manually entered memories are confirmed by you. Edit and delete controls appear on each record, and search finds matching stored text.

Saved records marked sensitive are excluded from memory retrieval for AI requests in this build. If the same information is separately present in conversation messages or permanent instructions, that text can still be sent with an authorized conversation; the memory flag is not a general content-redaction system. **Settings → Use saved memories** controls whether permitted relevant memories are included in conversation context. Wingman does not yet extract or consolidate memories automatically; saying something in conversation is not equivalent to saving a structured memory.

Deleting a memory removes its local searchable record. It cannot erase an export you saved elsewhere or content previously submitted to an AI provider. Retention expiry excludes a record from normal retrieval; it is not a claim of secure erasure from every historical storage block. [Privacy behavior](PRIVACY.md) describes these boundaries.

## Schedule reminders

Open **Reminders** and enter a supported request, for example:

- `Remind me in 10 minutes to stretch`
- `Remind me in 2 hours to review the proposal`
- `Remind me every day at 18:30 to review my day`

Choose **Review reminder**, inspect the interpreted text, next occurrence and time zone, then choose **Save reminder**. The current grammar supports one-time relative and daily reminders. It does not perform research, monitor websites, send messages or create weekly/conditional workflows. Unsupported requests return an error instead of an invented schedule.

Use **Pause**, **Resume** or **Cancel reminder** on an existing reminder. **Check now** asks the local engine to process currently due reminders. Activity records completed outcomes. Cancellation stops future occurrences and preserves past activity.

Enable **Settings → Reminder notifications** and allow Android notifications when prompted. Notification preferences control quiet hours, daily limit and IANA time zone; `Asia/Kolkata` is one valid example. Equal quiet-hour endpoints turn quiet hours off. Existing schedules retain the time zone used when they were created. A daily limit of zero prevents alerts.

Android background scheduling is approximate. Battery restrictions, unavailable notification permission and device shutdown can delay or prevent an alert. The phone cannot run local reminders while powered off. The separate cloud reminder service has no Android synchronization client yet, so deploying it does not change this behavior.

## Export, disconnect and erase

Use **Settings → Export my data** to choose a destination with Android's document picker. The JSON contains private companion/history/memory/task data and excludes API keys. Keep it somewhere you control. Export allows at most 100,000 combined memory, message, conversation, task, activity and run records. Tombstones are additional. Each exported record section has a 32 MiB source-body limit, and the whole export must stay under 30 MiB so that restore can always read it back; exceeding a bound produces an error at export time rather than a file that cannot be restored. To bring data back, use **Settings → Restore from export** and choose a Wingman export file (up to 32 MiB). Wingman shows what would be added, skipped or removed before anything changes, and only applies it when you confirm. Restore merges into the data already on the phone: a memory is replaced only by a copy with a higher version that is not an older edit, an expired newer copy retires the older live one, and messages are only added to conversations that are new to the phone. The "also restore companion and settings" box is off by default; a file never switches remote AI on or turns off keep-sensitive-local or prefer-on-device. It does not restore API keys, notifications or daily-brief schedules (the brief is re-created from your settings).

Disconnecting a provider removes the saved credential from this app. It does not revoke the key at the provider; use the provider's account controls for revocation. To erase all local Wingman app data, use Android's app storage controls. This also removes local history and reminders. Previously exported files and provider-held copies remain separate.

## Recover from a problem

| What you see | What to do |
| --- | --- |
| Invalid or expired key | Reconnect with a valid key; revoke an exposed key through its provider. |
| No eligible free model | Retry discovery later or select another catalog-eligible model; Wingman will not enable a paid route automatically. |
| Rate limit | Respect any displayed retry delay. A test fixture is not evidence of your account's quota. |
| Network or interrupted response | Keep the partial response; retry deliberately. The provider may already have processed the request. |
| Saved key cannot be unlocked | Reset/reconnect the saved connection. Identity and memories are stored separately. |
| Reminder completed but no alert | Check Activity, notification permission, quiet hours, daily limit and Android battery restrictions. |
| Export limit reached | Preserve the existing app data; streaming export is not yet implemented. |

When reporting a defect, include the app version, Android version, reproducible steps and a redacted error. Do not include API keys, personal exports, unredacted provider responses or unrelated personal data. [Maintenance and investigation procedures](SOP.md) cover developer diagnostics.

Voice, attachments, knowledge ingestion, connected applications, autonomous research, general workflows and phone/cloud sync are still planned or incomplete. Their appearance in the master roadmap is not evidence that this build supports them.
