## ADDED Requirements

### Requirement: Publish Prepared ChangeRequest [r[dependency-updates.publish-prepared-change-request]]

The shell MUST publish prepared ChangeRequest drafts to a concrete forge only after guarded isolated execution has produced verified commit evidence, bounded changed-file evidence, and required check evidence for the draft.

#### Scenario: Prepared draft can be published [r[dependency-updates.publish-prepared-change-request.scenario.publish-after-evidence]]

- GIVEN an isolated execution report with a prepared commit id, branch name, changed-file summary, check results, and ChangeRequest draft evidence
- WHEN explicit provider publication is enabled
- THEN the shell may pass the neutral draft to the configured forge adapter
- AND the publication report links the neutral ChangeRequest result back to the execution evidence

#### Scenario: Missing evidence blocks publication [r[dependency-updates.publish-prepared-change-request.scenario.missing-evidence-blocks]]

- GIVEN a ChangeRequest draft without prepared commit evidence or required check evidence
- WHEN the operator requests provider publication
- THEN the shell returns a structured blocked-publication error
- AND no provider adapter call is made
