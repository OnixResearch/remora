## Phase 1: Specification Foundation

- [x] Add active OpenSpec change metadata, proposal, design, delta specs, and tasks for the Hermes-powered depbot architecture.
- [x] Verify the change package with the OpenSpec helper and fix structural findings.
- [x] Commit the OpenSpec baseline before implementation.

## Phase 2: Core Domain Model

- [ ] Add `depbot-core` neutral types for repositories, dependency manifests, update candidates, update plans, change requests, check policy, risk assessments, and effect descriptions. Covers `r[architecture.functional-core-boundary]`, `r[dependency-updates.update-planning]`, and `r[forge-integration.neutral-model]`.
- [ ] Add invalid-path tests for bounds, unsupported capabilities, ambiguous policy, and malformed effect inputs. Covers `r[architecture.tigerstyle-bounds]`.
- [ ] Add serialization or snapshot tests for effect descriptions that the shell will interpret.

## Phase 3: Shell and Adapter Boundaries

- [ ] Add `depbot-std` traits or modules for Git, package ecosystem, forge, scheduler, and Hermes clients without leaking those dependencies into `depbot-core`.
- [ ] Implement the first ecosystem discovery adapter behind the shell boundary.
- [ ] Implement one forge adapter contract test using neutral `ChangeRequest` behavior rather than GitHub-only names.

## Phase 4: Hermes Orchestration

- [ ] Add CLI commands for scan/plan/apply/report that can be run by Hermes cron.
- [ ] Add a depbot operator skill or project policy file describing update grouping, review tone, verification expectations, and escalation rules.
- [ ] Add Hermes prompt/response schema validation for release-note synthesis, risk assessment, failing-check repair, and PR/change-request descriptions.
- [ ] Decide whether a Hermes plugin is justified only after CLI + cron + skill workflows expose a concrete UX gap.

## Phase 5: Verification

- [ ] Run `cargo fmt --all`.
- [ ] Run `cargo test -p depbot-core`.
- [ ] Run `cargo test -p depbot-std`.
- [ ] Run `cargo check --workspace --all-targets`.
- [ ] Run `cargo clippy --workspace --all-targets -- -D warnings`.
- [ ] Run `cargo nextest run --workspace`.
- [ ] Run `nix flake check`.
