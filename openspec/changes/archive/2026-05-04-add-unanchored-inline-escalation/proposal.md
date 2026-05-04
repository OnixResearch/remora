## Why

Review-fetch now records inline-anchor coverage, but review planning silently demotes requested inline comments to summary fallback when no matching anchor exists. Operators need a bounded, neutral explanation so they can distinguish intentional fallback from a missing provider or diff anchor.

## What Changes

- Emit a bounded `EscalateReview` effect when a finding requested for inline publication cannot be matched to observed anchor metadata and summary fallback is allowed.
- Keep fail-closed behavior unchanged when summary fallback is disabled.
- Preserve provider-neutral core behavior and avoid provider-specific positions or tokens.

## Capabilities

### Modified Capabilities
- `code-review.findings-comments`: records auditable escalation evidence for unanchored inline fallback.

## Impact

- **Files**: `changebot-core` review planning, docs, OpenSpec code-review spec.
- **APIs**: Existing effect enum reused; no serialized shape changes.
- **Testing**: Focused core test plus full cargo/OpenSpec/Nix verification.
