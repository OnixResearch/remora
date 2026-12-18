## Context

Operator config Nickel files already define mergeable policy and are exported before Rust validation. Recent work made review-product and pipeline contracts explicit with `contract_authority`. Extending that to operator config is broader because the exported config may be consumed by many commands.

## Goals / Non-Goals

**Goals:**
- Declare authority for operator policy in Nickel.
- Validate authority where it crosses into Rust runtime inputs or checks.
- Avoid adding JSON Schema exports.

**Non-Goals:**
- Replacing existing config validation.
- Changing provider credentials or token handling.
- Introducing a new policy language.

## Decisions

### 1. Decide artifact placement before implementation

**Choice:** During implementation, choose between embedding authority in exported runtime config or exporting an adjacent operator contract manifest.

**Rationale:** Embedding affects all runtime config DTOs; an adjacent manifest may avoid broad compatibility churn. The implementation should pick the lowest-churn option that still provides deterministic validation.

**Alternative:** Documentation-only policy. Rejected because the goal is machine-checkable contract authority.

## Risks / Trade-offs

**Broad blast radius** → Start with a small manifest/check if embedding in the main runtime config would churn many tests.

**Policy duplication** → Keep wording centralized in Nickel and have Rust validate values, not generate alternate schemas.
