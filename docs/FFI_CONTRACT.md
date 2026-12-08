# Android/core boundary v1

Implementation contract for the first verified native increment, not a completion claim. JNI class `io.wingman.app.core.NativeCore`, library `wingman_ffi`; Kotlin `object`, `@JvmStatic external` methods. Every call returns a UTF-8 JSON envelope `{ "ok": true, "data": ... }` or `{ "ok": false, "error": { "code": "...", "message": "safe explanation", "retryable": false } }`. Core errors never include keys/raw provider bodies. All calls execute on a bounded IO dispatcher. Millisecond/second units below are explicit: timestamps are integer UTC **seconds**; polling/cancellation avoid busy loops.

## Native methods

| Method | Arguments | data shape |
|---|---|---|
| nativeVersion | none | string version |
| nativeSnapshot | path:String | `{schema_version:2, companion:Companion?, conversations:[Conversation], memory_count:number, active_task_count:number, pending_notification_count:number, settings:Settings}` |
| nativeSaveCompanion | path,json | Companion; input `{name,personality,instructions,expected_version?:number}` |
| nativeMemories | path,query:String,limit:Int,offset:Int | `[Memory]`; empty query lists current memories |
| nativeSaveMemory | path,json | Memory; input fields below, id/expected_version absent for create |
| nativeDeleteMemory | path,id:String,expectedVersion:Long | null |
| nativeExport | path | versioned export object, no credentials |
| nativeCreateConversation | path,title:String | Conversation |
| nativeMessages | path,conversationId:String,before:Long,limit:Int | `[Message]`; before=0 means latest; sorted oldest-first within page |
| nativeTasks | path | `[Task]` |
| nativeProposeTask | path,text:String,timezone:String | TaskProposal; unsupported intent produces error, never fake scheduling |
| nativeSaveTask | path,json | Task; accepts confirmed proposal fields only |
| nativeSetTaskState | path,id:String,state:String | Task; allowed pause/resume/cancel |
| nativeRunDue | path,now:Long | `[NotificationCandidate]`; executes only supported local reminder and brief actions, persisted in activity regardless of push permission |
| nativeAcknowledgeNotification | path,id:String,outcome:String | null; acknowledge posted, blocked, or permission_denied after the OS decision |
| nativeRecordNotificationOutcome | path,id:String,outcome:String,blockedReason:String,deliveredAt:Long | null; records posted/blocked/permission_denied with allowlisted blockedReason and local lateness_seconds |
| nativeReminderHealth | path | `ReminderHealthSummary` (local-only reminder counts, blocked reason code, and lateness histogram) |
| nativeRedactedDiagnostics | path | `RedactedDiagnosticsSummary` (counts and policy flags only; never conversations, memories, or reminder text) |
| nativeSyncBriefTask | path,at:Long | Task?; null when brief_enabled is false; syncs device-local daily brief schedule |
| nativeLatestBrief | path | DailyBriefRecord?; latest completed daily brief in task_runs.result, or null |
| nativeActivity | path,limit:Int | `[Activity]` newest-first |
| nativeSaveSettings | path,json | Settings |
| nativeDiscover | configJson:String | normalized `[Model]` from real endpoint |
| nativeSend | path,configJson,conversationId,prompt,routeStateJson | `{handle:String,user_message_id:String,rung:"rung0"\|"rung2",redaction_notice?:String}` after Free AI Ladder routing (`router::route` + `sensitive::redact_with_language` on prompt, history, instructions, and non-sensitive memories; excludes sensitive-marked memories; handles Rung 0 fast paths locally without `Gateway`; refuses `keep_sensitive_local` via `keep_local_unavailable` only when a sensitive memory matches the request or the prompt itself is sensitive). `routeStateJson` is the app's persisted OpenRouter quota, `{daily_requests_used:u32,limit_reached_from_provider:bool}` (unknown fields rejected; `{}` for other providers); the router refuses remote requests at the limit with `free_limit_reached` while Rung 0 keeps working. Before a Rung 2 dispatch the bridge looks the model up in the provider catalog: only a catalog-verified zero-price `:free` model with text and streaming is routed; a priced or unlisted model fails with `free_only`. Only `rung:"rung2"` counts against the quota. |
| nativePoll | handle:String | `{events:[StreamEvent],done:boolean}`; bounded batches, final assistant persistence precedes done |
| nativeCancel | handle:String | null; aborts HTTP/stream, records interrupted response status |
| nativeScamCheck | text:String,language:String | `ScamCheckResult` (deterministic EN/HI/Hinglish scam check with `"Never share OTP or UPI PIN"` / `"ओटीपी या यूपीआई पिन कभी साझा न करें"` and `1930 / cybercrime.gov.in` when flagged) |
| nativeNeedsYouQueue | path:String | `[NeedsYouItem]` (`awaiting_acceptance` tasks and blocked reminder notifications linked to source records) |
| nativeAcceptTask | path:String,id:String | `Task` (`awaiting_acceptance` -> `completed`) |
| nativeReopenTask | path:String,id:String,note:String | `Task` (`awaiting_acceptance` -> `scheduled`/`paused` with reopen note) |
| nativeCheckActionPolicy | requestJson:String | `ActionPolicyEvaluation` (trusted registry check; unconditionally denies `forbidden` actions) |

