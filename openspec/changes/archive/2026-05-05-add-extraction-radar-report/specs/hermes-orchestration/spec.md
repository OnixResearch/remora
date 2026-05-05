## ADDED Requirements

### Requirement: Extraction radar reasoning [r[hermes-orchestration.extraction-radar-reasoning]]

Changebot MUST support optional validated neutral-reasoning classification for bounded extraction-radar candidates while preserving deterministic filtering/ranking before any reasoning call and fail-closed response validation after the call.

#### Scenario: Reasoning request is bounded [r[hermes-orchestration.extraction-radar-reasoning.bounded-request]]

- GIVEN extraction radar has ranked candidates and policy enables reasoning for at most a configured candidate limit
- WHEN Changebot prepares reasoning requests
- THEN each request MUST include only bounded candidate metadata, workspace-relative paths, selected-text digests or bounded snippets, ranking evidence, and explicit classification schema
- AND it MUST NOT include provider credentials, raw scanner payloads, unbounded source files, or absolute private paths

#### Scenario: Classification schema is validated [r[hermes-orchestration.extraction-radar-reasoning.validated-response]]

- GIVEN a reasoning backend returns a candidate classification
- WHEN the shell validates the response
- THEN it MUST accept only known classifications such as `extract_shared_library`, `extract_test_fixture`, `create_pattern_doc`, `keep_separate`, or `needs_human_review`
- AND it MUST require bounded rationale, shared-invariant notes, divergence-risk notes, and confidence before the classification influences the extraction report

#### Scenario: Reasoning is optional and report-only [r[hermes-orchestration.extraction-radar-reasoning.optional-report-only]]

- GIVEN reasoning is disabled or the configured reasoning backend is unavailable
- WHEN extraction radar runs
- THEN Changebot MUST still be able to write deterministic non-reasoned candidate/report/dashboard artifacts
- AND if reasoning was requested but failed validation, the report MUST record a structured reasoning diagnostic without mutating repositories or publishing forge comments

#### Scenario: Reasoning artifacts are fixed [r[hermes-orchestration.extraction-radar-reasoning.artifacts]]

- GIVEN extraction radar prepares or executes reasoning requests
- WHEN the run writes artifacts
- THEN Changebot MUST persist `extraction-reasoning-requests.json` and, when applicable, `extraction-reasoning-report.json` under the explicit state directory
- AND the final extraction report and dashboard MUST reference those source artifact paths rather than requiring stdout scraping
