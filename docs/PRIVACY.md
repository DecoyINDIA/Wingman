# Privacy behavior of the development build

This document describes the current implementation. It is not a completed publisher privacy policy or a representation of future cloud features. Publisher identity, contact details, applicable legal review and store declarations must be completed before production distribution.

## What is stored on the phone

Wingman stores companion identity and instructions, conversations, manually saved memories, reminder definitions/results, notification preferences and limited activity records in app-private storage. API credentials are stored separately using Android Keystore-backed encryption. Wingman does not separately encrypt the SQLite content database. Its protection therefore depends on Android app isolation and the device's storage encryption; this build does not verify that device encryption is enabled. Android app backup and cleartext network traffic are disabled in the manifest.

The app does not require a Wingman account for supported local functions. It does not contain an analytics or advertising integration. These implementation facts do not establish that a device, keyboard, operating system, network or selected provider collects no information.

## When data leaves the phone

| Action | Intended recipient and information |
| --- | --- |
| Validate a provider key or discover models | Selected approved API endpoint receives the credential and request/network metadata; conversation text is not included. |
| Send a conversation with Cloud AI enabled | Selected provider receives the companion instructions, current conversation context and relevant permitted memories. OpenRouter also routes to its selected model provider. |
| Save an export | Android writes readable JSON to the user-selected document destination, which may itself be a cloud-backed file provider. API keys are excluded. |
| Local reminder | The local engine and Android notification system process the reminder; no Wingman cloud client is enabled. |

Saved records marked sensitive are excluded from memory retrieval for AI requests in this build. This does not redact the same information if it is separately included in conversation messages or permanent instructions. Disabling memory use prevents saved-memory inclusion; disabling Cloud AI prevents new remote generation through the app. Information already submitted cannot be recalled by changing these settings. Canceling a request stops local handling but cannot guarantee that a provider stopped processing a request it had already accepted.

No paid or unknown-price generation is enabled. Free pricing is a cost constraint, not a guarantee about provider privacy, retention, availability or terms. Review the selected router/provider's current policies before sending personal information. Wingman's request constraints do not promise end-to-end encryption between the user and a model or universal zero retention by third parties.

## Control and deletion

Users can inspect, correct, search, pin and delete structured memories. Logical deletion removes associated local full-text search records. Expired or archived records are filtered from normal retrieval. File-system snapshots, storage hardware behavior and provider copies are outside the scope of a local database deletion; no secure-flash-erasure claim is made.

Disconnecting a provider removes its stored app credential and stops the current response. Provider-side revocation remains an account action. Android's clear-app-data controls remove the local application data. Saved exports, files held by other document providers and previously transmitted provider data are separate copies. There is no remote Wingman account or synchronized replica to delete in the Android development build.

Export includes private data in readable JSON and has documented size bounds. Restore from an export file is local only and merges into existing data; encrypted export is not implemented. Do not treat an untested export as a complete backup/recovery system.

## Optional self-hosted reminder service

The repository includes a separate single-user reminder API and worker. A caller explicitly supplying reminder text and schedules sends them to that deployment's PostgreSQL database. Its authorized operator can access those records. The service stores the hash of one full-access owner bearer token; it does not provide distinct per-tool, per-workflow or per-user token scopes. Missing/invalid credentials are rejected before resource lookup. Production authentication, key rotation, tenant isolation, FCM and an Android sync client are not complete.

A deployment operator is responsible for TLS, secret handling, host/database access controls, backups, retention and incident response. The current Docker configuration is a development/self-hosting starting point, not a managed privacy service. Do not enable multi-user hosting by sharing a single-owner token.

## Planned for 1.0 India (MASTER_PLAN v2; not implemented)

- **Age:** 18+ only, through an age declaration at onboarding. Under DPDP Rules 2025, minors need verifiable parental consent, which 1.0 does not offer.
- **Privacy notice** in English and Hindi before first use, itemising what stays on the phone and what leaves it, and naming the grievance contact (owner input B05).
- **No owner-held personal data.** 1.0 is device-only with no Wingman account. The owner receives no user content. The privacy text still needs a lawyer's DPDP review before 1.0.
- **Sensitive-pattern detector.** Aadhaar, PAN, card, bank account+IFSC, OTP and UPI PIN data are redacted from any remote AI request and never extracted remotely into memory.
- **On-device model downloads** come from the model host over Wi-Fi when the user starts them. They are pinned by SHA-256 and stored privately.
- **Cloud features (R3)** would make a hosted operator a data fiduciary. They need their own DPDP review before launch.

## Diagnostics

Provider errors are normalized locally. Keys, raw prompts and provider response bodies are not intentionally written to diagnostic logs or activity summaries. Host/emulator verification uses synthetic data. Crash-report upload and a telemetry backend are not configured. Review diagnostic files before sharing because the operating system or an added integration can change their contents.

Further implementation and evidence are required before release: production privacy/publisher policy, threat review, backup/restore, comprehensive deletion/upgrade tests, connected-service disclosures and any cloud data-processing arrangements. See [SECURITY.md](SECURITY.md), [API_PROVIDERS.md](API_PROVIDERS.md), [KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md) and [RELEASE.md](RELEASE.md).
