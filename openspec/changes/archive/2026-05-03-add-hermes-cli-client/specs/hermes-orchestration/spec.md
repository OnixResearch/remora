## MODIFIED Requirements

### Requirement: Hermes Calls as Validated Effects [r[hermes-orchestration.validated-effects]]
Hermes interactions MUST be represented as shell-executed effects with bounded context, explicit purpose, and validated response schemas for dependency updates, code review, CI failure triage, and patch suggestions. The shell MUST provide an explicit Hermes CLI execution path that invokes Hermes only outside `changebot-core`, bounds command attempts/time/output, parses typed JSON responses, and validates the response variant against the request purpose before exposing it to downstream automation.

#### Scenario: Release note synthesis [r[hermes-orchestration.validated-effects.scenario.release-note-synthesis]]
- GIVEN a dependency update plan with bounded release note context
- WHEN the core emits a Hermes release-note synthesis effect
- THEN the shell calls Hermes with an explicit schema
- AND the response is rejected unless it satisfies the release-note synthesis schema and configured bounds

#### Scenario: Diff review synthesis [r[hermes-orchestration.validated-effects.scenario.diff-review-synthesis]]
- GIVEN a change-request diff within configured file, hunk, and line limits
- WHEN the core requests Hermes-assisted review
- THEN the shell calls Hermes with an explicit review schema
- AND only validated findings can become review comments, summaries, or patch-series observations

#### Scenario: Failing-check repair [r[hermes-orchestration.validated-effects.scenario.failing-check-repair]]
- GIVEN bounded failing check logs and a retry budget
- WHEN policy allows Hermes repair attempts
- THEN the shell requests a repair explanation or patch suggestion
- AND the result is rejected when it exceeds retry, patch, or log bounds

#### Scenario: Hermes CLI request execution [r[hermes-orchestration.validated-effects.scenario.cli-request-execution]]
- GIVEN a serialized `HermesRequest` with purpose, context bound, response schema, and attempt limit
- WHEN an operator invokes the Hermes execution command in dry-run mode
- THEN Changebot validates the request and reports that no Hermes process was launched
- WHEN the operator invokes the command in execute mode
- THEN Changebot invokes the configured Hermes CLI with a bounded one-shot prompt
- AND Changebot rejects missing commands, non-zero exits, oversized stdout/stderr, malformed JSON, or a response variant that does not match the request purpose
- AND Changebot returns only a bounded raw response plus the validated typed response summary
