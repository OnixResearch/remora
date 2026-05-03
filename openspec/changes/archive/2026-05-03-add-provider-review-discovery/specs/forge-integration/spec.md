## ADDED Requirements

### Requirement: Provider Open Change Request Discovery [r[provider-open-change-request-discovery]]
Provider adapters MUST support optional bounded discovery of open change request ids for scheduled review without exposing provider-specific API details to the deterministic core.

#### Scenario: GitHub open pull request discovery [r[provider-open-change-request-discovery.scenario.github]]
- GIVEN a GitHub scheduled repository with an explicit base branch and discovery limit
- WHEN discovery executes
- THEN the shell adapter MUST request one bounded page of open pull requests for that base branch and parse only bounded neutral change request ids

#### Scenario: Forgejo or Gitea open pull request discovery [r[provider-open-change-request-discovery.scenario.forgejo-gitea]]
- GIVEN a Forgejo or Gitea scheduled repository with an explicit base branch and discovery limit
- WHEN discovery executes
- THEN the shell adapter MUST request one bounded page of open pull requests for that base branch and parse only bounded neutral change request ids

#### Scenario: Oversized provider discovery response fails closed [r[provider-open-change-request-discovery.scenario.oversized]]
- GIVEN a provider returns more ids than the configured discovery limit or operator queue bound
- WHEN the response is parsed
- THEN the adapter MUST fail closed before schedule expansion
