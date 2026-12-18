## ADDED Requirements

### Requirement: Service Cron Deployment Loop [r[service-cron-deployment-loop]]
The system MUST provide an operator-documented cron or service loop that runs scheduled Changebot workflows, writes stable status artifacts, and exposes alertable summaries without requiring log parsing.

#### Scenario: Cron loop uses stable artifacts [r[service-cron-deployment-loop.scenario.stable-artifacts]]
- GIVEN an operator configures a recurring Changebot schedule
- WHEN the cron or service loop runs
- THEN it MUST write schedule report, rollup, index, last-status, and failure sidecar artifacts under a configured state directory

#### Scenario: Alert command is machine-readable [r[service-cron-deployment-loop.scenario.alert-command]]
- GIVEN a prior schedule run produced status artifacts
- WHEN an operator invokes the documented status or summarize command with fail-on selectors
- THEN Changebot MUST return bounded JSON or text output and MUST use nonzero exit codes when selected alert conditions match

#### Scenario: Deployment example is dry-run safe [r[service-cron-deployment-loop.scenario.dry-run-safe-example]]
- GIVEN an operator copies the example deployment configuration
- WHEN it runs without provider credentials
- THEN Changebot MUST avoid provider mutations, avoid credential lookup, and still produce local status evidence or a stable pre-run failure artifact
