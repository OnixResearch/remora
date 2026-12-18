## ADDED Requirements

### Requirement: Pipeline manifest lint command [r[hermes-orchestration.pipeline-lint-manifest-command]]

Changebot MUST provide a read-only `pipeline lint` command that validates a bounded exported pipeline manifest and runs existing config lint validation for the manifest's explicit stage config paths in dependency order.

#### Scenario: Lint explicit manifest order [r[hermes-orchestration.pipeline-lint-manifest-command.scenario.lint-explicit-order]]

- GIVEN a pipeline manifest with supported schema version, explicit `config_exports`, and `lint_order` entries for extraction-radar, tigerstyle-radar, external-analysis, and radar-correlate
- WHEN the operator runs `changebot pipeline lint --manifest <manifest.json>`
- THEN Changebot MUST run the same Rust config-lint validators for each listed stage in the manifest lint order
- AND Changebot MUST emit a bounded aggregate report with one stage result per linted config

#### Scenario: Reject manifest drift [r[hermes-orchestration.pipeline-lint-manifest-command.scenario.reject-manifest-drift]]

- GIVEN a manifest with an unsupported schema version, duplicate stage kind, unknown stage kind, missing export for an ordered stage, or mismatched order/export kind
- WHEN the operator runs pipeline lint
- THEN Changebot MUST reject the manifest before inferring replacement paths from ambient repository or state directories
- AND the rejection MUST preserve stable structured diagnostic fields when an output report is requested

#### Scenario: Preserve stage diagnostics [r[hermes-orchestration.pipeline-lint-manifest-command.scenario.preserve-stage-diagnostics]]

- GIVEN a manifest whose stage config path points at a semantically invalid config or wrong artifact kind
- WHEN pipeline lint reaches that stage
- THEN Changebot MUST surface the existing `config lint` diagnostic code, field, artifact role, optional path, severity, and human message in the aggregate report
- AND Changebot MUST return nonzero without running Nickel, scanners, reasoning CLIs, forge providers, repository mutations, or external tool runtimes

#### Scenario: Aggregate output is explicit [r[hermes-orchestration.pipeline-lint-manifest-command.scenario.aggregate-output-explicit]]

- GIVEN a pipeline lint invocation with `--output <report.json>`
- WHEN validation succeeds or fails with enough manifest context to report
- THEN Changebot MUST write only that explicit bounded aggregate report path
- AND Changebot MUST NOT write per-stage reports unless they are explicitly requested by another command
