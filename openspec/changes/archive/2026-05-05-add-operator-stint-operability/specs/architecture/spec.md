## ADDED Requirements

### Requirement: Operator receipt boundary [r[architecture.operator-receipt-boundary]]

Changebot MUST model operator stint, resume, verification, side-effect, delegation, commit, push, and post-run review records as bounded data while keeping all filesystem, Git, forge, process, scheduler, and reasoning interactions in the shell.

#### Scenario: Core validates receipt shapes only [r[architecture.operator-receipt-boundary.scenario.core-validates-shapes]]

- GIVEN the shell has observed command output, Git status, OpenSpec state, forge responses, or delegated work summaries
- WHEN those observations are converted into operator receipts
- THEN `changebot-core` MUST validate only bounded receipt shapes, state transitions, reason codes, and required evidence fields
- AND it MUST NOT read files, invoke Git, inspect OpenSpec directories, call delegates, or contact forge/reasoning providers directly

#### Scenario: Shell links evidence before success [r[architecture.operator-receipt-boundary.scenario.shell-links-evidence]]

- GIVEN a receipt claims a verification, commit, push, delegated side effect, or artifact write succeeded
- WHEN the shell serializes the final stint status
- THEN the receipt MUST cite concrete bounded evidence such as command status, artifact path, commit hash, ref name, pushed remote/ref, or parent-side verification result
- AND claims without required evidence MUST be reported as pending or failed rather than successful
