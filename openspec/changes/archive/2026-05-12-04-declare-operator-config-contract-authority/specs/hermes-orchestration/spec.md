## ADDED Requirements

### Requirement: Operator config contract authority [r[hermes-orchestration.operator-config-contract-authority]]

Changebot MUST make the contract authority for Nickel-authored operator configuration explicit while preserving Rust fail-closed validation for runtime use.

#### Scenario: Operator config declares Nickel authority [r[hermes-orchestration.operator-config-contract-authority.scenario.declares-authority]]

- GIVEN an operator exports the default Nickel configuration or an operator contract manifest
- WHEN the exported artifact is inspected
- THEN it MUST declare Nickel as the owner of mergeable operator policy contracts
- AND it MUST declare a Nickel-only mode that forbids parallel JSON Schema contract exports unless a future OpenSpec explicitly changes that policy

#### Scenario: Runtime config validation remains Rust-owned [r[hermes-orchestration.operator-config-contract-authority.scenario.rust-validation]]

- GIVEN Rust receives exported operator configuration JSON
- WHEN `changebot config`, `config lint`, scheduled review, orchestration, publication, or reasoning commands validate it
- THEN Rust MUST continue to validate bounds, provider settings, token environment names, reasoning profiles, schedule limits, and side-effect gates fail-closed
- AND Nickel authority metadata MUST NOT replace runtime DTO validation

#### Scenario: Invalid operator authority fails deterministically [r[hermes-orchestration.operator-config-contract-authority.scenario.invalid-authority]]

- GIVEN an exported operator config or contract manifest has missing, contradictory, or non-Nickel contract-authority metadata
- WHEN the relevant config validation or contract check runs
- THEN Changebot MUST fail with a structured diagnostic before provider token lookup, provider calls, reasoning execution, or repository mutation
