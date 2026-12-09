# B06 independent review report

Fill in every field. Keep this file free of keys, credentials, the approval JSON, private conversations and raw provider responses. The owner commits it, unchanged, as the `independent_review` evidence file (see `README.md`, section 6.2).

## 1. Header

| Field | Value |
| --- | --- |
| Reviewer | `<human name, or model name and version>` |
| Model family | `<for example Gemini, GPT, Llama, Mistral, or "human">` |
| Statement | I am not a Claude-family (Anthropic) model, and no Claude-family model drafted, summarised or checked this report. |
| Review dates | `<YYYY-MM-DD> to <YYYY-MM-DD>` |
| Repository | `DecoyINDIA/Wingman` |
| Reviewed commit (`reviewed_commit`) | `<40 lowercase hex>` |
| Release scope (`release_scope`) | `L1` |
| Environment | `<OS, CPU, Rust toolchain, JDK, Android SDK, emulator API levels, PostgreSQL version>` |

## 2. Commands run

One row per command from `README.md` section 4. A command that was not run is listed with the reason. A command that did not run is not a pass.

| # | Command | Exit status | Result summary (last lines of output) |
| --- | --- | --- | --- |
| 1 | `cargo fmt --all -- --check` | | |
| 2 | `cargo clippy --locked --workspace --all-targets -- -D warnings` | | |
| 3 | `cargo test --locked --workspace --lib --bins --tests` | | |
| 4 | `cargo test --locked -p wingman-core --test schedule_hi -- --nocapture` | | seed `parsed x/y, clarify x/y`; heldout `...`; heldout_independent `...` |
| 5 | `python3 -m unittest discover -s tests/release -p 'test_*.py'` | | |
| ... | | | |

## 3. Findings

Severity is defined in `README.md` section 5. Every finding needs a concrete failure scenario and evidence (a command and its output, or a reasoned trace with file and line).

| ID | Severity | Area | File:line | Failure scenario | Evidence | Status at reviewed commit |
| --- | --- | --- | --- | --- | --- | --- |
| R-01 | | | | | | open |

## 4. Answers to the review questions

Answer every question in `README.md` section 3.2 with `yes`, `no` or `unknown`, the evidence, and the finding ID if it is a problem.

| Question | Answer | Evidence | Finding |
| --- | --- | --- | --- |
| 1 | | | |
| 2 | | | |
| ... | | | |
| 28 | | | |

## 5. Not executed

List everything that was not executed and why (for example: no physical device, no live provider key, no PostgreSQL, fuzz soak not run, emulator API level not available).

## 6. Post-review delta

State the only change you expect between the reviewed commit and the released commit: the addition of evidence files. Any other change voids this review for that change.

## 7. Verdict

`passed` only if no critical or high finding is open at the reviewed commit; otherwise `failed`.

| Field | Value |
| --- | --- |
| Verdict (`status`) | `passed` / `failed` |
| Open critical findings | `<count and IDs>` |
| Open high findings | `<count and IDs>` |
| Signature | `<reviewer name or model identifier, date>` |
