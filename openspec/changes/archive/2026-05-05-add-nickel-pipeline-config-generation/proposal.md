## Why

Changebot now has strong per-kind `config lint` semantics and structured diagnostics, but operators still hand-author or generate several related JSON config files for extraction radar, Tiger Style radar, external-analysis import, and radar correlation. Those files repeat paths, schema choices, policy defaults, and artifact roles, so drift is still easy to introduce even though lint catches it later.

Nickel is already the repo-local mechanism for typed, mergeable operator policy. Extending that pattern to pipeline config generation lets operators define one typed pipeline model, derive all handoff config JSON from it, and catch stale or malformed policy earlier with Nickel typechecking/contracts before Rust performs fail-closed validation.

## What Changes

- Add Nickel-authored pipeline configuration modules for radar/external-analysis pipelines.
- Use Nickel static type annotations and runtime contracts for human-authored fields, derived paths, policy enums, artifact roles, and bounded numeric/string values.
- Export bounded JSON config artifacts for `extraction-radar`, `tigerstyle-radar`, `external-analysis`, and `radar-correlate` without replacing Rust validators.
- Add fixtures and documentation showing `nickel typecheck`, `nickel export`, and `changebot config lint` in dependency order.

## Out of Scope

- Moving `changebot-core` invariants, artifact schema validation, or untrusted tool-response validation into Nickel.
- Resolving credentials, invoking external tools, mutating repositories, or inferring paths from ambient state during Nickel export.
- Direct runtime coupling to Vericoder or any other external tool.
- Replacing existing Rust sample/demo commands; Nickel generation is an operator-authored config path that complements them.

## Capabilities

### Modified Capabilities

- `hermes-orchestration.nickel-policy`: extends repo-local Nickel policy from operator/runtime policy to typed pipeline config generation.
- `hermes-orchestration.radar-config-lint`: consumes generated config files as normal lint inputs and preserves structured diagnostic behavior.

## Impact

- **Files**: `config/changebot/*.ncl`, docs, CLI/tests as needed for export fixtures and lint wiring.
- **APIs**: No core API changes required; optional CLI/documentation additions may expose export/lint recipes.
- **Dependencies**: Uses existing Nickel tooling; no Nickel dependency in `changebot-core`.
- **Testing**: Verify with `nickel typecheck`, `nickel export`, focused Rust config lint tests, live generated pipeline lint smoke, OpenSpec validation, and workspace checks.
