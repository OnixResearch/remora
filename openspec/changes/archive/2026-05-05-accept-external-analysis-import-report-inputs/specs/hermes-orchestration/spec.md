## MODIFIED Requirements

### Requirement: External analysis adapter orchestration [r[hermes-orchestration.external-analysis-adapter-orchestration]]

Changebot MUST expose scheduler-friendly shell/CLI orchestration for importing configured external analysis tool artifacts under explicit input and state paths, producing bounded reports without stdout scraping or ambient checkout discovery.

#### Scenario: Radar correlation accepts import report handoff [r[hermes-orchestration.external-analysis-adapter-orchestration.scenario.radar-accepts-import-report-handoff]]

- GIVEN an operator has run `changebot external-analysis` and has an `external-analysis-report.json` summary whose bounded input lists normalized `changebot.external-analysis.v1` artifact paths
- WHEN the operator configures `radar-correlate` `external_analysis` with the summary report path
- THEN Changebot MUST resolve the listed normalized artifact paths and validate those artifacts before correlation
- AND direct normalized external-analysis artifact paths MUST continue to work
- AND malformed summaries, missing referenced artifacts, oversized referenced artifacts, or unsupported referenced artifact schemas MUST fail closed without granting mutation, publication, or gate authority
