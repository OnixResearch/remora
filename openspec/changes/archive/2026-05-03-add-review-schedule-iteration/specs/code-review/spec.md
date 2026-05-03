## ADDED Requirements

### Requirement: Scheduled Review Iteration [r[code-review.scheduled-review-iteration]]

The system MUST provide a scheduler-friendly review iteration entrypoint that processes an explicit bounded operator-configured list of repositories and change requests without inferring ambient forge state.

#### Scenario: Dry-run validates configured review queue [r[code-review.scheduled-review-iteration.scenario.dry-run]]

- GIVEN scheduled review config with enabled repositories and change-request ids below configured bounds
- WHEN the operator runs review scheduling in dry-run mode
- THEN the system MUST write a top-level schedule report and per-item planned entries without resolving provider tokens or calling providers

#### Scenario: Lock prevents overlapping scheduled reviews [r[code-review.scheduled-review-iteration.scenario.lock]]

- GIVEN an existing scheduler lockfile in the explicit state directory
- WHEN another scheduled review run starts
- THEN the system MUST fail closed before processing configured entries

#### Scenario: Retention prunes old run directories [r[code-review.scheduled-review-iteration.scenario.retention]]

- GIVEN a configured retention count and old child run directories under the schedule runs directory
- WHEN a scheduled review run completes
- THEN the system MUST remove only excess oldest child run directories and MUST record removed paths in the schedule report
