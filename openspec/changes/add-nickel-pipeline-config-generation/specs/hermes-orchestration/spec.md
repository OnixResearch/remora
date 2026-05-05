## ADDED Requirements

### Requirement: Nickel typed pipeline config generation [r[hermes-orchestration.nickel-pipeline-config-generation]]

Changebot MUST provide a repo-local Nickel-authored pipeline configuration surface that uses Nickel static type annotations and runtime contracts to generate bounded radar/external-analysis stage config JSON from one human-authored pipeline model.

#### Scenario: Nickel typing rejects malformed pipeline authorship [r[hermes-orchestration.nickel-pipeline-config-generation.scenario.typecheck-rejects-malformed]]

- GIVEN a human-authored Nickel pipeline config with malformed field types, missing required records, or unsupported enum values
- WHEN the operator runs Nickel typechecking/export
- THEN the Nickel layer MUST fail before writing stage config JSON
- AND Changebot MUST NOT infer replacement values from ambient repository, state, provider, or scheduler context

#### Scenario: Nickel contracts enforce bounded operator inputs [r[hermes-orchestration.nickel-pipeline-config-generation.scenario.contracts-enforce-bounds]]

- GIVEN a Nickel pipeline config with empty repository ids, absolute or parent-traversing paths, invalid `sha256:` digests, stale Tiger Style policy keys, or non-positive bounds
- WHEN the config is evaluated for export
- THEN Nickel contracts MUST reject the invalid operator-authored values with actionable diagnostics
- AND secrets, provider tokens, external tool payloads, and unbounded source snippets MUST NOT be accepted as pipeline policy fields

#### Scenario: Export derives all stage configs from one model [r[hermes-orchestration.nickel-pipeline-config-generation.scenario.derived-stage-configs]]

- GIVEN a valid typed Nickel pipeline model with explicit root/state/output paths, repository ids, external source kind, and policy bounds
- WHEN the operator exports the pipeline configs
- THEN the export MUST produce bounded JSON for extraction radar, Tiger Style radar, external-analysis import or wrapper handoff, and radar correlation using consistent derived artifact paths
- AND the export SHOULD include a bounded manifest or documented lint order for downstream validation

### Requirement: Nickel pipeline exports remain Rust-validated [r[hermes-orchestration.nickel-pipeline-config-rust-validation]]

Changebot MUST treat Nickel-generated pipeline configs as operator-authored input that still passes through existing Rust `config lint` shape, semantic artifact, and structured diagnostic validation before any pipeline stage executes.

#### Scenario: Rust lint validates Nickel exports in dependency order [r[hermes-orchestration.nickel-pipeline-config-rust-validation.scenario.lint-exported-configs]]

- GIVEN Nickel has exported stage config JSON files for a pipeline
- WHEN the operator or test harness runs `changebot config lint` for each stage in dependency order
- THEN Changebot MUST validate each exported config through the same typed Rust validators and explicit artifact path checks used for hand-authored JSON
- AND any `--output` lint report MUST preserve stable diagnostic codes, fields, artifact roles, optional paths, and human messages

#### Scenario: Nickel does not replace core validation [r[hermes-orchestration.nickel-pipeline-config-rust-validation.scenario.core-validation-remains-rust-owned]]

- GIVEN persisted artifacts, external-analysis observations, reasoning responses, and radar correlation results produced after Nickel export
- WHEN Changebot ingests or correlates those values
- THEN `changebot-core` and shell-boundary Rust validators MUST remain the authority for schemas, bounds, provenance, and fail-closed behavior
- AND Nickel MUST NOT become a dependency of `changebot-core` or the deterministic hot path

#### Scenario: Export is read-only except explicit output files [r[hermes-orchestration.nickel-pipeline-config-rust-validation.scenario.export-read-only]]

- GIVEN an operator exports a Nickel pipeline config
- WHEN Nickel evaluation or any helper wrapper writes generated config files
- THEN the operation MUST write only explicit requested config/manifest paths
- AND it MUST NOT execute scanners, reasoning CLIs, forge providers, repository mutations, or external tool runtimes
