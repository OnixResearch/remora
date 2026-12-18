## ADDED Requirements

### Requirement: Radar correlation sample config [r[hermes-orchestration.radar-correlation-sample-config]]

Changebot MUST provide a scheduler-friendly `radar-correlate sample` command that emits a bounded example radar correlation config from explicit operator-supplied artifact paths.

#### Scenario: Sample writes usable config [r[hermes-orchestration.radar-correlation-sample-config.scenario.usable-config]]

- GIVEN an operator supplies an extraction candidates path, Tiger Style repository id/path, and optionally an external-analysis artifact or import report path
- WHEN the operator runs `changebot radar-correlate sample` with stdout or `--output` mode
- THEN Changebot MUST emit JSON accepted by `changebot radar-correlate --config`
- AND the sample MUST NOT read artifacts, infer repository roots, invoke tools, mutate source files, or require credentials
