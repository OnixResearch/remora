## MODIFIED Requirements

### Requirement: Hermes Calls as Validated Effects [r[hermes-orchestration.validated-effects]]
Hermes interactions MUST be represented as shell-executed effects with bounded inputs, typed request/response schemas, and fail-closed validation before results influence planning; the shell MUST be configurable through explicit operator reasoning CLI defaults that select bounded command templates, while command-line overrides MUST take precedence for one-off runs. Scheduled review repositories MUST be able to provide a complete per-repository reasoning override that replaces the top-level default only for that repository's scheduled items. The shell MUST support both Hermes-compatible and Clankers-compatible one-shot profiles without embedding unbounded shell snippets or bypassing typed JSON validation, and effectful external reasoning execution MUST be exposed through neutral shell/client interfaces that are not named for a single CLI provider while preserving the existing core request/response compatibility contracts.

#### Scenario: Neutral shell seam selects provider profile [r[hermes-orchestration.validated-effects.neutral-shell-seam]]
- GIVEN a configured reasoning CLI profile for Hermes or Clankers
- WHEN the shell builds and executes a reasoning request
- THEN the implementation uses neutral `Reasoning*` shell/client/config/runner abstractions instead of provider-specific `Hermes*` shell abstractions
- AND the selected command template still determines the provider-specific argv shape
- AND existing serialized request/report compatibility is preserved
