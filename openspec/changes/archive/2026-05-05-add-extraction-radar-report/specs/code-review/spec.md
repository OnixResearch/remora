## ADDED Requirements

### Requirement: Extraction radar report [r[code-review.extraction-radar]]

Changebot MUST provide a bounded report-only extraction-radar workflow that detects, normalizes, filters, ranks, and reports duplicate or similar-code clusters across explicitly configured repositories without mutating source trees or publishing forge comments.

#### Scenario: Multi-repository clone clusters become candidates [r[code-review.extraction-radar.multi-repo-candidates]]

- GIVEN an operator config lists repositories below the extraction-radar repository bound
- AND a shell-side scanner adapter emits bounded clone clusters for those repositories
- WHEN extraction radar runs
- THEN Changebot MUST normalize each accepted cluster into core-owned extraction candidates with stable cluster id, repository references, workspace-relative file paths, bounded spans, language, similarity score, duplicated line/token counts, backend provenance, and selected-text digests
- AND it MUST reject or truncate clusters that exceed configured region, snippet, path, repository, or candidate bounds

#### Scenario: Generated and vendor code is excluded [r[code-review.extraction-radar.exclusions]]

- GIVEN scanner output contains generated, vendored, dependency-cache, target/build, snapshot, or explicitly excluded paths
- WHEN extraction radar lowers scanner output
- THEN Changebot MUST exclude those regions before ranking candidates
- AND the report MUST include bounded exclusion counts by machine-readable reason code without copying raw scanner payloads

#### Scenario: Candidates are ranked for extraction value [r[code-review.extraction-radar.ranking]]

- GIVEN normalized extraction candidates remain after filtering
- WHEN Changebot builds the extraction report
- THEN it MUST rank candidates deterministically using bounded evidence such as repository spread, duplicated size, similarity score, language, path role, churn hint when available, and plausible shared-boundary suitability
- AND ties MUST be resolved stably without depending on filesystem enumeration order

#### Scenario: Report artifacts are fixed and bounded [r[code-review.extraction-radar.artifacts]]

- GIVEN an extraction-radar run has accepted scanner observations
- WHEN the run completes
- THEN Changebot MUST write fixed artifacts for radar input, normalized candidates, final extraction report, and dashboard summary under the explicit state directory
- AND those artifacts MUST include schema versions and source artifact paths
- AND they MUST NOT include provider tokens, raw provider payloads, unbounded raw snippets, ambient absolute paths, or secrets

#### Scenario: No mutation during radar [r[code-review.extraction-radar.no-mutation]]

- GIVEN extraction radar scans one or more local repositories
- WHEN the run completes successfully or with a structured scanner/reasoning error
- THEN Changebot MUST NOT modify scanned repository source files, create branches, apply rewrites, or write helper/proof artifacts into scanned repositories
- AND tests MUST prove this no-mutation behavior with fixture repositories

#### Scenario: Vericoder radar concepts are imported safely [r[code-review.extraction-radar.vericoder-reference]]

- GIVEN implementation reuses ideas or code from `../vericoder-mvp`
- WHEN that code is adapted for Changebot
- THEN the reused surface MUST be limited to boundary-safe concepts such as normalized spans, selected-text digests, backend provenance, no-mutation planning evidence, and artifact validation
- AND Changebot core MUST keep owned models and MUST NOT depend on Vericoder runtime crates unless a later shared-crate OpenSpec proves the boundary

### Requirement: Extraction radar dashboard [r[code-review.extraction-radar-dashboard]]

Extraction radar MUST emit a compact dashboard artifact for cron and operator consumers that summarizes candidate and exclusion evidence without requiring dashboards to parse raw scanner output.

#### Scenario: Dashboard summarizes extraction candidates [r[code-review.extraction-radar-dashboard.summary]]

- GIVEN extraction radar writes a final report
- WHEN it writes `extraction-dashboard.json`
- THEN the dashboard MUST include candidate count, high-confidence extraction count, repository count, language counts, excluded cluster counts by reason, top candidate ids, and source artifact paths
- AND it MUST remain bounded by configured dashboard item limits

#### Scenario: Empty scan remains actionable [r[code-review.extraction-radar-dashboard.empty]]

- GIVEN scanner observations contain no accepted duplicate or similar-code clusters after filtering
- WHEN extraction radar writes report artifacts
- THEN the dashboard MUST record zero accepted candidates, exclusion counts when available, scanner backend provenance, and a non-alert healthy status
