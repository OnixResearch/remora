## Phase 1: Provider retrieval

- [x] Add bounded Forgejo/Gitea review metadata and diff retrieval helpers.
- [x] Map retrieved data into neutral `CodeReviewInput` with explicit bounds and policy.

## Phase 2: CLI and docs

- [x] Add explicit review retrieval CLI command and examples.
- [x] Document that retrieval is shell-only and token-backed.

## Phase 3: Verification

- [x] Add invalid-path and success tests for retrieval and CLI output.
- [x] Run full verification, archive the change, and commit.
