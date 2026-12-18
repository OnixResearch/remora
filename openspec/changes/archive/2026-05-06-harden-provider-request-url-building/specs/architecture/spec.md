## ADDED Requirements

### Requirement: Provider Request URL Construction [r[architecture.provider-request-url-construction]]

Provider adapters MUST construct credentialed HTTP request URLs through bounded shell-local helpers that validate API base URLs, reject invalid path segments, and percent-encode dynamic query values before request execution.

#### Scenario: Discovery query values cannot inject parameters [r[architecture.provider-request-url-construction.scenario.query-injection-blocked]]

- GIVEN a configured provider adapter lists open change requests for a branch name containing query metacharacters
- WHEN the shell builds the provider request URL
- THEN the branch name MUST be encoded as one query value
- AND it MUST NOT introduce additional provider query parameters

#### Scenario: Provider path segments remain fail-closed [r[architecture.provider-request-url-construction.scenario.path-segments-fail-closed]]

- GIVEN a provider owner, repository, change request id, commit id, or status identifier containing `/`, `?`, or `#`
- WHEN the shell validates the provider request inputs
- THEN Changebot MUST reject the request before token lookup or provider transport execution
