## Phase 1: Spec Foundation

- [x] Define disposable forge dogfood lane requirements, design choices, and implementation checklist.

## Phase 2: Core and Shell Contracts

- [x] Add bounded lane config/result DTOs and validation errors for disposable target policy.
- [x] Add shell-side readiness aggregation over git, pushed-ref, check, and publication evidence.

## Phase 3: Provider Execution

- [x] Wire dry-run token-free lane execution with fake provider transport tests.
- [x] Add guarded execute mode for at least one disposable Forgejo/Gitea repository fixture or smoke harness.

## Phase 4: Verification and Docs

- [x] Document operator setup, safety boundaries, artifacts, and cron usage.
- [x] Verify with focused tests, strict OpenSpec validation, dogfood gates, and a disposable-provider smoke transcript when credentials are available.
