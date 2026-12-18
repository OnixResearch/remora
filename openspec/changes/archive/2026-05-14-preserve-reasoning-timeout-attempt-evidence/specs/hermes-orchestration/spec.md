## MODIFIED Requirements

### Requirement: Hermes Calls as Validated Effects [r[hermes-orchestration.validated-effects]]

The shell MUST validate and execute persisted Hermes reasoning effects through bounded reasoning CLI configuration while preserving serialized request/report compatibility and rejecting unsupported concrete CLI profiles before provider token lookup, provider calls, or reasoning process execution. When a configured primary or fallback reasoning attempt is invoked and then times out, exits nonzero, or fails response validation, Changebot MUST persist bounded attempt evidence before failing closed.

#### Scenario: Timeout attempt evidence is preserved [r[hermes-orchestration.validated-effects.timeout-attempt-evidence]]

- GIVEN a scheduled review run has extracted at least one bounded reasoning request
- AND the configured reasoning backend process is invoked
- WHEN the backend times out before producing an accepted typed response
- THEN Changebot MUST write a reasoning report artifact that records the attempted role, profile, CLI, provider, model, status, and stable failure code
- AND the schedule item and root schedule report MUST reference that evidence instead of reporting an empty `reasoning_attempts` array
- AND the run MUST still fail closed without publishing comments or mutating repository state

#### Scenario: Fallback timeout counts are projected [r[hermes-orchestration.validated-effects.fallback-timeout-counts]]

- GIVEN a primary reasoning attempt fails and a configured fallback profile is invoked
- WHEN the fallback attempt times out, exits nonzero, or fails validation
- THEN Changebot MUST mark the fallback attempt with `role = "fallback"` and the configured fallback profile name
- AND rollup/status/dashboard artifacts MUST increment reasoning attempt and fallback attempt counts while keeping accepted fallback counts at zero

#### Scenario: Token-free fake reasoner covers failure evidence [r[hermes-orchestration.validated-effects.fake-timeout-coverage]]

- GIVEN a test or Nix smoke config uses a local fake reasoner that deterministically times out or exits nonzero
- WHEN `review-schedule --execute --reasoning-execute` runs against that fixture
- THEN verification MUST assert the emitted failed-attempt report shape without requiring real GitHub, Codex, Qwen, or other provider credentials
