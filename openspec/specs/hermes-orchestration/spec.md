# hermes-orchestration Specification

## Purpose
TBD - created by archiving change define-hermes-changebot-architecture. Update Purpose after archive.
## Requirements
### Requirement: CLI-Service First Integration [r[hermes-orchestration.cli-service-first]]

`changebot` SHALL expose CLI/service commands that can run without a Hermes plugin. Hermes cron and external schedulers SHALL be able to invoke those commands directly.

#### Scenario: Cron invokes scan [r[hermes-orchestration.cli-service-first.scenario.cron-scan]]

- GIVEN a configured repository set and schedule
- WHEN Hermes cron invokes `changebot scan` or an equivalent command
- THEN the command produces a bounded report of planned, applied, skipped, and escalated updates
- AND it does not require an installed Hermes plugin

### Requirement: Hermes Skill Policy [r[hermes-orchestration.skill-policy]]

The system MUST support a Hermes skill or project policy artifact that describes operator preferences, grouping rules, review tone, verification commands, and escalation criteria.

#### Scenario: Skill guides human-facing review [r[hermes-orchestration.skill-policy.scenario.review-guidance]]

- GIVEN the shell asks Hermes to draft a change-request description
- WHEN a changebot operator skill is loaded
- THEN the prompt includes update policy, verification expectations, and review tone
- AND the generated description is validated before publication

### Requirement: Hermes Calls as Validated Effects [r[hermes-orchestration.validated-effects]]
Hermes interactions MUST be represented as shell-executed effects with bounded inputs, typed request/response schemas, and fail-closed validation before results influence planning; the shell MUST be configurable through explicit operator reasoning CLI defaults that select bounded command templates, while command-line overrides MUST take precedence for one-off runs. Scheduled review repositories MUST be able to provide a complete per-repository reasoning override that replaces the top-level default only for that repository's scheduled items. The shell MUST support both Hermes-compatible and Clankers-compatible one-shot profiles without embedding unbounded shell snippets or bypassing typed JSON validation, and effectful external reasoning execution MUST be exposed through neutral shell/client interfaces that are not named for a single CLI provider while preserving the existing core request/response compatibility contracts.

#### Scenario: Configured Clankers reasoning for scheduled runs [r[hermes-orchestration.validated-effects.configured-clankers]]
- GIVEN an exported operator config with reasoning CLI profile `clankers` and binary `./clankers`
- WHEN a scheduled review run executes saved model reasoning effects without explicit CLI override flags
- THEN Changebot MUST use the configured Clankers-compatible command template and still validate request bounds and typed JSON responses before accepting the result

#### Scenario: Command-line override precedence [r[hermes-orchestration.validated-effects.cli-override]]
- GIVEN operator config defaults select one supported reasoning CLI profile
- WHEN an operator passes explicit reasoning CLI flags for a run
- THEN the explicit flags MUST override the config defaults for that run without mutating the saved operator config

#### Scenario: Repository-specific override selects Clankers [r[hermes-orchestration.validated-effects.repository-override]]
- GIVEN a top-level reasoning config using Hermes
- AND a scheduled repository config with a complete reasoning override using Clankers and `./clankers`
- WHEN `review-schedule` prepares that repository's review item
- THEN the item MUST use the Clankers command template and binary for its reasoning stage
- AND other scheduled repositories without overrides MUST continue to inherit the top-level Hermes config

#### Scenario: Invalid repository override fails before side effects [r[hermes-orchestration.validated-effects.invalid-repository-override]]
- GIVEN a scheduled repository config with an unsupported reasoning CLI profile
- WHEN operator config is validated
- THEN validation MUST fail before provider token lookup, provider calls, or reasoning process execution

#### Scenario: Neutral shell seam selects provider profile [r[hermes-orchestration.validated-effects.neutral-shell-seam]]
- GIVEN a configured reasoning CLI profile for Hermes or Clankers
- WHEN the shell builds and executes a reasoning request
- THEN the implementation uses neutral `Reasoning*` shell/client/config/runner abstractions instead of provider-specific `Hermes*` shell abstractions
- AND the selected command template still determines the provider-specific argv shape
- AND existing serialized request/report compatibility is preserved

### Requirement: Nickel Operator Policy [r[hermes-orchestration.nickel-policy]]

The system MUST support repo-local Nickel policy for external operator configuration while preserving Rust validation for core invariants and untrusted Hermes outputs.

#### Scenario: Nickel exports runtime policy [r[hermes-orchestration.nickel-policy.scenario.export-runtime-policy]]

- GIVEN a repo-local Nickel policy file with bounds, grouping, forge capabilities, verification gates, and review tone
- WHEN the operator exports it to JSON
- THEN the CLI validates the exported policy before using it for planning
- AND invalid or overbroad policy fails closed before any shell effect is executed

#### Scenario: Core invariants remain Rust-owned [r[hermes-orchestration.nickel-policy.scenario.core-validation]]

- GIVEN Hermes responses, planning invariants, and forge capability checks
- WHEN external policy is loaded from Nickel-exported JSON
- THEN core validation still occurs in Rust before publication or effect execution
- AND Nickel does not become a dependency of the deterministic `changebot-core` hot path

### Requirement: Plugin Deferred Until UX Gap [r[hermes-orchestration.plugin-deferred]]

A Hermes plugin MUST remain optional until CLI + cron + skill workflows reveal a concrete first-class UX or tool integration gap.

#### Scenario: Plugin not required for first implementation [r[hermes-orchestration.plugin-deferred.scenario.not-required-initially]]

- GIVEN the first implementation milestone
- WHEN scheduling, planning, applying, and reporting are implemented
- THEN they are available through CLI/service commands
- AND plugin installation is not required

#### Scenario: Plugin justified by concrete gap [r[hermes-orchestration.plugin-deferred.scenario.justified-later]]

- GIVEN operators need dashboard panels, native Hermes commands, webhook registration, or custom tools not practical through the CLI
- WHEN the gap is documented with user workflows
- THEN a plugin design can be proposed without moving core business logic into the plugin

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
