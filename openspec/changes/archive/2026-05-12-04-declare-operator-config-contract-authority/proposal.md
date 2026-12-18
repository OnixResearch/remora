## Why

Review-product and pipeline manifests now declare Nickel-only external contract authority. Top-level operator configuration is also Nickel-authored and consumed by Rust, but it does not yet state the same authority boundary. Extending the pattern would make operator policy ownership explicit without weakening Rust runtime validation.

## What Changes

- **Operator config authority**: Add Nickel-authored contract-authority metadata to exported operator config or an adjacent operator contract manifest.
- **Rust validation**: Ensure Rust config lint/validation checks the authority where it is part of the runtime handoff.
- **Docs**: Clarify that Nickel owns mergeable operator policy contracts while Rust remains the final runtime validator.

## Capabilities

### Modified Capabilities
- `hermes-orchestration`: Operator policy exports declare explicit contract authority and no-parallel-schema policy.
- `architecture`: Runtime validation remains fail-closed for exported operator configuration.

## Impact

- **Files**: `config/changebot/*.ncl`, config DTO/validation, tests, docs.
- **APIs**: Exported operator config may gain contract-authority metadata or a separate manifest.
- **Dependencies**: No new dependencies.
- **Testing**: Nickel export, config lint positive/negative tests, docs checks.
