## Phase 1: Runtime DTO and validation

- [x] [serial] Add a bounded pipeline contract-authority DTO and validation helper for owner, mode, and prohibited parallel formats.
- [x] [depends:runtime-dto] Wire validation into `pipeline lint` and `pipeline run` manifest validation before stage processing.

## Phase 2: Tests and evidence

- [x] [parallel] Add positive tests for a Nickel-exported manifest that includes valid `contract_authority`.
- [x] [parallel] Add negative tests for missing/invalid owner, mode, and JSON Schema prohibition fields.
- [x] [depends:tests] Run focused pipeline tests plus `scripts/check-nickel-pipeline-configs.sh`, workspace check, OpenSpec validation, and diff checks.
