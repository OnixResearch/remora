## ADDED Requirements

### Requirement: Pipeline receipt summary [r[pipeline-summarize-receipts]]

Changebot MUST provide a read-only pipeline receipt summary command that derives compact operator-facing summaries from bounded `pipeline run` JSON receipts without re-running pipeline stages.

#### Scenario: Text summary for a successful run [r[pipeline-summarize-receipts.scenario.text-success]]

- GIVEN a bounded `PipelineRunReport` JSON receipt with status `ok`
- WHEN an operator runs `changebot pipeline summarize --input <report.json> --format text`
- THEN Changebot MUST print a compact text summary containing the run status, manifest path, stage count, skipped-stage count, diagnostic count, and one bounded line per stage
- AND Changebot MUST exit successfully without reading stage report artifacts or invoking pipeline execution.

#### Scenario: JSON summary for automation [r[pipeline-summarize-receipts.scenario.json-output]]

- GIVEN a bounded `PipelineRunReport` JSON receipt
- WHEN an operator runs `changebot pipeline summarize --input <report.json> --format json --output <summary.json>`
- THEN Changebot MUST write a bounded `pipeline summarize` JSON summary DTO to the explicit output path
- AND stdout MUST contain the same JSON summary when no output-only mode is requested.

#### Scenario: Failed run summary gates nonzero [r[pipeline-summarize-receipts.scenario.failed-run-nonzero]]

- GIVEN a bounded `PipelineRunReport` JSON receipt whose status is not `ok`
- WHEN an operator runs `changebot pipeline summarize --input <report.json>`
- THEN Changebot MUST emit the bounded summary before returning a nonzero error
- AND the summary MUST preserve aggregate status and failing stage status without embedding unbounded diagnostics.

## MODIFIED Requirements

### Requirement: Manifest-driven pipeline execution [r[pipeline-run-manifest]]

Changebot MUST provide a manifest-driven pipeline runner that executes supported radar/external-analysis stages from an explicit pipeline manifest after linting each stage immediately before execution, MUST support explicit resume behavior that skips already completed stages only when their deterministic report artifacts validate as fresh evidence for the current stage config, and MUST support read-only operator summaries of emitted run receipts.

#### Scenario: Summarize emitted run receipt [r[pipeline-run-manifest.scenario.summarize-receipt]]

- GIVEN `pipeline run` has emitted an authoritative JSON run receipt
- WHEN an operator runs `changebot pipeline summarize --input <report.json>`
- THEN Changebot MUST derive the summary solely from that JSON receipt
- AND MUST NOT alter pipeline execution, lint, resume, JUnit export, or stage artifact semantics.
