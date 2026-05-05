## ADDED Requirements

### Requirement: Tiger Style radar sample config [r[hermes-orchestration.tigerstyle-radar-sample-config]]

Changebot MUST provide a scheduler-friendly `tigerstyle-radar sample` command that emits a bounded valid Tiger Style radar config from explicit operator-supplied paths and policy options.

#### Scenario: Sample emits accepted config [r[hermes-orchestration.tigerstyle-radar-sample-config.scenario.accepted-config]]

- GIVEN an operator supplies an explicit repository root and optionally a fixture path, tool version, profile, thresholds, and output path
- WHEN the operator runs `changebot tigerstyle-radar sample` in stdout or `--output` mode
- THEN Changebot MUST emit JSON accepted by `changebot tigerstyle-radar --config`
- AND the generated config MUST use canonical Tiger Style policy field names and serde enum values
- AND the sample command MUST NOT read repositories or fixtures, invoke Tiger Style, infer remotes, inspect credentials, mutate files outside `--output`, or require network access
