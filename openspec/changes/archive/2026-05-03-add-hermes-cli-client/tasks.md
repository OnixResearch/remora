## Phase 1: Spec and shell client

- [x] Add OpenSpec delta for concrete Hermes CLI execution.
- [x] Implement bounded `changebot-std` Hermes CLI client behind `HermesClient`.
- [x] Add deterministic tests for successful typed response validation and invalid/oversized outputs.

## Phase 2: CLI and docs

- [x] Add `changebot hermes --request <json> (--dry-run | --execute)` with explicit optional transport overrides.
- [x] Document Hermes request execution and fail-closed JSON response requirements.

## Phase 3: Verification

- [x] Run focused Hermes CLI tests and full workspace verification.
- [x] Archive the OpenSpec change after all tasks pass.
