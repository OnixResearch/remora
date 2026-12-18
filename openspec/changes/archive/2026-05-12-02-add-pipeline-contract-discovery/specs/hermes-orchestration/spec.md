## ADDED Requirements

### Requirement: Pipeline contract discovery receipt [r[hermes-orchestration.pipeline-contract-discovery]]

Changebot MUST provide a read-only pipeline contract discovery receipt that points operators and dashboards to the Nickel-authored pipeline manifest contract without creating a parallel contract format.

#### Scenario: Discovery emits bounded metadata [r[hermes-orchestration.pipeline-contract-discovery.scenario.bounded-metadata]]

- GIVEN an operator or dashboard invokes the pipeline contract discovery command
- WHEN Changebot emits the discovery receipt
- THEN the receipt MUST include the command name, status, pipeline manifest schema version, Nickel template path, Nickel export command, contract-authority owner, contract-authority mode, and prohibited parallel export formats
- AND it MUST NOT include provider credentials, raw pipeline artifacts, generated stage reports, or an alternate JSON Schema contract

#### Scenario: Discovery matches Nickel manifest [r[hermes-orchestration.pipeline-contract-discovery.scenario.matches-nickel]]

- GIVEN the default Nickel pipeline template exports a manifest
- WHEN the pipeline contract discovery check runs
- THEN the CLI discovery receipt MUST match the exported manifest's schema version and contract-authority fields
- AND drift between the CLI receipt and Nickel manifest MUST fail a deterministic script or Nix check

#### Scenario: Discovery is read-only [r[hermes-orchestration.pipeline-contract-discovery.scenario.read-only]]

- GIVEN a discovery command invocation
- WHEN the command runs
- THEN it MUST NOT execute pipeline stages, read generated stage artifacts, invoke scanners, mutate repositories, contact providers, or require credentials
