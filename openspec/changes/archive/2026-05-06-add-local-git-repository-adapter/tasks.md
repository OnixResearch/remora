## Phase 1: Spec Foundation

- [x] Define local Git-only adapter requirements, design choices, and implementation checklist.

## Phase 2: Capability Model

- [x] Add repository capability/config validation for Git-only repositories and missing forge publication.
- [x] Add stable status/failure codes for missing forge capabilities and unsafe push config.

## Phase 3: Git Shell Adapter

- [x] Implement local path/bare remote fixture support for branch, commit, diff, check, and optional push evidence.
- [x] Ensure provider discovery, credential lookup, review retrieval, and publication are skipped for Git-only configs.

## Phase 4: Verification and Docs

- [x] Document manual-review workflows and artifact paths for Git-only repositories.
- [x] Verify with local and bare-remote fixtures, negative publication tests, strict OpenSpec validation, and dogfood gates.
