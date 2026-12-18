## Implementation

- [x] Add SARIF export requirement/spec coverage for config/pipeline diagnostic receipts.
- [x] Implement `pipeline sarif --input <report.json> [--output <report.sarif>]` with bounded SARIF DTOs and fail-closed report detection.
- [x] Add tests for config-lint, pipeline-lint, and pipeline-run diagnostic SARIF output.
- [x] Update docs and Nickel pipeline dogfood to emit/assert SARIF output.
- [x] Run focused and full verification, archive the OpenSpec change, update the Changebot workflow skill reference, commit, push, and verify clean state.
