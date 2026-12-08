export const meta = {
  name: 'wingman-increment',
  description: 'One Wingman increment per docs/MASTER_PLAN.md §6.2: Opus frames, Sonnet builds and attacks, Opus reviews, Haiku documents',
  whenToUse: 'Run with args {increment: "I1", brief: "..."} to execute one increment of docs/MASTER_PLAN.md',
  phases: [
    { title: 'Frame', detail: 'Opus writes the spec and disjoint work items', model: 'opus' },
    { title: 'Build', detail: 'Sonnet per work item, worktree-isolated', model: 'sonnet' },
    { title: 'Attack', detail: 'Sonnet adversarial tests from the spec only', model: 'sonnet' },
    { title: 'Review', detail: 'Opus contract review and go/no-go', model: 'opus' },
    { title: 'Document', detail: 'Haiku ledger/docs from the evidence packet', model: 'haiku' },
  ],
}

// args: { increment: 'I1', brief: 'optional extra owner direction' }
const inc = (args && args.increment) || 'I1'
const brief = (args && args.brief) || ''

const SPEC = { type: 'object', properties: {
  goal: { type: 'string' },
  non_goals: { type: 'array', items: { type: 'string' } },
  work_items: { type: 'array', items: { type: 'object', properties: {
    id: { type: 'string' }, task: { type: 'string' },
    owned_files: { type: 'array', items: { type: 'string' } },
    acceptance_commands: { type: 'array', items: { type: 'string' } },
    invariants: { type: 'array', items: { type: 'string' } },
  }, required: ['id', 'task', 'owned_files', 'acceptance_commands'] } },
  failure_path_tests: { type: 'array', items: { type: 'string' } },
  dp_rows_and_scenarios: { type: 'array', items: { type: 'string' } },
}, required: ['goal', 'work_items'] }

const BUILD = { type: 'object', properties: {
  id: { type: 'string' }, branch: { type: 'string' }, files_changed: { type: 'array', items: { type: 'string' } },
  commands: { type: 'array', items: { type: 'object', properties: {
    cmd: { type: 'string' }, exit_code: { type: 'number' }, summary: { type: 'string' } }, required: ['cmd', 'exit_code'] } },
  environment: { type: 'string' }, limitations: { type: 'array', items: { type: 'string' } },
}, required: ['id', 'files_changed', 'commands', 'environment'] }

phase('Frame')
const spec = await agent(
  `Read AGENTS.md, docs/MASTER_PLAN.md (increment ${inc}, sections 6.2 and 6.3), docs/EXECUTION_LEDGER.md and the relevant ADR. ${brief}
Write the spec for increment ${inc}: goal, non-goals, and work items whose owned_files sets are DISJOINT, each with its acceptance commands and invariants. Do not write code.`,
  { label: `frame:${inc}`, phase: 'Frame', model: 'opus', schema: SPEC })

const results = await pipeline(spec.work_items,
  w => agent(
    `Implement work item ${w.id} of increment ${inc}: ${w.task}
Touch ONLY these files: ${w.owned_files.join(', ')}. Invariants: ${(w.invariants || []).join('; ')}.
Run and report: ${w.acceptance_commands.join(' ; ')}. Also cargo fmt --check and clippy -D warnings where Rust changed. Commit to a branch named wip/${inc}-${w.id}.
Label local runs with OS/toolchain; they are not CI evidence. Never handle secrets.`,
    { label: `build:${w.id}`, phase: 'Build', model: 'sonnet', isolation: 'worktree', schema: BUILD }),
  (built, w) => agent(
    `Without reading the implementation, write adversarial and boundary tests for work item ${w.id} from this spec only: ${w.task}. Invariants: ${(w.invariants || []).join('; ')}. Failure paths: ${(spec.failure_path_tests || []).join('; ')}.
Check out branch ${built && built.branch}, add the tests, run them, and report which fail.`,
    { label: `attack:${w.id}`, phase: 'Attack', model: 'sonnet', isolation: 'worktree' })
    .then(attack => ({ built, attack })))

phase('Review')
const review = await agent(
  `Review increment ${inc} against AGENTS.md and the MASTER_PLAN §6.2 contract checklist (authority in code, no secrets/bodies in logs or fixtures, one execution authority, no blind retry, migration fixtures, no mock labelled verified, no unapproved dependency license).
Spec: ${JSON.stringify(spec)}
Build and attack results: ${JSON.stringify(results)}
Return: blockers (with file and fix), go/no-go for merge, and an evidence packet (exact commands, exit codes, environment, limitations, statuses allowed: Planned/Implemented/Tested only; Tested requires a CI run ID).`,
  { label: `review:${inc}`, phase: 'Review', model: 'opus' })

phase('Document')
const docs = await agent(
  `Draft a docs/EXECUTION_LEDGER.md entry for increment ${inc} and any KNOWN_LIMITATIONS.md changes, using ONLY facts in this evidence packet. Add no claims, numbers or status words that are not in it. Return the draft text; do not edit files.
${review}`,
  { label: `docs:${inc}`, phase: 'Document', model: 'haiku' })

return { spec, results, review, docs }
