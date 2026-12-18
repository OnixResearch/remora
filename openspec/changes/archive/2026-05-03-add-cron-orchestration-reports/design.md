## Context

Changebot already exposes cron-safe primitives: `scan`, `plan`, `apply`, and `publish`. The missing scheduler UX is durable report-path management. Cron should not need to parse stdout from one command to decide filenames for the next command, and Changebot should not infer repositories, remotes, or publication policy.

## Goals / Non-Goals

**Goals:**
- Persist plan/apply/publish stage JSON under a caller-provided state directory.
- Keep all mutating behavior behind the existing `apply --execute --isolated-worktree` and publication evidence gates.
- Emit a bounded manifest listing generated artifact paths and statuses.

**Non-Goals:**
- No scheduler daemon or Hermes plugin.
- No dependency candidate discovery beyond existing scan evidence; operators still provide explicit plan input candidates.
- No ambient forge remote inference or secret persistence.

## Decisions

### 1. CLI orchestration command

**Choice:** Add `changebot orchestrate --plan-input <json> --state-dir <dir> --config <json> --root <path> (--dry-run | --execute) [--scan-root <path>] [--isolated-worktree <path>] [--base-ref <ref>] [--keep-worktree] [--push-remote <remote>] [--publish-dry-run | --publish-execute]`.

**Rationale:** This matches existing CLI primitives and gives Hermes cron one command with explicit paths.

**Alternative:** Add a long-running service first. Rejected because cron + CLI is the current product direction and service lifecycle decisions are premature.

### 2. Fixed artifact filenames

**Choice:** Write `scan-report.json`, `plan.json`, `apply-report.json`, optional `publish-report.json`, and `orchestration-report.json` in the provided state directory.

**Rationale:** Deterministic names are easy for cron jobs and humans to inspect. The state directory is explicit, so operators can choose per-run directories.

### 3. Existing safety gates stay authoritative

**Choice:** Orchestration calls the same planning, apply, publish, config, and provider-readiness helpers as standalone commands.

**Rationale:** Avoid a second policy path. Publication dry-run/execute must keep failing closed on missing guarded execution or pushed refs for Forgejo/Gitea.

## Risks / Trade-offs

**Partial artifacts on failure** → Fixed stage names may leave earlier successful artifacts behind when a later stage fails. This is useful evidence, and the final manifest is written only on success.

**Cron overwrites state dir** → Operators should provide a per-run state directory. Changebot writes fixed files intentionally and does not invent timestamps.
