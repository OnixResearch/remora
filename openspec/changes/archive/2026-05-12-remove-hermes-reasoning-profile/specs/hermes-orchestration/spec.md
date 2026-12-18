## MODIFIED Requirements

### Requirement: Hermes Calls as Validated Effects [r[hermes-orchestration.validated-effects]]

The shell MUST validate and execute persisted Hermes reasoning effects through bounded reasoning CLI configuration while preserving serialized request/report compatibility and rejecting unsupported concrete CLI profiles before provider token lookup, provider calls, or reasoning process execution.

#### Scenario: Configured Clankers reasoning for scheduled runs [r[hermes-orchestration.validated-effects.configured-clankers]]
- GIVEN an exported operator config with reasoning CLI profile `clankers` and binary `./clankers`
- WHEN a scheduled review run executes saved model reasoning effects without explicit CLI override flags
- THEN Changebot MUST use the configured Clankers-compatible command template and still validate request bounds and typed JSON responses before accepting the result

#### Scenario: Command-line override precedence [r[hermes-orchestration.validated-effects.cli-override]]
- GIVEN operator config defaults select the supported Clankers reasoning CLI profile
- WHEN an operator passes explicit reasoning CLI flags for a run
- THEN the explicit flags MUST override the config defaults for that run without mutating the saved operator config
- AND the CLI profile override MUST still be `clankers`

#### Scenario: Repository-specific override selects alternate Clankers binary [r[hermes-orchestration.validated-effects.repository-override]]
- GIVEN a top-level reasoning config using Clankers
- AND a scheduled repository config with a complete reasoning override using the Clankers CLI profile and an explicit binary
- WHEN `review-schedule` prepares that repository's review item
- THEN the item MUST use the override command template and binary for its reasoning stage
- AND other scheduled repositories without overrides MUST continue to inherit the top-level Clankers config

#### Scenario: Invalid repository override fails before side effects [r[hermes-orchestration.validated-effects.invalid-repository-override]]
- GIVEN a scheduled repository config with an unsupported reasoning CLI profile
- WHEN operator config is validated
- THEN validation MUST fail before provider token lookup, provider calls, or reasoning process execution

#### Scenario: Neutral shell seam selects Clankers profile [r[hermes-orchestration.validated-effects.neutral-shell-seam]]
- GIVEN a configured Clankers reasoning CLI profile
- WHEN the shell builds and executes a reasoning request
- THEN the implementation uses neutral `Reasoning*` shell/client/config/runner abstractions instead of provider-specific `Hermes*` shell abstractions
- AND the selected command template still determines the Clankers argv shape
- AND existing serialized request/report compatibility is preserved
