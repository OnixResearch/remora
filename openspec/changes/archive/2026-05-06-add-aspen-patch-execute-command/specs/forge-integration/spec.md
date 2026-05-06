## ADDED Requirements

### Requirement: Aspen Patch execute command

Changebot MUST provide an explicit execute command for native Aspen Patch publication that validates the same Aspen mapping evidence as dry-run mode, invokes an operator-supplied local publisher command, and records bounded request/result artifacts only after the publisher returns a valid Aspen Patch response.

#### Scenario: Command publisher creates patch

- GIVEN an Aspen repository, draft ChangeRequest, explicit Git SHA-1 to Aspen BLAKE3 mapping evidence, and an operator-supplied publisher command
- WHEN the operator runs the Aspen Patch execute command
- THEN Changebot MUST send the validated Aspen Patch creation request as JSON to the command stdin
- AND it MUST parse bounded JSON stdout into a neutral ChangeRequest result containing the Aspen patch id and handle
- AND it MUST write request and result artifacts for operator evidence

#### Scenario: Publisher failure fails closed

- GIVEN the publisher command exits non-zero, times out, emits malformed JSON, or emits oversized output
- WHEN the operator runs the Aspen Patch execute command
- THEN Changebot MUST fail closed without recording a successful Patch result
- AND it MUST return a bounded diagnostic naming the command failure field
