## MODIFIED Requirements

### Requirement: Manifest-driven pipeline execution [r[pipeline-run-manifest]]

Changebot MUST provide a manifest-driven pipeline runner that executes supported radar/external-analysis stages from an explicit exported manifest and emits bounded operator receipts.

#### Scenario: JUnit export [r[pipeline-run-manifest.scenario.junit-export]]

- GIVEN a valid exported pipeline manifest
- WHEN an operator runs `changebot pipeline run --manifest <manifest> --junit-output <report.xml>`
- THEN Changebot MUST execute the normal manifest-run path and write a bounded JUnit XML testsuite derived from the same pipeline run report
- AND the JUnit testsuite MUST include one testcase per pipeline stage with skipped stages represented as skipped testcases and non-ok/non-skipped stages represented as failures
- AND the JSON stdout or `--output` report MUST remain the authoritative structured receipt

#### Scenario: JUnit export on bounded error report [r[pipeline-run-manifest.scenario.junit-error-export]]

- GIVEN a manifest run fails after Changebot has constructed a bounded pipeline run report
- WHEN `--junit-output <report.xml>` is present
- THEN Changebot MUST write a JUnit XML testsuite representing the failed report before returning the original nonzero error
