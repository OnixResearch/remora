## ADDED Requirements

### Requirement: Dashboard contract discovery [r[hermes-orchestration.dashboard-contract-discovery]]

Changebot MUST expose a bounded discovery surface for dashboard-facing artifact contracts that are not already covered by review-product, pipeline, or operator config manifests, and the external contract authority for that surface MUST be Nickel-only.

#### Scenario: Dashboard contracts are discoverable [r[hermes-orchestration.dashboard-contract-discovery.scenario.discovery-receipt]]

- GIVEN a checkout containing the dashboard contract Nickel manifest
- WHEN an operator runs `changebot dashboard contracts`
- THEN Changebot MUST emit a bounded JSON receipt naming the Nickel manifest path, Nickel export command, manifest field, dashboard contract count, and Nickel-only `contract_authority`
- AND the receipt MUST NOT expose or reference a JSON Schema contract export.

#### Scenario: Dashboard contract check rejects parallel schema exports [r[hermes-orchestration.dashboard-contract-discovery.scenario.no-parallel-json-schema]]

- GIVEN the repository contains dashboard-facing contract declarations
- WHEN the dashboard contract check runs
- THEN it MUST typecheck/export the Nickel dashboard manifest, compare the CLI discovery receipt against the manifest authority and count, and fail if dashboard JSON Schema contract files are present.
