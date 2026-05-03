## Context

Changebot already supports data-driven reasoning command templates and top-level `reasoning` config. `review-schedule` clones the top-level operator config per item and sets provider publication config before invoking review orchestration.

## Goals / Non-Goals

**Goals:**
- Let each scheduled repository optionally override reasoning CLI execution defaults.
- Keep inheritance explicit: absent repository override means top-level policy.
- Reuse existing `ReasoningOperatorPolicy` and `HermesCliConfig` validation.
- Keep dry-run token-free while still validating override shape.

**Non-Goals:**
- Adding arbitrary shell templates from config.
- Per-change-request overrides.
- Renaming historical `Hermes*` core/effect types.

## Decisions

### 1. Nullable full-policy repository override

**Choice:** Add `reasoning: Option<ReasoningOperatorPolicy>` to `ScheduledReviewRepository`.

**Rationale:** Reusing the existing policy avoids partial-merge ambiguity and keeps config validation simple. Operators either inherit top-level `reasoning` or provide a complete bounded replacement for that repository.

**Alternative:** Partial patches per field were rejected for this slice because they require merge semantics and more edge-case tests around optional null vs inherit.

### 2. Apply override before review orchestration

**Choice:** `run_scheduled_review_entry` clones `OperatorConfig`, sets provider publication fields, and replaces `item_config.reasoning` when the repository has an override.

**Rationale:** Existing review orchestration already consults `config.reasoning`; this keeps the seam localized to schedule expansion and avoids branching inside reasoning execution.

### 3. Validate before side effects

**Choice:** `validate_review_schedule_policy` validates any repository override with `validate_reasoning_operator_policy`.

**Rationale:** Invalid mixed queues should fail before lock-protected provider fetch, token lookup, or reasoning command spawn.

## Risks / Trade-offs

- **Config verbosity:** Full replacement is more verbose than partial overrides. This is acceptable for fail-closed MVP behavior and can be relaxed later with a separate partial-merge spec.
- **Historical naming:** `HermesCliConfig` remains as the internal external-reasoning client config for compatibility; docs describe the behavior in neutral reasoning CLI terms.
