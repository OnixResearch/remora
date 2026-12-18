## ADDED Requirements

### Requirement: Aspen Patch dry-run command [r[aspen-patch-dry-run-command]]

Changebot MUST provide a token-free operator command that validates native Aspen Patch publication input and records the generated Patch request without mutating an Aspen forge.

#### Scenario: Valid Aspen mapping records request [r[aspen-patch-dry-run-command.scenario.valid-mapping]]

- GIVEN an Aspen repository, draft ChangeRequest, and explicit Git SHA-1 to Aspen BLAKE3 mapping evidence for the same repository
- WHEN the operator runs the Aspen Patch dry-run command
- THEN Changebot writes bounded request and result artifacts with a draft Aspen Patch handle
- AND no credential value or provider mutation is required

#### Scenario: Invalid mapping fails closed [r[aspen-patch-dry-run-command.scenario.invalid-mapping]]

- GIVEN an Aspen Patch dry-run input whose mapping source does not match the Git SHA-1 publication evidence
- WHEN the operator runs the Aspen Patch dry-run command
- THEN Changebot rejects the input before recording a successful Patch request