## Domain records

`Companion`: `id,name,personality,instructions,created_at,updated_at,version`.

`Conversation`: `id,title,created_at,updated_at`. `Message`: `sequence,id,conversation_id,role,content,status,created_at` where role=user/assistant and status=complete/streaming/interrupted/failed. The stored sequence is the pagination cursor; timestamps are not cursors. Interrupted output is never shown as fully complete.

`Memory`: `id,kind,content,source,confidence,confirmed,sensitive,pinned,created_at,updated_at,expires_at:null|seconds,archived,version`. Save input: `id?`, `expected_version?`, `kind` (six kinds), `content`, `source` (e.g. user), `confidence` (0..1), `confirmed`, `sensitive`, `pinned`, `expires_at?`, `archived` defaultfalse. User-created explicit memory is confirmed; automatic suggestions cannot overwrite confirmed state.

`Settings`: `memory_enabled:true,proactive_enabled:false,timezone:"UTC",quiet_start_hour:22,quiet_end_hour:8,daily_notification_limit:3,paused_until:null,share_sensitive:false,remote_ai_enabled:false,free_only:true,autonomy:"manual",brief_enabled:false,brief_time_minutes:480,language:"en",keep_sensitive_local:true,prefer_on_device:true,auto_fallback_on_limit:false`. Save full object; unknown fields ignored only for forwards-compatible optional presentation data, validation rejects invalid domain values (`brief_time_minutes` must be `0..1439`).

`TaskProposal`: `title,instructions,timezone,trigger:{kind:"once",at:seconds}` or trigger `{kind:"daily",hour:0..23,minute:0..59}`, `next_run_at`, `action:"reminder" | "brief"`, `execution_authority:"device"`, `interpretation`. `Task` adds `id,state,version,created_at,updated_at,last_result` where `state` includes `awaiting_acceptance`. Source text that requires research/external work is not silently treated as a reminder. A daily schedule tracks local wall time with an IANA zone; DST policy is documented and tested.

`ScamCheckResult`: `risk_level` (`"clear" | "caution" | "warn"`), `categories`, `explanation` (EN or HI), `safety_notice`, `helpline` (`"1930 / cybercrime.gov.in"` when flagged), `signals`.

`NeedsYouItem`: `id,kind` (`"awaiting_acceptance" | "blocked_reminder"`), `source_table,source_id,task_id,title,detail,reason_code,created_at`.

`ActionPolicyEvaluation`: `allowed,risk_class` (`"read" | "write" | "sensitive" | "forbidden"`), `forbidden_category`, `registered,reason`.

`DailyBriefRecord`: `run_id,task_id,completed_at,title,body`. Composed deterministically on-device with no network or model calls.

`NotificationCandidate`: `id,task_id,title,body,eligible,reason`. Eligible is core quiet-hours/cap/dedupe eligibility. OS permission is separately checked by Android; in-app durable result remains available even if OS delivery fails. Android uses stable notification IDs to avoid duplicate presentation.

`ReminderHealthSummary`: `active_reminder_count,pending_notification_count,posted_count,blocked_count,suppressed_count,last_blocked_reason,lateness_sample_count,within_2m_count,within_15m_count,over_15m_count,last_lateness_seconds,max_lateness_seconds,avg_lateness_seconds`. `last_blocked_reason` is strictly normalized to allowlisted code tokens (`post_notifications_denied`, `notifications_disabled`, `channel_blocked`, `security_exception`, `proactive_disabled`, `permission_denied`, `notifications_blocked`, `unknown`) and never contains user text.

`RedactedDiagnosticsSummary`: `schema_version,core_version,memory_count,conversation_count,proactive_enabled,quiet_hours_configured,daily_notification_limit,brief_enabled,remote_ai_enabled,free_only,reminder_health`. Contains aggregate counts and policy flags only; never contains conversations, memories, companion text, or reminder titles.

`Activity`: `id,kind,summary,created_at,entity_id?` contains safe operational summaries, no raw prompts or secrets.

Provider `configJson` is ephemeral, comes from Keystore, and is never stored by core or included in logs/export. The implemented provider configuration and eligibility restrictions are documented in `API_PROVIDERS.md`. Retryable errors preserve bounded `retry_after_seconds`; automatic conversation resend is disabled. `StreamEvent` uses `type` plus relevant `text`, `message`, `usage` or `message_id` fields, e.g. `{type:"delta",text:"Hello"}`, `{type:"error",message:"Rate limited",code:"rate_limit"}`, `{type:"done",message_id:"..."}`. Error/incomplete stream must not become successful done.

## Evolution and verification

One operation per explicit exported method, shared schema definitions and Kotlin facade; no generic method-name dispatch. Validate bounded input sizes, recover panics at the FFI boundary, never free foreign pointers unsafely. Test names/symbols using actual Android loading, malformed JSON and complete CRUD/restart flow. Evaluate JNI overhead/library size on the built candidate; keep UniFFI as a documented alternative, not a falsely benchmarked competitor. Public Rust domain types remain independent of JNI.

Sensitive-memory sharing is refused by core in this development build. A maximum of four active store handles and four active conversation streams are retained; idle store handles can be evicted safely. No model-generated permission or paid authorization is accepted.
