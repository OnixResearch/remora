## Context

`plan_code_review_run` currently checks `ReviewPolicy::publish_inline_comments`, searches `DiffObservation.inline_anchors`, and silently keeps the finding for summary fallback when no anchor matches. This is safe but opaque.

## Decisions

### 1. Reuse `Effect::EscalateReview`

**Choice:** Add an `EscalateReview` effect with one cloned finding when inline publication was requested but no matching anchor exists and fallback is allowed.

**Rationale:** The effect already represents human/operator attention without adding new provider-facing behavior. It is bounded by the already validated finding count and carries no secrets.

**Alternative:** Add a new coverage field to core input. Rejected for this slice because existing diff anchors are enough to explain whether a specific finding can be anchored, and CLI coverage artifacts already audit aggregate coverage.

### 2. Preserve fallback semantics

**Choice:** Keep summary fallback behavior unchanged; escalation is additional evidence only.

**Rationale:** Review output compatibility is more important than changing publication policy in this audit slice.

## Risks / Trade-offs

- **More effects:** Consumers may see an extra escalation effect. Mitigation: reason string is stable and bounded, and existing review dry-run/report paths already serialize effects.
- **Duplicate finding evidence:** The same finding appears in summary fallback and escalation. Mitigation: this explicitly ties the summary fallback to the unanchored reason.
