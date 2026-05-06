## ADDED Requirements

### Requirement: Shell risk dogfood rules [r[architecture.shell-risk-dogfood-rules]]
The shell-boundary implementation MUST be covered by deterministic dogfood review rules for risky process execution, unbounded output capture, predictable temporary files, credentialed plaintext HTTP, path/freshness assumptions, and large-module maintainability budgets.

#### Scenario: Risky shell patterns fail on regression [r[architecture.shell-risk-dogfood-rules.scenario.regression-fails]]
- GIVEN a risky pattern has an explicit known-debt maximum count
- WHEN a change adds another occurrence of that pattern
- THEN the dogfood review gate MUST fail before the new occurrence is accepted
- AND the report MUST identify the rule, severity, path, and line for review

#### Scenario: Remediation can lower baseline debt [r[architecture.shell-risk-dogfood-rules.scenario.remediation-lowers-baseline]]
- GIVEN a follow-up remediation removes a known risky pattern
- WHEN the dogfood review baseline is updated
- THEN the maximum count for the affected rule MUST decrease or the rule MUST be removed from known debt
