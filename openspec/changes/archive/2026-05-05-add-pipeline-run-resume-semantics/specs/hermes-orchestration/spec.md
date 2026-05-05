## MODIFIED Requirements

### Requirement: Manifest-driven pipeline execution [r[pipeline-run-manifest]]

Changebot MUST provide a manifest-driven pipeline runner that executes supported radar/external-analysis stages from an explicit pipeline manifest after linting each stage immediately before execution, and MUST support explicit resume behavior that skips already completed stages without re-executing them.

#### Scenario: Explicit resume skips completed stages [r[pipeline-run-manifest.scenario.resume-skip-completed]]

- GIVEN a valid `changebot.nickel-pipeline.v1` manifest whose deterministic stage report artifacts already exist for one or more stages
- WHEN an operator runs `changebot pipeline run --resume --manifest <manifest> --output <report>`
- THEN Changebot MUST validate the manifest and lint each stage before either skipping or executing that stage
- AND MUST skip any stage whose expected report artifact already exists as a file
- AND MUST record each skipped stage with `status: "skipped"`, the expected report path, and a bounded aggregate skipped-stage count.

#### Scenario: Resume remains explicit [r[pipeline-run-manifest.scenario.resume-explicit]]

- GIVEN a valid manifest whose deterministic stage report artifacts already exist
- WHEN an operator runs `changebot pipeline run --manifest <manifest> --output <report>` without `--resume`
- THEN Changebot MUST preserve normal execution semantics and MUST NOT skip stages solely because prior report artifacts exist.
