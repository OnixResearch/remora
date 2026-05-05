## MODIFIED Requirements

### Requirement: Radar config lint [r[hermes-orchestration.radar-config-lint]]

Changebot MUST expose a read-only config lint command for radar pipeline configuration JSON so operators can validate existing configs, their explicit artifact handoffs, and bounded machine-readable diagnostics before running effectful pipeline stages.

#### Scenario: Valid radar pipeline configs pass lint [r[hermes-orchestration.radar-config-lint.scenario.valid-configs]]

- GIVEN explicit config files for extraction-radar, Tiger Style radar, external-analysis import, and radar correlation
- AND any artifact paths referenced by those configs point at the expected bounded artifact kind or supported captured input shape
- WHEN the operator runs `changebot config lint --kind <kind> --input <config.json>` for each supported kind
- THEN Changebot MUST deserialize and validate the config using the corresponding runtime bounds and policy validation
- AND it MUST read only the explicit artifact paths named by the selected config to validate path existence, size bounds, and artifact kind/schema compatibility
- AND it MUST return a bounded JSON report containing the command, kind, input path, status, diagnostic count, and structured diagnostic array
- AND it MUST NOT run scanners, Tiger Style, external analysis tools, reasoning backends, radar correlation, provider calls, or repository mutations

#### Scenario: Artifact kind mismatch fails closed [r[hermes-orchestration.radar-config-lint.scenario.artifact-kind-mismatch]]

- GIVEN a syntactically valid radar pipeline config whose explicit artifact path points at the wrong handoff kind, an unsupported schema, a missing file, or an import report that references invalid normalized artifacts
- WHEN the operator runs `changebot config lint --kind <kind> --input <config.json> --output <report.json>`
- THEN Changebot MUST fail closed through a bounded typed validation error before running any pipeline stage
- AND it MUST persist a bounded JSON report with `status=error`, `diagnostic_count`, and at least one diagnostic containing stable `code`, `field`, `artifact_role`, optional `path`, and human `message` fields
- AND the diagnostic MUST identify the mismatched config field or artifact role without requiring operators to parse human prose
- AND the command MUST NOT infer replacement paths from ambient state or mutate any source, state, or provider artifact other than the explicit report output path
