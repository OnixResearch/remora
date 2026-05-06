## Phase 1: Spec Foundation

- [x] Define guarded dependency update execution requirements, design choices, and implementation checklist.

## Phase 2: Planning Models

- [x] Add bounded update candidate, selected update, update execution plan, and update receipt models.
- [x] Add invalid-path tests for oversized manifests, candidate batches, unsupported ecosystems, and unsafe paths.

## Phase 3: Shell Execution

- [x] Implement isolated worktree update application for the first supported ecosystem.
- [x] Add commit, dirty-state, rollback, and check evidence writers.

## Phase 4: Forge-Optional Drafts

- [x] Emit neutral publication-ready draft artifacts without provider credentials.
- [x] Verify with local Git-only smoke, focused tests, clippy, nextest, and OpenSpec validation.
