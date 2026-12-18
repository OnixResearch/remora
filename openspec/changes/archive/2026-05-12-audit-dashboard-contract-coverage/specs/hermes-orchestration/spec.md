## ADDED Requirements

### Requirement: Dashboard contract source coverage audit [r[hermes-orchestration.dashboard-contract-source-coverage]]

The system MUST provide an automated repo-wide source audit that fails when dashboard-facing artifact paths or schema-version literals are not covered by the Nickel dashboard contract manifest or an explicit non-dashboard exclusion.

#### Scenario: Dashboard contract literals are covered by Nickel

- GIVEN the repository contains Rust source literals for dashboard-facing artifact paths and schema versions
- WHEN the dashboard contract check runs
- THEN the check exports the Nickel dashboard contract manifest
- AND compares the manifest against the discovered dashboard-facing literals
- AND fails closed if a discovered dashboard-facing literal is not covered by Nickel
