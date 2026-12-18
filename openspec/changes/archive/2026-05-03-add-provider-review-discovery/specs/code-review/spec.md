## MODIFIED Requirements

### Requirement: Scheduled Review Iteration [r[scheduled-review-iteration]]
The system MUST support scheduled review iteration over an explicit bounded queue of repositories and change requests, and MAY expand that queue from explicitly enabled provider open-change-request discovery while preserving scheduler-friendly CLI/service semantics.

#### Scenario: Explicit queue remains supported [r[scheduled-review-iteration.scenario.explicit-queue]]
- GIVEN a schedule config with explicit change request ids
- WHEN `review-schedule --execute` runs
- THEN the system MUST process those ids using bounded per-item review orchestration

#### Scenario: Discovery expands queue only when enabled [r[scheduled-review-iteration.scenario.discovery-enabled]]
- GIVEN a scheduled repository with open-change-request discovery enabled and bounded by a discovery limit
- WHEN `review-schedule --execute` runs
- THEN the system MUST fetch at most the configured limit of open change request ids for the configured base branch and add them to the bounded schedule queue

#### Scenario: Dry-run does not call providers [r[scheduled-review-iteration.scenario.discovery-dry-run-token-free]]
- GIVEN a scheduled repository with discovery enabled
- WHEN `review-schedule --dry-run` runs
- THEN the system MUST validate the discovery config and write planned artifacts without resolving provider tokens or calling provider APIs

#### Scenario: Duplicate discovered ids are deduplicated [r[scheduled-review-iteration.scenario.discovery-deduplicate]]
- GIVEN the same change request id appears explicitly and through discovery
- WHEN the schedule queue is built
- THEN the system MUST schedule that repository/change-request pair at most once for the invocation
