## ADDED Requirements

### Requirement: Conversational reasoning effects [r[hermes-orchestration.conversational-reasoning-effects]]

Changebot MUST execute any reasoning used for interactive review chat, finishing-touch proposals, issue planning, walkthrough generation, or learned-preference suggestions through bounded neutral `Reasoning*` shell effects with explicit purpose, schema, context limits, and fail-closed response validation.

#### Scenario: Interaction reply reasoning is schema validated [r[hermes-orchestration.conversational-reasoning-effects.scenario.reply-schema]]

- GIVEN an interactive review event requires a natural-language reply
- WHEN Changebot invokes a reasoning backend
- THEN the request MUST include a purpose-specific schema for reply body, cited source ids, confidence, and optional follow-up actions
- AND malformed, oversized, uncited, or unsupported action responses MUST be rejected before provider publication

#### Scenario: Finishing-touch reasoning cannot authorize apply [r[hermes-orchestration.conversational-reasoning-effects.scenario.no-apply-authority]]

- GIVEN a reasoning backend proposes a patch, unit test, docstring, simplification, or conflict resolution
- WHEN the shell validates the response
- THEN the accepted response MAY become a bounded proposal artifact
- AND it MUST NOT directly authorize workspace mutation, provider publication, comment resolution, approval, or merge

### Requirement: Product surfaces remain thin shells [r[hermes-orchestration.product-surfaces]]

Changebot MAY expose IDE, chat, webhook, service, or plugin product surfaces, but each surface MUST be a thin shell around the same bounded CLI/service commands, core DTO validation, provider adapters, reasoning effects, and artifact writers used by non-interactive workflows.

#### Scenario: IDE review uses same review engine [r[hermes-orchestration.product-surfaces.scenario.ide-review]]

- GIVEN an IDE extension or local editor integration requests a review of a workspace diff
- WHEN Changebot processes the request
- THEN the surface MUST lower the diff into the same bounded `CodeReviewInput` or local review input shape used by CLI review
- AND it MUST write or return bounded review artifacts without requiring provider credentials or forge publication

#### Scenario: Chat surface creates explicit interaction events [r[hermes-orchestration.product-surfaces.scenario.chat-events]]

- GIVEN a Slack, chat, or Hermes plugin surface receives a user command for a configured repository/change request
- WHEN Changebot accepts the command
- THEN it MUST lower the command into the same neutral review interaction event model used by provider comments
- AND the surface MUST NOT bypass authorization, bounds, reasoning validation, or publication gates

#### Scenario: Hosted service does not own core policy [r[hermes-orchestration.product-surfaces.scenario.hosted-service-boundary]]

- GIVEN a future hosted service wraps Changebot
- WHEN it schedules reviews, stores state, or receives webhooks
- THEN it MUST still persist bounded artifacts and pass validated DTOs into core/shell workflows
- AND hosted-service-specific storage, queueing, billing, or UI state MUST NOT become required by `changebot-core`

### Requirement: Knowledge artifact orchestration [r[hermes-orchestration.knowledge-artifact-orchestration]]

Changebot MUST provide scheduler- and review-friendly commands for linting, importing, proposing, and summarizing knowledge artifacts without relying on ambient global memory or unbounded chat transcripts.

#### Scenario: Knowledge lint is read-only [r[hermes-orchestration.knowledge-artifact-orchestration.scenario.lint-read-only]]

- GIVEN an operator supplies repository or organization knowledge artifact paths
- WHEN `changebot knowledge lint` or equivalent validation runs
- THEN it MUST validate schema version, scope, selectors, provenance, freshness, size bounds, and unsupported instruction forms
- AND it MUST NOT mutate memory, skills, repositories, provider settings, or knowledge files unless an explicit apply command is introduced later

#### Scenario: Learning suggestion is report-only [r[hermes-orchestration.knowledge-artifact-orchestration.scenario.learning-report-only]]

- GIVEN interaction processing identifies a possible durable preference
- WHEN post-run review or interaction reporting completes
- THEN Changebot MAY write a bounded learning suggestion artifact
- AND applying that suggestion MUST require an explicit reviewed update to a repo/org knowledge artifact

### Requirement: Analyzer catalog orchestration [r[hermes-orchestration.analyzer-catalog-orchestration]]

Changebot MUST expose read-only config lint and report-first execution/import commands for analyzer catalog entries so broad linter/security integration remains auditable and bounded.

#### Scenario: Analyzer config lint avoids tool execution [r[hermes-orchestration.analyzer-catalog-orchestration.scenario.config-lint]]

- GIVEN an analyzer catalog config with one or more tool descriptors
- WHEN config lint runs
- THEN Changebot MUST validate descriptor shape, bounds, command templates, output schemas, severity mappings, and declared mutation capability
- AND it MUST NOT execute analyzers, inspect repositories, invoke reasoning, or contact providers

#### Scenario: Analyzer run writes fixed artifacts [r[hermes-orchestration.analyzer-catalog-orchestration.scenario.fixed-artifacts]]

- GIVEN an analyzer catalog config, explicit repository root, and explicit state directory
- WHEN analyzer execution is enabled for supported tools
- THEN Changebot MUST execute only configured bounded command templates and write fixed input, raw-reference, normalized findings, report, and dashboard artifacts
- AND downstream review workflows MUST consume only validated normalized artifacts rather than raw analyzer stdout or provider payloads

### Requirement: Issue workflow orchestration [r[hermes-orchestration.issue-workflow-orchestration]]

Changebot MUST expose scheduler-friendly commands for issue draft generation, issue enrichment, issue planning, and optional guarded provider publication with fixed bounded artifacts.

#### Scenario: Issue workflow dry-run is token-free [r[hermes-orchestration.issue-workflow-orchestration.scenario.dry-run-token-free]]

- GIVEN explicit finding/review/analyzer inputs and issue policy
- WHEN issue workflow runs in dry-run mode
- THEN Changebot MUST write issue draft, enrichment, or plan artifacts without reading provider tokens or performing provider mutation calls

#### Scenario: Issue publication is guarded [r[hermes-orchestration.issue-workflow-orchestration.scenario.publication-guarded]]

- GIVEN an issue draft artifact and provider issue publication config
- WHEN execute publication is requested
- THEN Changebot MUST validate draft freshness, repository identity, provider issue capability, duplicate policy, credentials, and bounds before any provider call
- AND it MUST write bounded publication success or failure evidence
