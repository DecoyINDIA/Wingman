# ADR001 — Native Android and a modular Rust core

Date:2026-11-28. Status: accepted after independent G0 review.

The repository starts empty beyond README. The mandate needs persistent provider-independent state shared between Android and cloud while retaining native OS behavior. Adopt Kotlin/Compose for presentation/OS integration and Rust for deterministic core/store/policy, gateway and server. Four dependency/platform boundaries are sufficient initially: core, providers, FFI and service. Keep scheduler/memory/security as cohesive modules in core until an independently reusable dependency boundary exists.

SQLite is local authority, PostgreSQL is cloud authority; explicitly assign each occurrence and paid account to one authority. Model APIs supply intelligence, never persistence or authorization. Avoid an agent framework, vector service, broker, Kubernetes and nine empty crates before evidence of need.

Alternatives: Kotlin-only is simpler for initial Android but duplicates future backend domain behavior; Rust UI sacrifices native Android fit; microservices add distributed failure modes before product value. Rust is not forced into notifications/Keystore/WorkManager/speech. ADR-002 records the implemented JNI bridge choice and its measured foundation evidence; physical-device performance remains separately gated.

Consequences: maintain migration/DTO compatibility and native16KB packaging; measure JNI/runtime overhead and database performance. Cloud and local storage implementations must share behavioral contracts but never imply cross-store atomicity. Revisit if measured build size, reliability or team maintenance cost invalidates this choice.
