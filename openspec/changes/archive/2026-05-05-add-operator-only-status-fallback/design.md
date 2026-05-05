## Context

`review-schedule status` already joins schedule health with `operator-stint` artifacts, but it requires either schedule summary artifacts or a pre-run failure sidecar. That makes the newly-added operator artifact workflow hard to dogfood independently.

## Decision

When schedule summary lookup fails and no pre-run failure sidecar exists, build a bounded status report from `OperatorStatusSummary` alone. Use mode `operator-only`, zero schedule counts, degraded health only if operator receipt health is degraded, and no latest schedule/rollup paths.

## Risks

- Operators may confuse operator-only status with a real schedule run. Mitigation: the `mode` field is explicit and schedule counts are zero.
- Fail-on behavior could become inconsistent. Mitigation: reuse the existing status selector matcher over the same `ReviewScheduleStatusReport` shape.
