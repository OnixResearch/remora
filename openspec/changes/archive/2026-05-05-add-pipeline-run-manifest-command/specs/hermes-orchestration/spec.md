## ADDED Requirements

### Requirement: Manifest-driven pipeline execution [r[pipeline-run-manifest]]

Changebot MUST provide a manifest-driven pipeline runner that executes supported radar/external-analysis stages from an explicit pipeline manifest after linting each stage immediately before execution.

#### Scenario: Lint-first successful execution [r[pipeline-run-manifest.scenario.success]]

- GIVEN a valid `changebot.nickel-pipeline.v1` manifest with supported config exports and lint order
- WHEN an operator runs `changebot pipeline run --manifest <manifest> --output <report>`
- THEN Changebot MUST validate the manifest and lint each stage before executing that stage
- AND MUST execute the supported stages in manifest order using explicit config paths and deterministic state directories
- AND MUST write a bounded aggregate report containing per-stage receipts and zero diagnostics.

#### Scenario: Stage lint failure prevents that stage execution [r[pipeline-run-manifest.scenario.lint-failure]]

- GIVEN a manifest whose next stage config export fails lint
- WHEN an operator runs `changebot pipeline run --manifest <manifest> --output <report>`
- THEN Changebot MUST return a nonzero error before invoking that failing stage
- AND MUST write a bounded error report when an explicit output path is provided.

#### Scenario: Unsupported execution stage is rejected [r[pipeline-run-manifest.scenario.unsupported-stage]]

- GIVEN a manifest that names an unsupported stage kind or unsupported schema
- WHEN `pipeline run` parses the manifest
- THEN Changebot MUST fail closed with a structured diagnostic rather than inferring or skipping stage behavior.

### Requirement: Pipeline run side-effect boundary [r[pipeline-run-boundary]]

The manifest-driven runner MUST NOT run Nickel exports, direct external tool adapters beyond existing stage commands, forge providers, repository mutations, or reasoning execute mode.

#### Scenario: Reasoning-capable stages remain dry-run [r[pipeline-run-boundary.scenario.reasoning-dry-run]]

- GIVEN a manifest with extraction, Tiger Style, or radar-correlation stages
- WHEN `pipeline run` executes those stages
- THEN Changebot MUST pass dry-run reasoning controls to those stages
- AND MUST record report artifact paths without executing Hermes/Clankers reasoning calls.
