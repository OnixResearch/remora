## MODIFIED Requirements

### Requirement: External analysis adapter orchestration [r[hermes-orchestration.external-analysis-adapter-orchestration]]

Changebot MUST expose scheduler-friendly shell/CLI orchestration for importing configured external analysis tool artifacts under explicit input and state paths, producing bounded reports without stdout scraping or ambient checkout discovery.

#### Scenario: Captured Vericoder trajectory wrapper [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.captured-vericoder-wrapper]]

- GIVEN an operator has an explicit captured Vericoder trajectory record with schema `vericoder.trajectory-record.v1`
- AND the operator supplies bounded Changebot correlation metadata including repository id and trajectory digest
- WHEN the operator runs the Vericoder wrapper helper
- THEN Changebot MUST write a validated `changebot.external-analysis.v1` artifact containing Vericoder provenance, source artifact refs, proof trajectory/oracle observation evidence, and no-mutation evidence
- AND the helper MUST NOT invoke Vericoder, inspect ambient repository state, mutate repositories, publish forge comments, create branches, mark gates passed, or require credentials
- AND malformed records, unsupported schemas, missing required span/proof fields, oversized inputs, or invalid generated artifacts MUST fail closed before downstream import or correlation
