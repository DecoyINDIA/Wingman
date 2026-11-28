# Performance budgets and measurement plan

All numbers below are targets until an evidence file reports measurements. Host tests are not Android startup, battery or frame-rate evidence.

The first measured checkpoint is the [2026-11-28 exact-token host FTS report](../benchmarks/results/host-2026-11-28.md), with raw samples and per-file source provenance. Its 1,200 exact-result assertions passed across 1k/10k/50k/100k rows. This narrow warm-cache query workload is smaller than the representative suite defined below; its timings do not approve G4 or G10.

## Reproducible device classes

Low-end: physical Android 10+ ARM64 device, 3–4 GB RAM, 60 Hz display, eMMC-class storage. Mid-range: physical Android 14+ ARM64 device, 6–8 GB RAM, UFS storage, 60/90/120 Hz. Record exact model/SoC/RAM/API/security patch, battery health, build SHA, ABI, compiler and display mode for every run. Emulator is useful for correctness, never substitute for battery/performance release proof. Minimum product API is 26; include correctness tests API26 and current API36 separately.

Use release/profileable builds, fixed data seed, airplane mode for local tests, stable thermal state, no debugger, repeat on three sessions. Report raw samples plus p50/p95/p99 and sample count. Macrobenchmark cold/warm startup: 30 measured iterations after five warm-up preparations; force-stop/reset process appropriately. Jetpack frame timing: 10 scripted 60-second scroll/navigation sessions, report jank and slow/frozen frames. Do not discard outliers without recording cause and full sample set.

| Metric | Target p95 / budget | Measurement |
|---|---|---|
| Cold startup to useful local screen | <1,500 ms | Android Macrobenchmark startup, cold process |
| Warm startup | <500 ms | Macrobenchmark warm |
| Conversation initial page | <200 ms | 50-message page from 10k conversations / 1m messages |
| Local interaction feedback | <100 ms | input timestamp to visible state change |
| Indexed memory retrieval | <100 ms | top20 with filter, four dataset sizes |
| AI request assembly | <150 ms | includes selective retrieval, excludes provider/network |
| UI rendering | smooth 60 FPS | frame budget16.67ms, report p95 frame/jank, high-refresh separately |
| Idle work | no AI polling, no continuous wake lock | 8h idle drain vs clean control, 3 runs |
| Background battery | agreed after baseline | 24h scripted workloads, Battery Historian/Perfetto |
| APK, RSS, worker throughput | establish baseline then enforce regression | release ABI/APK bytes, PSS/RSS, PG worker load |

## Datasets

Deterministic seed 42. Memory datasets 1k/10k/50k/100k: six kinds, 1000 distinct entities, lengths64–2048 characters, 5% archived, 5% expired, 2% sensitive, contradictory and duplicate records. Query suite100 known facts, 100 multiword FTS, 50 no-hit, 50 metadata+recency; verify relevant/correct IDs, not just latency. Benchmark insertion/deletion/correction and reopen. Documents: 100/1000/10000 text chunks with file/source offsets and adversarial instruction content. Streaming: 1/10/100KB normal frames, fragmented Unicode, bounded oversized/malformed frames and cancellation.

Host benchmark must record OS/CPU/RAM/compiler/dataset, p50/p95 and number of queries. A `cargo bench` result from this container does not satisfy device targets. Benchmark indexing separately from query latency and peak memory; don't hide startup costs by preloading all records.

## Cloud workloads

Single PostgreSQL instance, 1/4/16 worker slots, 1k/10k due jobs, deterministic read-only actions. Record claim/complete p95, retries, queue delay, CPU/RSS and DB connections. Kill a worker after claim and between external-effect/result-persist boundaries; verify lease fencing, stable receipt identity and ambiguous-effect pause. Test reconnect cursor replay and duplicate notification suppression.

## Regression policy

Baseline files contain hardware identity, date, source SHA and raw artifact path. Block a release when correctness fails or a budget fails on the agreed device class. Investigate >10% median/p95 regression on the same controlled hardware, repeat once to distinguish noise. Shared GitHub runner timings are trend-only. Do not make performance claims from static code inspection. Baseline Profiles, database/index tuning and FFI choice follow measurement, not speculation.

Sources: [Macrobenchmark](https://developer.android.com/topic/performance/benchmarking/macrobenchmark-overview), [startup](https://developer.android.com/topic/performance/vitals/launch-time), [16 KB page sizes](https://developer.android.com/guide/practices/page-sizes).
