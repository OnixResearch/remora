## Phase 1: Artifact contract and DTOs

- [x] [serial] Add bounded reasoning attempt/result DTOs in the shell/report layer and preserve existing configured-route fields.
- [x] [depends:attempt-dtos] Emit ordered primary/fallback attempt evidence from dry-run and execute reasoning flows, including accepted-attempt selection and stable failure codes.

## Phase 2: Schedule projection

- [x] [depends:attempt-evidence] Project compact attempt evidence or references into review-schedule report, rollup/dashboard inputs, and per-run artifacts without requiring log scraping.
- [x] [parallel] Update operator docs/examples to explain configured fallbacks vs attempted/accepted fallback evidence.

## Phase 3: Verification

- [x] [depends:schedule-projection] Add token-free fake-run tests for primary success, primary failure plus fallback success, and all attempts failing closed.
- [x] [depends:tests] Add or update a Nix/script check proving schedule artifacts expose fallback attempt/result evidence without provider credentials.
- [x] [depends:nix-check] Run focused tests, OpenSpec validation, whitespace checks, and the relevant flake check before archive.
