# ADR-002 — Explicit JNI operations for the first Android boundary

Status: implemented development decision, independently inspected for packaging; production performance acceptance pending. Date: 2026-11-28.

## Decision

Use a small, named JNI API with versioned JSON envelopes and a Kotlin repository facade. Rust owns domain logic and durable state; Kotlin owns Android lifecycle/UI/Keystore/WorkManager. IO work stays off the main thread. Stream handles expose bounded event batches, cancellation and a terminal state only after durable assistant persistence. No reflective method-name dispatcher or per-token JNI callback is used.

## Alternatives and rationale

UniFFI remains a valid future alternative, especially when Swift bindings are required. It can generate types and reduce schema drift but adds binding generation/toolchain artifacts for the current Android-only delivery. The present surface is small enough to inspect explicit symbols and round trips directly. This is a maintainability decision supported by real integration evidence, not an unmeasured performance comparison. Domain crates have no JNI types and can be reused if the binding changes.

## Evidence

Both actual release libraries built with Rust1.100.1/NDK28.2.13676358. The path-normalized native source digest is `d86d01869fb6de49d3775a8eac0caeb43628bf18ff6d8296706a1feb3738d637`; ARM64 is 5,902,408 bytes and x86-64 is 6,353,192 bytes. Clean local and CI builds of canonical `e70fc79e1f9601578f6c17a4fa45c9700c3455a7` produce identical native bytes, full unsigned APK and full AAB. Independent checks verified the JNI symbol set, ELF machine, hashes and 16 KB LOAD alignment. A real host JVM reopened Unicode identity and handled malformed JSON safely in two processes. The exact CI APK passed the packaged foundation and Compose journey on API26 and API36 in run46143582324. Android instrumentation measures warmed version-call and snapshot latency separately and labels emulator results as diagnostic only; see TESTING and the independent review for evidence and limits.

The bridge bounds active streams and store handles. Only inactive Arc-owned stores can be evicted; active work retains a stable engine. Pagination projects the actual database sequence, including older JSON rows without a stored sequence. Safe error envelopes retain retry hints but do not return SQL, secrets or raw provider bodies.

## Consequences and revisit criteria

Kotlin/Rust DTO changes require paired contract tests. JSON serialization may become a measurable cost; do not assume it is free. Revisit typed generation or UniFFI if this facade expands substantially, Swift is introduced, or controlled device measurements identify boundary overhead as a meaningful part of the 150 ms request-preparation budget. Never optimize by unsafe pointer shortcuts before profiling. Physical-device startup, allocations and battery remain G10 work.
