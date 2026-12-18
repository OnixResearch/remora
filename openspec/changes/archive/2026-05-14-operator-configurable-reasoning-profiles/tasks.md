## Phase 1: Config model

- [x] [serial] Add Nickel/Rust DTO support for named reasoning profiles and optional primary `profile` selection.
- [x] [serial] Resolve primary/fallback profile names before reasoning execution while preserving existing inline config behavior.

## Phase 2: Operator configs

- [x] [parallel] Declare the Qwen profile in checked-in Nickel operator configs and refresh exported JSON.
- [x] [parallel] Keep legacy `qwen36-local` fallback compatibility with explicit validation errors for unknown names.

## Phase 3: Deterministic verification

- [x] [serial] Add token-free fake profile tests/smokes for accepted and failed reasoning artifact projection.
- [x] [serial] Run config lint, Rust verification, OpenSpec validation, and diff checks.
