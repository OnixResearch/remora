## Context

`review-report.json` includes `escalation_notes`, each with a stable `reason_code`. Aggregation is a shell/report concern, not a core planning change.

## Decision

Add a bounded `escalation_reason_code_counts` vector to `ReviewRunReport` with one entry per known report reason code that appears. Each entry contains `reason_code` and `count`.

## Constraints

- Do not change `changebot-core` effect compatibility.
- Do not include provider positions, raw provider payloads, or secrets.
- Compute counts from already bounded notes; fail closed on integer conversion overflow.
