## Context

`review-product-template` established a compact discovery pattern for Nickel-authored review-product contracts. Pipeline contracts now have Nickel-only authority but no equivalent discovery surface.

## Goals / Non-Goals

**Goals:**
- Add a small JSON command for pipeline contract discovery.
- Keep the receipt as metadata/discovery, not an exported schema.
- Compare discovery output to Nickel export in the existing pipeline check.

**Non-Goals:**
- Adding JSON Schema or OpenAPI.
- Running pipeline stages from the discovery command.
- Replacing `pipeline run` or `pipeline lint` receipts.

## Decisions

### 1. Mirror the review-product discovery pattern

**Choice:** Use a bounded command that emits path, schema version, authority, and export command.

**Rationale:** It is easy for dashboards to consume and already matches project conventions.

**Alternative:** Require consumers to run Nickel export themselves. Rejected because consumers still need stable path/schema metadata.

### 2. Validate against Nickel in script/Nix rail

**Choice:** Extend `scripts/check-nickel-pipeline-configs.sh` first, then optionally add a Nix check if not already present.

**Rationale:** Drift should be caught where Nickel pipeline generation is already exercised.

## Risks / Trade-offs

**Discovery command mistaken for contract authority** → Receipt must explicitly point to Nickel and state it is not a parallel schema.
