## ADDED Requirements

### Requirement: Tiger Style quality radar [r[code-review.tigerstyle-quality-radar]]

Changebot MUST support a report-only Tiger Style quality radar workflow that analyzes explicitly configured repositories or fixture inputs, normalizes Tiger Style findings into bounded forge-neutral reports, and writes operator-safe artifacts without mutating source files or publishing comments in the first slice.

#### Scenario: Report-only radar writes artifacts [r[code-review.tigerstyle-quality-radar.scenario.report-artifacts]]

- GIVEN an explicit repository root, output directory, rollout profile, and Tiger Style input backend
- WHEN the operator runs Tiger Style quality radar
- THEN Changebot MUST write bounded `tigerstyle-radar-input.json`, `tigerstyle-findings.json`, `tigerstyle-report.json`, and `tigerstyle-dashboard.json` artifacts
- AND the report MUST include stable counts by lint, group, severity, crate, file, fixability, run status, and rollout profile
- AND the dashboard MUST NOT include raw stdout, raw stderr, provider payloads, environment variables, credentials, or unbounded source snippets

#### Scenario: No source mutation [r[code-review.tigerstyle-quality-radar.scenario.no-mutation]]

- GIVEN a repository with Tiger Style findings
- WHEN quality radar runs in its first report-only mode
- THEN Changebot MUST NOT apply cargo fixes, edit source files, create suppressions, publish forge comments, or mutate repository state
- AND all writes MUST be limited to the explicit output/state directory

#### Scenario: Rollout profile is explicit [r[code-review.tigerstyle-quality-radar.scenario.rollout-profile]]

- GIVEN an operator selects `smoke`, `boundary-first`, `inventory-only`, or `hard-gate` policy
- WHEN findings are summarized
- THEN the report MUST record the selected profile and threshold policy
- AND any alert/gate status MUST be derived from explicit configured thresholds rather than implicit tool defaults
- AND unsupported profile names MUST fail closed before tool execution when they affect command scope or gating behavior

#### Scenario: Finding normalization is bounded [r[code-review.tigerstyle-quality-radar.scenario.finding-normalization]]

- GIVEN Tiger Style NDJSON rows with lint, group, severity, file, line, column, message, suggestion, applicability, principle, and crate metadata
- WHEN the shell adapter lowers rows into Changebot observations
- THEN every accepted row MUST have workspace-relative bounded paths, bounded text fields, stable severity/fixability values, and bounded optional suggestion text
- AND rows with malformed JSON, unsupported versions, impossible locations, or over-limit fields MUST be rejected or reported as structured adapter failures

#### Scenario: Future extraction join uses quality evidence [r[code-review.tigerstyle-quality-radar.scenario.extraction-join-seam]]

- GIVEN extraction radar and Tiger Style quality radar have both produced bounded dashboard artifacts for configured repositories
- WHEN a future join workflow ranks extraction candidates
- THEN it MAY use repeated Tiger Style findings on duplicated code as ranking evidence
- AND this quality radar workflow MUST remain useful without requiring extraction radar to run
