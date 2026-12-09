# Memory contract

## Implemented development scope

`Memory` currently stores id, one of six kinds, content, source, confidence, confirmation/sensitivity/pin, creation/update timestamps, expiry/archive and optimistic version. SQLite and FTS5 are canonical plus derived search state. Android supports manual inspection/search/create/edit/delete/export. Retrieval applies limits and expiry/archive/sensitivity filters before context assembly; sensitive-marked saved records are excluded from inference retrieval. The same text separately present in conversation messages or permanent instructions is not automatically redacted by this flag.

Automatic extraction is not wired to conversation completion; a guarded proposal API exists but no model extractor or review workflow runs automatically. Embeddings, related-entity graph, last-access scoring, consolidation, document ingestion, cloud replicas and streaming import are planned (restore from a JSON export already ships at L1). The target contract below must not be read as an implementation claim.

## Target record contract

One canonical record contains stable ID, kind (working/episodic/semantic/procedural/prospective/knowledge), content, source type/identifier, creation/update/access times, confidence, sensitivity, confirmation, pin, expiry/archive state, related entities and optimistic version. Embeddings and full-text indexes are derived, deletable representations; model switching cannot change ownership of the record.

## Lifecycle and controls

Capture only when enabled. Automatic extraction creates an unconfirmed proposal. Classification and normalization preserve the original source. Dedupe candidates by canonical text/entity/source; matching text is not enough to overwrite a confirmed fact. Validate size, schema, kind, confidence and retention. User edits require current version; contradictions are visible, never silently merged. Consolidation proposes significant changes, preserves source links and retires rather than rewrites relevant history.

Query structured filters and full-text index first, add embedding retrieval after relevance/performance evidence. Apply sensitivity, expiration and archive rules before ranking. Limit result count/context bytes and prefer user-confirmed/pinned records when relevant, not all pinned memories indiscriminately. FTS punctuation/Unicode are escaped/handled as data; no user SQL. Empty/no-match search has predictable pagination.

Deletion removes source content, FTS entries, embeddings and relationships under one transaction and invalidates queued context snapshots referencing that memory version. Synchronization transmits only a content-free tombstone and generation. Replica deletion and backup expiry have separate evidence; a local deletion is not advertised as a third-party provider deletion. Restore cannot resurrect an acknowledged tombstone. Export omits secrets/tombstoned content and includes schema version and provenance.

## Verification

Test confirmed-fact overwrite denial, edit-version conflicts, expiration/sensitive filtering, SQL/FTS hostile input, Unicode, dedupe, cascade delete, reopen persistence, prior-schema upgrade and export contents. Benchmark fixed relevance cases at1k/10k/50k/100k. Semantic retrieval, automated extraction, consolidation and cloud deletion remain planned until their own evidence exists; ordinary FTS alone must not be labeled semantic retrieval.
