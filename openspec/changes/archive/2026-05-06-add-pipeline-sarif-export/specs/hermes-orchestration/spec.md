## ADDED Requirements

### Requirement: Pipeline SARIF Diagnostic Export [r[pipeline-sarif-export]]

The system MUST provide a read-only pipeline SARIF export command that derives SARIF 2.1.0 output from authoritative Changebot diagnostic JSON receipts.

#### Scenario: Export SARIF from a config lint receipt [r[pipeline-sarif-export.scenario.config-lint]]
- GIVEN a `config lint` JSON report containing structured diagnostics
- WHEN an operator runs `changebot pipeline sarif --input <config-lint-report.json> --output <report.sarif>`
- THEN the command MUST write a SARIF 2.1.0 log containing one SARIF result per diagnostic and rule IDs derived from diagnostic codes

#### Scenario: Export SARIF from a pipeline lint receipt [r[pipeline-sarif-export.scenario.pipeline-lint]]
- GIVEN a `pipeline lint` JSON report containing aggregate or stage diagnostics
- WHEN an operator runs `changebot pipeline sarif --input <pipeline-lint-report.json>`
- THEN the command MUST emit SARIF derived only from the report diagnostics without running stages or re-linting configs

#### Scenario: Export SARIF from a pipeline run receipt [r[pipeline-sarif-export.scenario.pipeline-run]]
- GIVEN a `pipeline run` JSON report containing failed-stage diagnostics
- WHEN an operator runs `changebot pipeline sarif --input <pipeline-run-report.json>`
- THEN the command MUST emit bounded SARIF results for those diagnostics while preserving the run receipt as the source of truth

#### Scenario: Unsupported receipt fails closed [r[pipeline-sarif-export.scenario.unsupported]]
- GIVEN a JSON file that is not a supported Changebot diagnostic receipt
- WHEN an operator runs `changebot pipeline sarif --input <file.json>`
- THEN the command MUST fail closed and MUST NOT synthesize SARIF diagnostics from unsupported shapes
