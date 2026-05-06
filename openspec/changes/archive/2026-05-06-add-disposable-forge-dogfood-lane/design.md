## Context

Existing Changebot rails can prepare drafts, push refs, publish reviews, and summarize schedule state. They mostly prove local contracts. Real provider APIs still need a safe, repeatable lane with disposable boundaries.

## Goals / Non-Goals

**Goals:** prove provider mutation paths against disposable repositories, keep dry-run token-free, write bounded receipts, and fail closed before any ambiguous mutation.

**Non-Goals:** production repository automation, ambient credential discovery, unbounded provider discovery, or forge-specific domain vocabulary in core.

## Decisions

### 1. Disposable target evidence is mandatory

**Choice:** Execute mode requires explicit target markers and allowlisted provider URL/repository identity.

**Rationale:** Prevents accidental production mutation while still allowing real HTTP behavior.

**Alternative:** Use naming conventions only. Rejected because names are not a sufficient safety boundary.

### 2. Dry-run and execute share readiness validation

**Choice:** Dry-run validates the same input, pushed-ref, check, and publication readiness receipts but skips credential lookup and provider calls.

**Rationale:** Makes the lane useful in CI and cron without secrets while keeping execute behavior predictable.

### 3. Receipts are the operator interface

**Choice:** Every lane stage writes bounded JSON receipts and a final status summary.

**Rationale:** Operators need evidence without parsing logs, and cron should route on stable codes.

## Risks / Trade-offs

**Provider differences** → keep provider-specific request details behind adapters and expose neutral status/result fields.

**Accidental mutation** → require explicit execute flag plus disposable target evidence plus clean/pushed/check receipts.
