## ADDED Requirements

### Requirement: Dogfood review gate [r[hermes-orchestration.dogfood-review-gate]]
Changebot MUST provide a deterministic dogfood review gate that surfaces high-risk reasoning, shell execution, artifact freshness, and operator UX findings before new automation slices are accepted.

#### Scenario: Known audit debt is explicit and bounded [r[hermes-orchestration.dogfood-review-gate.scenario.bounded-known-debt]]
- GIVEN the repository contains known dogfood review findings from prior manual audit
- WHEN the dogfood review gate runs
- THEN the report MUST list those findings by stable rule identifier
- AND the gate MUST fail when any rule exceeds its tracked maximum count

#### Scenario: Operator CLI UX is checked as a process [r[hermes-orchestration.dogfood-review-gate.scenario.process-cli-ux]]
- GIVEN the Changebot binary is available from the build environment
- WHEN dogfood review runs CLI UX checks
- THEN top-level help, version, nested help, and unknown option behavior MUST be checked through the executable boundary instead of only private helper calls
