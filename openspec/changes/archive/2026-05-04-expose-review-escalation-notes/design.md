## Context

`changebot-core` already emits provider-neutral `Effect::EscalateReview` entries. `ReviewRunReport` includes the full plan, but operators should not need to inspect raw effects to find fallback reasons.

## Decisions

### 1. Additive report summary

**Choice:** Add `escalation_note_count` and `escalation_notes` to `ReviewRunReport`.
**Rationale:** Additive JSON fields keep compatibility and make fallback reasons visible in fixed artifacts.
**Implementation:** Derive notes from existing `Effect::EscalateReview` values in CLI/report construction.

### 2. Bounded neutral note shape

**Choice:** Each note carries reason, finding count, and finding locations/categories without provider-specific positions or secrets.
**Rationale:** Operators can audit fallback causes without leaking tokens or duplicating full raw effects.
**Alternative:** Copy full findings into a top-level field; rejected because raw findings already exist in the plan and can make reports noisier.

## Risks / Trade-offs

- Report duplication: mitigated by summarizing only reason/count/location/category evidence.
- Bound drift: use existing bounded conversion and core-validated finding data.
