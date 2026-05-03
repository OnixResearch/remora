## ADDED Requirements

### Requirement: CLI prepared ChangeRequest publication [r[dependency-updates.cli-publish-prepared-change-request]]

The system MUST provide a bounded CLI workflow for publishing prepared ChangeRequest drafts from guarded execution reports.

#### Scenario: Dry-run validates prepared publication evidence [r[dependency-updates.cli-publish-prepared-change-request.scenario.dry-run]]

- GIVEN an operator config with explicit Forgejo/Gitea publication enabled and a successful guarded execution report containing prepared ChangeRequest draft evidence
- WHEN the operator runs `changebot publish --execution-report <json> --config <json> --dry-run`
- THEN Changebot validates the publication policy and guarded execution evidence
- AND it emits a structured dry-run publication report without resolving provider token values or calling the provider

#### Scenario: Execute publishes through configured provider [r[dependency-updates.cli-publish-prepared-change-request.scenario.execute]]

- GIVEN explicit Forgejo/Gitea publication config, runtime token environment, and successful guarded execution evidence
- WHEN the operator runs `changebot publish --execution-report <json> --config <json> --execute`
- THEN Changebot MUST publish prepared drafts through the configured provider adapter
- AND the JSON report MUST include neutral ChangeRequest results linked to execution evidence

#### Scenario: Disabled publication blocks provider calls [r[dependency-updates.cli-publish-prepared-change-request.scenario.disabled-blocks]]

- GIVEN publication is disabled or lacks explicit provider configuration
- WHEN the operator runs `changebot publish --execute`
- THEN Changebot MUST fail before resolving tokens or calling a provider adapter
