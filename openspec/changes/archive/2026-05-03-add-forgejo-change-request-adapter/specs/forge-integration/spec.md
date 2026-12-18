## ADDED Requirements

### Requirement: Forgejo ChangeRequest Adapter [r[forge-integration.forgejo-change-request-adapter]]

The shell MUST support a Forgejo/Gitea-compatible adapter that maps neutral `ChangeRequestDraft` values to provider API requests and maps provider responses back to neutral `ChangeRequestResult` values without exposing provider-specific names to `changebot-core`.

#### Scenario: Draft ChangeRequest maps to provider request [r[forge-integration.forgejo-change-request-adapter.scenario.maps-draft]]

- GIVEN a neutral draft ChangeRequest with title, body, prepared head branch, and configured base branch
- WHEN the Forgejo/Gitea adapter publishes it
- THEN the adapter sends a bounded provider request with the configured repository owner/name, base branch, head branch, title, body, and draft preference when supported
- AND the returned provider id and URL are exposed as a neutral `ChangeRequestResult`

#### Scenario: Provider terminology stays in shell [r[forge-integration.forgejo-change-request-adapter.scenario.provider-terms-contained]]

- GIVEN the provider API calls the published object a pull request
- WHEN adapter code parses the provider response
- THEN provider-specific field names remain inside `changebot-std` mapping code
- AND `changebot-core` continues to use neutral ChangeRequest terminology only

### Requirement: Provider Publication Safety [r[forge-integration.provider-publication-safety]]

The shell MUST fail closed before real forge publication unless an explicit provider adapter, repository identity, base/head branches, credentials, capability policy, and verified execution evidence are present.

#### Scenario: Explicit enablement is required [r[forge-integration.provider-publication-safety.scenario.explicit-enablement]]

- GIVEN a prepared ChangeRequest draft and no explicit Forgejo/Gitea publication configuration
- WHEN the operator requests non-dry-run publication
- THEN the CLI returns a structured policy error
- AND no provider HTTP request is attempted

#### Scenario: Secrets are redacted from evidence [r[forge-integration.provider-publication-safety.scenario.secret-redaction]]

- GIVEN a provider token is used for publication
- WHEN the adapter records request, response, or error evidence
- THEN authorization headers and token values are omitted or redacted
- AND bounded evidence still identifies provider kind, route, status, and neutral ChangeRequest result when available

#### Scenario: Provider errors are bounded [r[forge-integration.provider-publication-safety.scenario.bounded-provider-error]]

- GIVEN the provider returns a non-success status with a large response body
- WHEN publication fails
- THEN the shell records a bounded error excerpt and status code
- AND it does not retry indefinitely or publish a fallback artifact silently
