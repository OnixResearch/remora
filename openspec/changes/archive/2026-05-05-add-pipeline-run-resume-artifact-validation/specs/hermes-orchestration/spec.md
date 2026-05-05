## MODIFIED Requirements

### Requirement: Manifest-driven pipeline execution [r[pipeline-run-manifest]]

Changebot MUST provide a manifest-driven pipeline runner that executes supported radar/external-analysis stages from an explicit pipeline manifest after linting each stage immediately before execution, and MUST support explicit resume behavior that skips already completed stages only when their deterministic report artifacts validate as fresh evidence for the current stage config.

#### Scenario: Explicit resume skips completed stages [r[pipeline-run-manifest.scenario.resume-skip-completed]]

- GIVEN a valid `changebot.nickel-pipeline.v1` manifest whose deterministic stage report artifacts already exist for one or more stages
- AND each existing report artifact parses as the expected stage report and is not older than that stage's config export
- WHEN an operator runs `changebot pipeline run --resume --manifest <manifest> --output <report>`
- THEN Changebot MUST validate the manifest and lint each stage before either skipping or executing that stage
- AND MUST skip any stage whose expected report artifact validates as fresh completed-stage evidence
- AND MUST record each skipped stage with `status: "skipped"`, the expected report path, and a bounded aggregate skipped-stage count.

#### Scenario: Resume re-executes stale or invalid completed evidence [r[pipeline-run-manifest.scenario.resume-invalid-evidence]]

- GIVEN a valid `changebot.nickel-pipeline.v1` manifest whose expected stage report file exists
- AND the report is malformed, has the wrong report shape, or is older than that stage's config export
- WHEN an operator runs `changebot pipeline run --resume --manifest <manifest> --output <report>`
- THEN Changebot MUST NOT skip that stage solely because the file exists
- AND MUST execute the stage normally after that stage's lint passes.
