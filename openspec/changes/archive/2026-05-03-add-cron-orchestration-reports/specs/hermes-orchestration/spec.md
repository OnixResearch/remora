## ADDED Requirements

### Requirement: Persisted orchestration stage reports [r[hermes-orchestration.persisted-stage-reports]]

Changebot MUST provide a scheduler-friendly CLI orchestration command that writes bounded JSON artifacts for each completed stage under an explicit operator-provided state directory.

#### Scenario: Cron dry-run persists plan and apply artifacts [r[hermes-orchestration.persisted-stage-reports.scenario.cron-dry-run]]

- GIVEN an explicit plan input JSON file, operator config JSON file, repository root, and state directory
- WHEN Hermes cron invokes the orchestration command in dry-run mode
- THEN Changebot writes a plan artifact, an apply dry-run report artifact, and a final orchestration manifest artifact
- AND the manifest lists the generated artifact paths without requiring stdout scraping from intermediate commands

#### Scenario: Optional publish stage preserves guarded evidence gates [r[hermes-orchestration.persisted-stage-reports.scenario.publish-gates]]

- GIVEN orchestration is asked to publish after apply
- WHEN the apply stage did not produce a guarded execution report acceptable to the provider
- THEN Changebot MUST fail closed using the same publication validation rules as `changebot publish`
- AND it MUST NOT resolve provider tokens or call forge providers before those rules pass

#### Scenario: No ambient scheduler defaults [r[hermes-orchestration.persisted-stage-reports.scenario.no-ambient-defaults]]

- GIVEN a cron invocation omits the state directory or required input paths
- WHEN the orchestration command starts
- THEN Changebot MUST reject the invocation before running mutable stages
- AND it MUST NOT infer repository remotes, provider tokens, or output locations from ambient environment state
