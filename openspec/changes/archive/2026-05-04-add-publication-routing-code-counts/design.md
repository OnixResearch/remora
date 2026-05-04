## Context

`review-publish-report.json` includes bounded `comment_details` with `routing_reason_code`, but operators need summary counts for dashboards.

## Decisions

### 1. Report-layer aggregation

**Choice:** Aggregate in `src/cli.rs` when building `ReviewPublicationReport`.

**Rationale:** Publication routing evidence is shell/report data; `changebot-core` must not learn provider routing or report-shaping concerns.

### 2. Stable bounded ordering

**Choice:** Emit counts in fixed enum order and omit zero-count entries.

**Rationale:** Deterministic ordering keeps reports diffable and bounded while avoiding dashboard parsing of individual comments.

## Risks / Trade-offs

- **Schema growth:** Additive JSON field only; existing fields remain intact.
- **Provider leakage:** Counts use neutral reason-code enum only, with no provider positions or raw payloads.
