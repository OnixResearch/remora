## ADDED Requirements

### Requirement: Explicit pushed ref evidence for guarded execution [r[dependency-updates.explicit-pushed-ref-evidence]]

Changebot MUST support opt-in pushed Git ref evidence for guarded dependency update execution reports without inferring ambient remotes.

#### Scenario: Explicit remote push succeeds [r[dependency-updates.explicit-pushed-ref-evidence.scenario.success]]

- GIVEN a successful isolated `apply --execute` run with prepared ChangeRequest draft evidence and an explicit push remote
- WHEN Changebot prepares the Git commit
- THEN it MUST push `HEAD` to `refs/heads/<draft-branch>` on the explicit remote
- AND the execution report MUST include bounded pushed-ref evidence linking the branch, ref, and commit id

#### Scenario: No push remains local only [r[dependency-updates.explicit-pushed-ref-evidence.scenario.no-ambient-default]]

- GIVEN no explicit push remote is configured
- WHEN Changebot runs guarded execution
- THEN it MUST NOT infer or call any remote
- AND the execution report MUST distinguish local commit evidence from pushed-ref evidence

#### Scenario: Push failure fails closed [r[dependency-updates.explicit-pushed-ref-evidence.scenario.failure]]

- GIVEN an explicit push remote that rejects or cannot receive the branch
- WHEN Changebot attempts the push
- THEN it MUST fail the guarded execution before provider publication
- AND cleanup MUST still run when cleanup-on-completion is enabled
