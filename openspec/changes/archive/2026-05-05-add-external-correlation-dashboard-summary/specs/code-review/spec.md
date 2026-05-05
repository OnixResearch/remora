## MODIFIED Requirements

### Requirement: Radar correlation [r[code-review.radar-correlation]]

Radar correlation MUST join extraction radar candidates with Tiger Style quality findings into bounded, operator-safe reports for extraction prioritization without mutating source repositories or depending on ambient scanner state.

#### Scenario: Fixed report artifacts are operator-safe [r[code-review.radar-correlation.scenario.fixed-artifacts]]

- GIVEN radar correlation completes with zero or more accepted overlaps and optional external-analysis correlations
- WHEN the run writes outputs
- THEN Changebot MUST write `radar-correlation-input.json`, `radar-correlation-overlaps.json`, `radar-correlation-report.json`, and `radar-correlation-dashboard.json` under the explicit state directory
- AND those artifacts MUST include schema versions, source artifact paths, candidate counts, correlated candidate counts, unmatched finding counts, top candidate ids, and bounded counts by lint, group, severity, repository, reason code, external tool kind, and external match reason
- AND they MUST NOT include provider tokens, raw provider payloads, raw scanner payloads, raw stdout, raw stderr, unbounded source snippets, environment variables, ambient absolute paths, or secrets

### Requirement: Radar correlation dashboard [r[code-review.radar-correlation-dashboard]]

Radar correlation MUST emit a compact dashboard artifact for cron and operator consumers that summarizes quality-weighted extraction priority and report-only external-analysis evidence without requiring dashboards to parse raw source radar artifacts or detailed correlation arrays.

#### Scenario: Dashboard summarizes joined radar evidence [r[code-review.radar-correlation-dashboard.scenario.summary]]

- GIVEN radar correlation writes a final report
- WHEN it writes `radar-correlation-dashboard.json`
- THEN the dashboard MUST include bounded totals for source artifacts, extraction candidates, Tiger Style findings, overlaps, correlated candidates, high-priority candidates, unmatched findings, diagnostics by reason code, and top candidate ids
- AND it MUST include bounded external-analysis observation count, external correlation count, external correlated candidate count, external top candidate ids, counts by external tool kind, and counts by external match reason
- AND it MUST remain bounded by configured dashboard item limits

#### Scenario: Dashboard remains safe without external evidence [r[code-review.radar-correlation-dashboard.scenario.no-external-evidence]]

- GIVEN radar correlation runs without configured external-analysis artifacts
- WHEN it writes `radar-correlation-dashboard.json`
- THEN external-analysis dashboard summary fields MUST be present as zero counts and empty bounded lists
- AND the dashboard MUST NOT infer ambient external tool state or execute external tools
