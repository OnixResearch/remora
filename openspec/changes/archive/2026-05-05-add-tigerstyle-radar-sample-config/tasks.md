## Phase 1: Spec foundation

- [x] Create proposal, design, tasks, and hermes-orchestration delta for `tigerstyle-radar sample`.

## Phase 2: Implementation

- [x] Add `tigerstyle-radar sample` CLI dispatch, config generation, output-file report behavior, and validation.
- [x] Add focused CLI tests for stdout config generation, output-file sample→`tigerstyle-radar` acceptance, and help visibility.
- [x] Update README and operator policy docs with copyable sample usage and valid Tiger Style policy shape.

## Phase 3: Verification and archive

- [x] Run focused tests, cargo fmt/check/clippy, live sample smoke, `openspec validate add-tigerstyle-radar-sample-config --strict`, and `git diff --check`.
- [x] Archive the completed OpenSpec change, run `openspec validate --all --strict`, run full workspace/Nix verification, commit, and push.
