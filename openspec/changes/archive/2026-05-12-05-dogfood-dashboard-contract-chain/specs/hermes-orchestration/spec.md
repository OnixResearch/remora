## ADDED Requirements

### Requirement: Dashboard contract chain dogfood [r[hermes-orchestration.dashboard-contract-chain-dogfood]]

Changebot MUST provide a token-free dogfood check that exercises the dashboard-facing contract chain across review-product and pipeline contract surfaces and emits bounded evidence for operator inspection.

#### Scenario: Dogfood joins review-product and pipeline contract evidence [r[hermes-orchestration.dashboard-contract-chain-dogfood.scenario.joins-evidence]]

- GIVEN the saved Changebot review-product dashboard discovery fixture and the default Nickel pipeline manifest
- WHEN the dashboard contract chain dogfood check runs
- THEN it SHOULD validate review-product template discovery, review-product summary health, dashboard discovery fixture expectations, pipeline Nickel contract authority, and pipeline manifest/runtime validation in one bounded flow
- AND it SHOULD write a receipt listing the checked artifact paths, schema versions, authority modes, and status counts

#### Scenario: Dogfood is credential-free and non-mutating [r[hermes-orchestration.dashboard-contract-chain-dogfood.scenario.credential-free]]

- GIVEN the dogfood check runs in a local dev shell or Nix check
- WHEN it executes the contract chain
- THEN it MUST NOT require provider credentials, contact live forge providers, mutate repositories, publish comments, or invoke unbounded reasoning
- AND all inputs MUST be explicit saved fixtures, Nickel templates, or generated local artifacts under an explicit output directory

#### Scenario: Chain drift fails with bounded diagnostics [r[hermes-orchestration.dashboard-contract-chain-dogfood.scenario.drift-fails]]

- GIVEN review-product or pipeline contract metadata drifts from the Nickel-authored authority
- WHEN the dogfood check compares the generated receipts and manifests
- THEN it MUST fail with a bounded diagnostic identifying the mismatched role, schema version, path, or authority field
- AND operators MUST NOT need to parse full artifact bodies to locate the failing contract surface
