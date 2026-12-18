## ADDED Requirements

### Requirement: External Analysis Adapter Registry [r[external-analysis-adapter-registry]]
The system MUST support a bounded registry of external analysis adapter wrappers that normalize explicit tool artifacts into Changebot external-analysis reports without coupling core workflows to tool runtimes.

#### Scenario: Adapter declares capabilities and provenance [r[external-analysis-adapter-registry.scenario.capability-provenance]]
- GIVEN an external analysis adapter is configured
- WHEN Changebot wraps or imports its artifact
- THEN the resulting report MUST include bounded tool kind, version, invocation identity, capabilities, source artifact references, and no-mutation evidence

#### Scenario: Unsupported adapter output fails closed [r[external-analysis-adapter-registry.scenario.unsupported-output]]
- GIVEN an adapter output is missing, malformed, stale, oversized, or has unsupported capabilities
- WHEN Changebot validates the artifact
- THEN it MUST reject the artifact with stable diagnostics before correlation, review, or dashboard use

#### Scenario: External evidence remains advisory [r[external-analysis-adapter-registry.scenario.advisory-only]]
- GIVEN external analysis evidence correlates with extraction or review findings
- WHEN Changebot summarizes dashboards
- THEN it MUST label the evidence as advisory/report-only unless an explicit future policy changes gate authority
