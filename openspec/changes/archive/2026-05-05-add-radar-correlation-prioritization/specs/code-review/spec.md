## ADDED Requirements

### Requirement: Radar correlation prioritization [r[code-review.radar-correlation]]

Changebot MUST provide a bounded report-only radar-correlation workflow that consumes previously generated extraction-radar and Tiger Style quality-radar artifacts, correlates duplicate/similar-code candidates with repeated quality findings, and emits prioritized extraction evidence without mutating source repositories or publishing forge comments.

#### Scenario: Correlated quality findings raise extraction priority [r[code-review.radar-correlation.scenario.priority-evidence]]

- GIVEN extraction-radar artifacts contain accepted duplicate or similar-code candidates
- AND Tiger Style quality-radar artifacts contain bounded findings for the same configured repositories
- WHEN radar correlation runs
- THEN Changebot MUST compute bounded overlap evidence between extraction candidate regions and Tiger Style finding locations using repository reference, workspace-relative path, and line-span intersection
- AND the prioritized report MUST expose deterministic score components for extraction evidence, quality evidence, repeated lint/group/severity evidence, and final rank
- AND ties MUST be resolved stably without depending on filesystem enumeration order

#### Scenario: Missing or stale source artifacts are structured [r[code-review.radar-correlation.scenario.artifact-diagnostics]]

- GIVEN one or more configured extraction or Tiger Style source artifacts are missing, stale, malformed, unsupported, or over the configured artifact bound
- WHEN radar correlation validates inputs
- THEN Changebot MUST return or report structured machine-readable diagnostics for each rejected source artifact
- AND it MUST NOT silently re-run scanners, infer ambient repository state, or fall back to raw source analysis

#### Scenario: Fixed report artifacts are operator-safe [r[code-review.radar-correlation.scenario.fixed-artifacts]]

- GIVEN radar correlation completes with zero or more accepted overlaps
- WHEN the run writes outputs
- THEN Changebot MUST write `radar-correlation-input.json`, `radar-correlation-overlaps.json`, `radar-correlation-report.json`, and `radar-correlation-dashboard.json` under the explicit state directory
- AND those artifacts MUST include schema versions, source artifact paths, candidate counts, correlated candidate counts, unmatched finding counts, top candidate ids, and bounded counts by lint, group, severity, repository, and reason code
- AND they MUST NOT include provider tokens, raw provider payloads, raw scanner payloads, raw stdout, raw stderr, unbounded source snippets, environment variables, ambient absolute paths, or secrets

#### Scenario: Empty correlation remains useful [r[code-review.radar-correlation.scenario.empty-correlation]]

- GIVEN source radar artifacts are valid but no Tiger Style findings overlap extraction candidate regions
- WHEN radar correlation writes report artifacts
- THEN the dashboard MUST record zero correlated candidates, accepted source artifact counts, unmatched finding counts when available, and a non-alert status unless explicit policy thresholds say otherwise
- AND extraction radar and Tiger Style radar MUST remain independently useful without requiring correlation to run

### Requirement: Radar correlation dashboard [r[code-review.radar-correlation-dashboard]]

Radar correlation MUST emit a compact dashboard artifact for cron and operator consumers that summarizes quality-weighted extraction priority without requiring dashboards to parse raw source radar artifacts.

#### Scenario: Dashboard summarizes joined radar evidence [r[code-review.radar-correlation-dashboard.scenario.summary]]

- GIVEN radar correlation writes a final report
- WHEN it writes `radar-correlation-dashboard.json`
- THEN the dashboard MUST include bounded totals for source artifacts, extraction candidates, Tiger Style findings, overlaps, correlated candidates, high-priority candidates, unmatched findings, diagnostics by reason code, and top candidate ids
- AND it MUST remain bounded by configured dashboard item limits
