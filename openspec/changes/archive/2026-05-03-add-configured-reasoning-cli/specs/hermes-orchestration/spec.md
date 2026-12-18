## MODIFIED Requirements

### Requirement: Hermes Calls as Validated Effects [r[hermes-orchestration.validated-effects]]
Hermes interactions MUST be represented as shell-executed effects with bounded inputs, typed request/response schemas, and fail-closed validation before results influence planning; the shell MUST be configurable through explicit operator reasoning CLI defaults that select bounded command templates, while command-line overrides MUST take precedence for one-off runs. The shell MUST support both Hermes-compatible and Clankers-compatible one-shot profiles without embedding unbounded shell snippets or bypassing typed JSON validation.

#### Scenario: Configured Clankers reasoning for scheduled runs [r[hermes-orchestration.validated-effects.configured-clankers]]
- GIVEN an exported operator config with reasoning CLI profile `clankers` and binary `./clankers`
- WHEN a scheduled review run executes saved model reasoning effects without explicit CLI override flags
- THEN Changebot MUST use the configured Clankers-compatible command template and still validate request bounds and typed JSON responses before accepting the result

#### Scenario: Command-line override precedence [r[hermes-orchestration.validated-effects.cli-override]]
- GIVEN operator config defaults select one supported reasoning CLI profile
- WHEN an operator passes explicit reasoning CLI flags for a run
- THEN the explicit flags MUST override the config defaults for that run without mutating the saved operator config
