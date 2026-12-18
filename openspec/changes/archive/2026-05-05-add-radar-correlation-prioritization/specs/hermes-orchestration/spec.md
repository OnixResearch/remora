## ADDED Requirements

### Requirement: Radar correlation reasoning [r[hermes-orchestration.radar-correlation-reasoning]]

Changebot MUST treat any reasoning over radar-correlation results as an optional shell-executed validated effect over bounded summaries, not as a replacement for deterministic overlap computation, quality-weighted ranking, or operator policy enforcement.

#### Scenario: Reasoning receives bounded correlated summaries [r[hermes-orchestration.radar-correlation-reasoning.scenario.bounded-input]]

- GIVEN radar correlation has produced deterministic prioritized candidates and policy enables reasoning for at most a configured candidate limit
- WHEN Changebot prepares advisory reasoning requests
- THEN each request MUST include only bounded candidate metadata, repository/file/span summaries, score components, lint/group/severity counts, overlap reason codes, source artifact references, and an explicit classification schema
- AND it MUST NOT include raw source files, raw scanner payloads, raw stdout, raw stderr, credentials, environment variables, unbounded snippets, or ambient absolute paths

#### Scenario: Malformed reasoning response fails closed [r[hermes-orchestration.radar-correlation-reasoning.scenario.fail-closed-response]]

- GIVEN a reasoning backend returns a malformed, oversized, unsupported, or schema-invalid radar-correlation classification response
- WHEN the shell validates the response
- THEN Changebot MUST reject the response and preserve the deterministic radar-correlation report
- AND it MUST NOT publish comments, change gate status, apply fixes, mutate source, or alter deterministic ranking based on the invalid response

#### Scenario: Reasoning artifacts are fixed [r[hermes-orchestration.radar-correlation-reasoning.scenario.fixed-artifacts]]

- GIVEN radar correlation prepares or executes reasoning requests
- WHEN the run writes artifacts
- THEN Changebot MUST persist `radar-correlation-reasoning-requests.json` and, when applicable, `radar-correlation-reasoning-report.json` under the explicit state directory
- AND the final radar-correlation report and dashboard MUST reference those source artifact paths rather than requiring stdout scraping
