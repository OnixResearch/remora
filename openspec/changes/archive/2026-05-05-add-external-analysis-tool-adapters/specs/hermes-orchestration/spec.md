## ADDED Requirements

### Requirement: External analysis adapter orchestration [r[hermes-orchestration.external-analysis-adapter-orchestration]]

Changebot MUST expose scheduler-friendly shell/CLI orchestration for importing configured external analysis tool artifacts under explicit input and state paths, producing bounded reports without stdout scraping or ambient checkout discovery.

#### Scenario: Import writes fixed artifacts [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.fixed-artifacts]]

- GIVEN an operator supplies an explicit external analysis config, one or more input artifact paths, and a state directory
- WHEN Changebot imports external analysis observations
- THEN it MUST write a fixed external-analysis import report artifact under the state directory
- AND the report MUST include accepted, rejected, truncated, unsupported, and diagnostic counts plus source artifact references
- AND the command MUST NOT infer tool paths, repository roots, credentials, or output locations from ambient environment state

#### Scenario: Vericoder fixture import is report-only [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.vericoder-fixture-report-only]]

- GIVEN an operator supplies a Vericoder-style fixture artifact containing bounded proof, trajectory, oracle, span, digest, and provenance evidence
- WHEN Changebot imports the artifact in dry-run or fixture mode
- THEN the command MUST validate and persist normalized report-only observations
- AND it MUST NOT invoke Vericoder, mutate repositories, publish forge comments, mark gates passed, or require credentials

#### Scenario: Optional tool execution preserves adapter bounds [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.optional-tool-execution]]

- GIVEN a later implementation enables explicit execution for a supported external analysis tool profile
- WHEN the operator requests execution
- THEN Changebot MUST execute only a bounded, configured command template for that profile
- AND it MUST accept only validated normalized artifacts from the tool output path before writing reports or passing observations to core workflows
- AND malformed, oversized, missing, or schema-invalid tool output MUST fail closed with a structured diagnostic artifact

### Requirement: External analysis correlation readiness [r[hermes-orchestration.external-analysis-correlation-readiness]]

Changebot MUST make external analysis observations available to deterministic radar/report correlation through stable artifact ids, normalized spans, selected-text digests, repository refs, and bounded reason codes.

#### Scenario: Correlation uses normalized evidence keys [r[hermes-orchestration.external-analysis-correlation-readiness.scenario.normalized-keys]]

- GIVEN extraction-radar candidates, Tiger Style findings, and external-analysis observations share repository refs, normalized paths/spans, selected-text digests, or source artifact ids
- WHEN Changebot computes report/dashboard correlation
- THEN it MUST join observations only through validated normalized keys and bounded evidence references
- AND it MUST NOT inspect raw source files, raw scanner payloads, or raw tool stdout during correlation

#### Scenario: External evidence remains advisory [r[hermes-orchestration.external-analysis-correlation-readiness.scenario.advisory-evidence]]

- GIVEN external analysis observations correlate with extraction or quality findings
- WHEN Changebot writes prioritized reports or optional reasoning requests
- THEN the report MAY include bounded external evidence summaries and source artifact references
- AND deterministic ranking, gate status, publication, or mutation behavior MUST remain governed by explicit Changebot policy unless a later OpenSpec changes that authority
