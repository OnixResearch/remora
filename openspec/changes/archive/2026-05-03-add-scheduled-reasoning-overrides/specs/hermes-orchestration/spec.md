## MODIFIED Requirements

### Requirement: Configured Reasoning CLI Defaults [r[reasoning-cli.configured-defaults]]

The system MUST allow exported operator config to select bounded reasoning CLI defaults for cron and scheduled orchestration runs, and scheduled review repositories MUST be able to provide a complete per-repository reasoning override that replaces the top-level default only for that repository's scheduled items.

#### Scenario: Repository-specific override selects Clankers [r[reasoning-cli.configured-defaults.scenario.repository-override]]

- GIVEN a top-level reasoning config using Hermes
- AND a scheduled repository config with a complete reasoning override using Clankers and `./clankers`
- WHEN `review-schedule` prepares that repository's review item
- THEN the item MUST use the Clankers command template and binary for its reasoning stage
- AND other scheduled repositories without overrides MUST continue to inherit the top-level Hermes config

#### Scenario: Invalid repository override fails before side effects [r[reasoning-cli.configured-defaults.scenario.invalid-repository-override]]

- GIVEN a scheduled repository config with an unsupported reasoning CLI profile
- WHEN operator config is validated
- THEN validation MUST fail before provider token lookup, provider calls, or reasoning process execution
