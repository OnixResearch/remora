## Why

The pipeline Nickel manifest now declares `contract_authority.mode = "nickel-only"`, but the strongest enforcement currently lives in shell/Nix checks. Runtime pipeline entrypoints should fail closed when a Nickel-exported manifest carries missing or contradictory contract-authority metadata, so dashboards and operators do not accidentally rely on parallel or stale contract formats.

## What Changes

- **Runtime validation**: `pipeline run` and `pipeline lint` validate Nickel-only contract-authority fields when present or required for Nickel pipeline manifests.
- **Negative evidence**: malformed authority, non-Nickel owners, non-`nickel-only` modes, and JSON Schema parallel-export allowances fail with structured diagnostics before stage execution.
- **Compatibility boundary**: runtime validation remains in Rust; Nickel remains the mergeable source for external operator/dashboard contract policy.

## Capabilities

### Modified Capabilities
- `hermes-orchestration`: Pipeline manifests are validated fail-closed for contract-authority drift.
- `architecture`: The shell boundary records explicit structured errors for invalid operator contract metadata.

## Impact

- **Files**: `src/cli/preamble.rs`, `src/cli/pipeline.rs`, `src/cli/tests_pipeline.rs`, docs as needed.
- **APIs**: Existing pipeline manifest JSON gains validated `contract_authority` semantics.
- **Dependencies**: No new dependencies.
- **Testing**: Positive Nickel manifest test, negative malformed-authority tests, existing Nickel pipeline check.
