## Phase 1: Spec Foundation

- [x] Define disposable forge dogfood lane requirements, design choices, and implementation checklist.

## Phase 2: Core and Shell Contracts

- [ ] Add bounded lane config/result DTOs and validation errors for disposable target policy.
- [ ] Add shell-side readiness aggregation over git, pushed-ref, check, and publication evidence.

## Phase 3: Provider Execution

- [ ] Wire dry-run token-free lane execution with fake provider transport tests.
- [ ] Add guarded execute mode for at least one disposable Forgejo/Gitea repository fixture or smoke harness.

## Phase 4: Verification and Docs

- [ ] Document operator setup, safety boundaries, artifacts, and cron usage.
- [ ] Verify with focused tests, strict OpenSpec validation, dogfood gates, and a disposable-provider smoke transcript when credentials are available.
