## Context

Per-run schedule artifacts already contain selected reasoning CLI/provider/model/fallbacks and bounded attempt evidence. Rollup/status/summarize receipts currently reduce this to attempt counts, which hides whether the configured Qwen profile was selected or accepted.

## Goals

- Make schedule-level receipts operator-grade for profile routing audits.
- Keep receipt fields bounded and additive.
- Avoid secrets, prompts, raw provider payloads, or raw logs.

## Non-Goals

- No live provider execution in this slice.
- No publication behavior changes.
- No migration away from legacy `review-hermes-report.json` compatibility names.

## Decisions

### Add aggregate profile counts

**Choice:** Add `reasoning_primary_profile_counts`, `reasoning_fallback_profile_counts`, `reasoning_accepted_profile_counts`, and `reasoning_failed_attempt_profile_counts` as bounded arrays of `{profile,count}` to rollup, summarize, and status reports.

**Rationale:** Counts are compact, dashboard-friendly, and avoid embedding full per-run attempts into high-level receipts.

### Use existing evidence sources

**Choice:** Primary/fallback configured counts come from per-run selected profile fields; accepted/failed counts come from bounded `ReasoningAttemptEvidence.profile`.

**Rationale:** This distinguishes configured routing from actual attempted/accepted routing.

## Risks / Mitigations

- **Unbounded profile explosion:** Apply existing report bounds and checked arithmetic.
- **Unknown primary profile:** Use a neutral `inline` profile label for inline policy routes with no named profile, while named selections preserve their identifier.
- **Backward compatibility:** Add fields without removing existing counts.
