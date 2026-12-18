## Phase 1: Specification

- [x] Create pushed-ref publication readiness OpenSpec package.

## Phase 2: Implementation

- [x] Add provider-aware pushed-ref readiness validation before Forgejo/Gitea publication.
- [x] Add invalid-path coverage for missing/mismatched pushed-ref evidence and mismatched configured head branch.
- [x] Add an apply-to-pushed-ref-to-publish dry-run fixture that does not require token resolution.

## Phase 3: Verification

- [x] Update operator docs for pushed-ref publication readiness.
- [x] Run focused and full verification, archive the change, and commit.
