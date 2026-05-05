## Context

`review-schedule status` can already summarize the latest rollup or pre-run setup failure sidecar and can fail closed with bounded `--fail-on` selectors. Cron dashboards need an auditable root artifact that records the status invocation that caused an alert without rerunning the command or parsing stderr.

## Goals / Non-Goals

**Goals:**
- Write one bounded root `review-schedule-last-status.json` artifact for each successfully constructed status report.
- Preserve stable selector names, matched selector names, health, alerting, mode, pre-run failure count, failure-code counts, and source artifact paths.
- Write the artifact before fail-on enforcement returns a nonzero alert.

**Non-Goals:**
- Do not scan retained child run directories.
- Do not copy raw provider payloads, diffs, inline positions, tokens, or secrets.
- Do not change schedule run or summary artifact schemas beyond documenting the new status sidecar.

## Decisions

### 1. Status-only sidecar at the schedule state root

**Choice:** `review-schedule status` writes `review-schedule-last-status.json` next to the existing schedule root artifacts.

**Rationale:** Dashboards and cron wrappers already know the schedule state root and can read one stable path. Keeping it status-owned avoids mutating historical schedule or rollup artifacts.

**Alternative:** Append status invocations to an index. Rejected because retention, truncation, and concurrent cron semantics are unnecessary for the latest health probe.

**Implementation:** Build a `ReviewScheduleLastStatusReport` from the constructed `ReviewScheduleStatusReport`, then write it before `enforce_review_schedule_status_fail_on`.

### 2. Bounded selector evidence

**Choice:** Store both configured/explicit selector names and the subset that matched the constructed status report.

**Rationale:** This is enough to explain nonzero fail-on exits without exposing provider data or requiring consumers to reimplement selector matching.

**Alternative:** Store only `alerting=true`. Rejected because it does not explain which selector caused the alert.

**Implementation:** Reuse the existing bounded selector parser and failure-code enum; derive matched names with the same predicate used for fail-on decisions.

### 3. Source path references only

**Choice:** Store latest schedule/rollup paths, or the pre-run sidecar path plus an empty rollup path for pre-run mode.

**Rationale:** Operators can follow bounded source artifacts when needed while the last-status artifact remains small and safe.

**Alternative:** Embed source report contents. Rejected because it risks duplicating larger payloads and broadens the artifact boundary.

## Risks / Trade-offs

**Write failure blocks status output** → Treat inability to write the status artifact as a status command error, preserving fail-closed operator behavior.

**Selector drift** → Use the same enum-to-name helper for configured selectors and matched selectors so dashboards see stable names that match CLI inputs.

**Pre-run sidecar fallback** → Preserve the existing fallback behavior: if no summary exists but a pre-run failure sidecar exists, status produces a bounded pre-run report and writes last-status before any fail-on exit.
