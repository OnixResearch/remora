## MODIFIED Requirements

### Requirement: CLI prepared ChangeRequest publication [r[dependency-updates.cli-publish-prepared-change-request]]

The system MUST publish prepared change requests only through an explicit `changebot publish --execution-report <json> --config <json> (--dry-run | --execute)` workflow that consumes saved guarded apply reports. For providers whose change-request API requires a remote head branch, the publish workflow MUST validate pushed-ref evidence before token resolution or provider calls.

#### Scenario: Dry-run rejects missing remote branch evidence [r[cli-publish-workflow.scenario.missing-pushed-ref]]

- GIVEN a Forgejo or Gitea publication config and a guarded apply report with prepared draft and commit evidence but no pushed-ref evidence
- WHEN `changebot publish --dry-run` validates the report
- THEN publication fails before token resolution and before any provider call

#### Scenario: Dry-run accepts consistent pushed-ref evidence [r[cli-publish-workflow.scenario.pushed-ref-ready]]

- GIVEN a Forgejo or Gitea publication config whose head branch matches the prepared draft branch
- AND a guarded apply report whose prepared commit and draft include `refs/heads/<branch>` pushed-ref evidence for the prepared commit
- WHEN `changebot publish --dry-run` validates the report
- THEN publication readiness succeeds without resolving provider tokens or calling the provider
