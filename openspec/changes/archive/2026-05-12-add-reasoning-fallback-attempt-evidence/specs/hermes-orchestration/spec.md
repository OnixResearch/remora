## MODIFIED Requirements

### Requirement: Bounded reasoning fallback profiles [r[hermes-orchestration.reasoning-fallback-profiles]]

Changebot MUST support bounded operator-configured reasoning fallback profiles while preserving deterministic request validation, bounded command execution, fail-closed output validation, and operator-visible attempt/result evidence for primary and fallback reasoning routes.

#### Scenario: Primary model remains explicit [r[hermes-orchestration.reasoning-fallback-profiles.scenario.primary-explicit]]

- GIVEN an operator config declares a primary reasoning CLI, provider, and model
- WHEN Changebot builds a reasoning command
- THEN it MUST attempt that primary config before any configured fallback
- AND it MUST preserve the same bounded typed-response validation for primary and fallback outputs

#### Scenario: Qwen Aspen2 fallback is isolated [r[hermes-orchestration.reasoning-fallback-profiles.scenario.qwen-isolated]]

- GIVEN `reasoning.fallbacks` includes `qwen36-local`
- WHEN the primary reasoning command fails and Changebot attempts the fallback
- THEN it MUST invoke Clankers with model `user.Qwen3.6-35B-A3B`
- AND it MUST use an isolated HOME so existing Codex or Anthropic credentials are not implicitly reused
- AND it MUST fail closed for unknown fallback profile names

#### Scenario: Nickel configs declare default and fallback [r[hermes-orchestration.reasoning-fallback-profiles.scenario.nickel-configs]]

- GIVEN the default or live review-schedule Nickel configs are exported
- WHEN the exported JSON is inspected or linted
- THEN the primary reasoning model MUST be `openai-codex/gpt-5.5-codex`
- AND the configured fallback list MUST include `qwen36-local`.

#### Scenario: Schedule artifacts expose selected reasoning config [r[hermes-orchestration.reasoning-fallback-profiles.scenario.schedule-artifact-selection]]

- GIVEN `review-schedule` plans or executes a scheduled review item
- WHEN it writes the schedule report and per-item schedule artifact
- THEN each run entry MUST include the selected reasoning CLI, model, provider, and fallback profile list so operators can audit primary and fallback routing without parsing source config.

#### Scenario: Reasoning reports record primary and fallback attempts [r[hermes-orchestration.reasoning-fallback-profiles.scenario.attempt-evidence]]

- GIVEN reasoning execution has a primary route and zero or more configured fallback profiles
- WHEN Changebot writes the reasoning execution report for dry-run or execute mode
- THEN the report MUST include a bounded ordered attempt list with each attempt role (`primary` or `fallback`), profile identifier when applicable, CLI, provider, model, status, and stable failure code when an attempt fails
- AND the report MUST identify the accepted attempt when a typed response is accepted
- AND the report MUST NOT include prompts, provider credentials, raw provider payloads, unbounded stdout, or unbounded stderr in attempt evidence

#### Scenario: Fallback success is auditable from schedule artifacts [r[hermes-orchestration.reasoning-fallback-profiles.scenario.schedule-fallback-result]]

- GIVEN `review-schedule` executes a scheduled review item whose primary reasoning attempt fails and a fallback attempt succeeds
- WHEN it writes the schedule report, rollup/dashboard inputs, and per-run artifacts
- THEN the schedule-visible run evidence MUST distinguish configured fallbacks from attempted fallbacks
- AND it MUST include the accepted reasoning route and bounded attempt status counts or references so cron dashboards can report fallback usage without parsing logs

#### Scenario: All fallback attempts fail closed with evidence [r[hermes-orchestration.reasoning-fallback-profiles.scenario.all-fallbacks-fail]]

- GIVEN a primary reasoning attempt fails and every configured fallback attempt also fails or returns an invalid typed response
- WHEN Changebot records the failed review item
- THEN it MUST fail the reasoning stage without publishing comments or mutating repositories
- AND it MUST write bounded attempt evidence with stable failure codes for the primary and fallback attempts
- AND schedule summary/status commands MUST preserve the item failure without requiring operators to inspect raw logs
