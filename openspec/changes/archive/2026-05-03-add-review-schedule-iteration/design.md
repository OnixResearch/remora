## Context

`review-orchestrate` already composes input/fetch, review planning, optional Hermes, and optional publication for one change request. Cron usage still needs external shell glue to loop over multiple configured repositories and guard overlapping runs.

## Decisions

### 1. Explicit scheduled review config

**Choice:** Add `schedule` to `OperatorConfig` with `enabled`, `max_runs_per_invocation`, `retention_run_count`, and a bounded list of repository entries. Each entry carries provider config plus explicit change-request ids.

**Rationale:** Iteration stays deterministic and operator-controlled. Changebot does not discover or infer repositories from ambient checkout state.

**Alternative:** Scan providers for all open requests. Rejected for this slice because it needs pagination, permissions, filtering policy, and more provider-specific API surface.

### 2. Local lockfile, not daemon state

**Choice:** `review-schedule` creates a lockfile in the explicit state directory with create-new semantics and removes it at the end of the run.

**Rationale:** Hermes cron/service invocations are separate processes; a local lock prevents accidental overlap without introducing a daemon.

**Alternative:** Keep an in-memory lock. Rejected because cron invocations do not share process memory.

### 3. Retention by run directory count

**Choice:** Store per-item artifacts below `runs/<safe-repo-and-cr-id>/` and delete oldest run directories after the top-level report is written, keeping at least the configured count.

**Rationale:** Bounded artifact growth is operator-visible and easy to audit.

**Alternative:** Time-based cleanup. Rejected for this slice because count-based cleanup is deterministic in tests and avoids clock-skew policy.

## Risks

**Deleting evidence** → Retention is disabled unless explicitly configured above zero, only removes child directories under `runs/`, and never removes the current run directory before the report is written.

**Provider side effects in dry-run** → Dry-run validates schedule shape and writes reports without token resolution or provider fetches.

**Partial execution failure** → Each item records status/error and the schedule continues up to the bounded run count; the top-level report records processed/skipped/failed counts.
