## MODIFIED Requirements

### Requirement: Radar config lint [r[hermes-orchestration.radar-config-lint]]

Changebot MUST expose a read-only config lint command for radar pipeline configuration JSON so operators can validate existing configs and their explicit artifact handoffs before running effectful pipeline stages.

#### Scenario: Valid radar pipeline configs pass lint [r[hermes-orchestration.radar-config-lint.scenario.valid-configs]]

- GIVEN explicit config files for extraction-radar, Tiger Style radar, external-analysis import, and radar correlation
- AND any artifact paths referenced by those configs point at the expected bounded artifact kind or supported captured input shape
- WHEN the operator runs `changebot config lint --kind <kind> --input <config.json>` for each supported kind
- THEN Changebot MUST deserialize and validate the config using the corresponding runtime bounds and policy validation
- AND it MUST read only the explicit artifact paths named by the selected config to validate path existence, size bounds, and artifact kind/schema compatibility
- AND it MUST return a bounded JSON report containing the command, kind, input path, status, and diagnostic count
- AND it MUST NOT run scanners, Tiger Style, external analysis tools, reasoning backends, radar correlation, provider calls, or repository mutations

#### Scenario: Stale Tiger Style policy fails closed [r[hermes-orchestration.radar-config-lint.scenario.stale-tigerstyle-policy]]

- GIVEN a Tiger Style radar config that uses stale policy fields or unsupported profile casing
- WHEN the operator runs `changebot config lint --kind tigerstyle-radar --input <config.json>`
- THEN Changebot MUST fail closed before running Tiger Style or reading repository contents
- AND the diagnostic MUST identify the invalid config field through the existing typed validation error path

#### Scenario: Artifact kind mismatch fails closed [r[hermes-orchestration.radar-config-lint.scenario.artifact-kind-mismatch]]

- GIVEN a syntactically valid radar pipeline config whose explicit artifact path points at the wrong handoff kind, an unsupported schema, a missing file, or an import report that references invalid normalized artifacts
- WHEN the operator runs `changebot config lint --kind <kind> --input <config.json>`
- THEN Changebot MUST fail closed through a bounded typed validation error before running any pipeline stage
- AND the diagnostic MUST identify the mismatched config field or artifact role
- AND the command MUST NOT infer replacement paths from ambient state or mutate any source, state, or provider artifact

#### Scenario: Unsupported kind fails closed [r[hermes-orchestration.radar-config-lint.scenario.unsupported-kind]]

- GIVEN a config lint invocation with an unsupported kind
- WHEN the command starts
- THEN Changebot MUST reject the invocation before reading unrelated files or inferring config shape from ambient paths
