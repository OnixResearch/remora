## Phase 1: Spec

- [x] Define Forgejo/Gitea status triage requirements and safety boundaries.

## Phase 2: Implementation

- [x] Add Forgejo/Gitea status request/response parsing and neutral failure mapping.
- [x] Wire status retrieval into provider-backed review input fetch.
- [x] Add invalid-path tests for missing head SHA, oversized status arrays, and oversized excerpts.
- [x] Update docs.

## Phase 3: Verification

- [x] Run focused/full verification, archive the change, and commit.
