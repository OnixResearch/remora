## MODIFIED Requirements

### Requirement: Hermes Calls as Validated Effects [r[hermes-orchestration.validated-effects]]
Hermes interactions MUST be represented as shell-executed effects with bounded context, explicit purpose, and validated response schemas for dependency updates, code review, CI failure triage, and patch suggestions. The shell MUST provide an explicit reasoning CLI execution path that invokes configured one-shot command templates only outside `changebot-core`, bounds command attempts/time/output, supports Hermes-compatible and Clankers-compatible profiles, parses typed JSON responses, and validates the response variant against the request purpose before exposing it to downstream automation

#### Scenario: Clankers one-shot reasoning command [r[hermes-orchestration.validated-effects.scenario.clankers-one-shot]]
- GIVEN an operator selects the Clankers reasoning CLI profile and binary `./clankers`
- WHEN Changebot executes an `AskHermes` effect
- THEN the shell MUST invoke Clankers with a one-shot print-mode prompt and no ambient tool execution
- AND stdout MUST still be parsed as typed JSON matching the request purpose before it can affect planning or publication
- AND unsupported CLI profile values MUST fail closed before spawning a process
