## ADDED Requirements

### Requirement: Pipeline manifest contract authority runtime validation [r[hermes-orchestration.pipeline-contract-authority-runtime]]

Changebot MUST validate pipeline manifest contract-authority metadata at runtime for Nickel-authored pipeline manifests before executing or aggregating pipeline stages.

#### Scenario: Nickel-only authority is accepted [r[hermes-orchestration.pipeline-contract-authority-runtime.scenario.accept-nickel-only]]

- GIVEN a pipeline manifest exported from the Nickel pipeline template with `contract_authority.owner = "nickel"`
- AND `contract_authority.mode = "nickel-only"`
- AND `contract_authority` forbids parallel JSON Schema contract exports
- WHEN `changebot pipeline lint` or `changebot pipeline run` validates the manifest
- THEN Changebot MUST accept the manifest authority and continue with the normal bounded config validation flow

#### Scenario: Contradictory authority fails before stage execution [r[hermes-orchestration.pipeline-contract-authority-runtime.scenario.reject-contradictory-authority]]

- GIVEN a pipeline manifest with a supported schema version but contract authority that is missing required Nickel-only fields, names a non-Nickel owner, uses a non-`nickel-only` mode, or permits JSON Schema as a parallel contract export
- WHEN `changebot pipeline lint` or `changebot pipeline run` validates the manifest
- THEN Changebot MUST fail closed with a structured diagnostic identifying the invalid contract-authority field
- AND it MUST NOT execute stage lints, scanner adapters, report writers, provider calls, or reasoning commands

#### Scenario: Rust remains runtime validator [r[hermes-orchestration.pipeline-contract-authority-runtime.scenario.rust-runtime-validator]]

- GIVEN Nickel declares the external pipeline/dashboard-facing contract policy
- WHEN Rust receives the exported JSON manifest
- THEN Rust MUST validate the received manifest shape and authority before trusting paths, stages, or contract metadata
- AND Nickel MUST NOT be invoked from the deterministic core or used as the runtime validator for untrusted shell inputs
