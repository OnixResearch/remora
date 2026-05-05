## ADDED Requirements

### Requirement: Tiger Style quality reasoning [r[hermes-orchestration.tigerstyle-quality-reasoning]]

Changebot MUST treat any reasoning over Tiger Style quality findings as an optional shell-executed validated effect over bounded summaries, not as a replacement for deterministic finding validation, aggregation, or operator policy enforcement.

#### Scenario: Reasoning receives bounded quality summaries [r[hermes-orchestration.tigerstyle-quality-reasoning.scenario.bounded-input]]

- GIVEN Tiger Style quality radar has produced validated findings and summaries
- WHEN policy enables optional reasoning classification
- THEN the reasoning request MUST include only bounded finding metadata, aggregate counts, selected rationale fields, and explicit classification schema
- AND it MUST NOT include raw stdout, raw stderr, raw source files, credentials, environment variables, or unbounded snippets

#### Scenario: Malformed reasoning response fails closed [r[hermes-orchestration.tigerstyle-quality-reasoning.scenario.fail-closed-response]]

- GIVEN a reasoning backend returns a malformed, oversized, unsupported, or schema-invalid classification response
- WHEN the shell validates the response
- THEN Changebot MUST reject the response and preserve the deterministic Tiger Style report
- AND it MUST NOT publish comments, change gate status, apply fixes, or mutate source based on the invalid response

#### Scenario: Reasoning classification remains advisory [r[hermes-orchestration.tigerstyle-quality-reasoning.scenario.advisory-classification]]

- GIVEN deterministic Tiger Style findings have configured gate or alert thresholds
- WHEN optional reasoning classifies findings as remediation-priority, human-review-required, likely-false-positive, extraction-related, or keep-separate
- THEN the report MAY include the bounded validated classifications
- AND gate/fail status MUST still be derived from explicit operator policy and deterministic findings unless a later OpenSpec adds a stricter policy
