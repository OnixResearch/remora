## MODIFIED Requirements

### Requirement: Persisted orchestration stage reports [r[hermes-orchestration.persisted-stage-reports]]

Changebot MUST provide a scheduler-friendly CLI orchestration command that writes bounded JSON artifacts for each completed stage under an explicit operator-provided state directory, including Hermes request and response artifacts when a generated plan contains Hermes reasoning effects.

#### Scenario: Cron dry-run persists plan and apply artifacts [r[hermes-orchestration.persisted-stage-reports.scenario.cron-dry-run]]

- GIVEN an explicit plan input JSON file, operator config JSON file, repository root, and state directory
- WHEN Hermes cron invokes the orchestration command in dry-run mode
- THEN Changebot writes a plan artifact, an apply dry-run report artifact, and a final orchestration manifest artifact
- AND the manifest lists the generated artifact paths without requiring stdout scraping from intermediate commands

#### Scenario: Hermes request artifacts are fixed and bounded [r[hermes-orchestration.persisted-stage-reports.scenario.hermes-request-artifacts]]

- GIVEN a generated plan contains one or more `AskHermes` effects
- WHEN orchestration writes stage artifacts
- THEN Changebot MUST persist a fixed `hermes-requests.json` artifact containing only bounded serialized Hermes requests
- AND the final orchestration manifest MUST list the artifact path without requiring stdout scraping

#### Scenario: Optional Hermes reasoning stage preserves explicit side-effect gates [r[hermes-orchestration.persisted-stage-reports.scenario.hermes-stage-gates]]

- GIVEN orchestration is asked to run a Hermes stage
- WHEN `--hermes-dry-run` is supplied
- THEN Changebot MUST validate every extracted request and persist a `hermes-report.json` artifact without invoking Hermes
- WHEN `--hermes-execute` is supplied
- THEN Changebot MUST invoke the bounded Hermes shell client for each extracted request and persist only validated typed responses
- AND Changebot MUST reject invocations that request both Hermes modes
