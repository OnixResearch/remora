## ADDED Requirements

### Requirement: Bounded reasoning fallback profiles [r[hermes-orchestration.reasoning-fallback-profiles]]

Changebot MUST support bounded operator-configured reasoning fallback profiles while preserving deterministic request validation, bounded command execution, and fail-closed output validation.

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
