## Phase 1: Specification Foundation

- [x] Add active OpenSpec change metadata, proposal, design, delta specs, and tasks for the Hermes-powered changebot architecture.
- [x] Verify the change package with the OpenSpec helper and fix structural findings.
- [x] Commit the OpenSpec baseline before implementation.

## Phase 2: Core Domain Model

- [x] Add `changebot-core` neutral types for repositories, dependency manifests, update candidates, update plans, change requests, check policy, risk assessments, and effect descriptions. Covers `r[architecture.functional-core-boundary]`, `r[dependency-updates.update-planning]`, and `r[forge-integration.neutral-model]`.
- [x] Add invalid-path tests for bounds, unsupported capabilities, ambiguous policy, and malformed effect inputs. Covers `r[architecture.tigerstyle-bounds]`.
- [x] Add serialization or snapshot tests for effect descriptions that the shell will interpret.

## Phase 3: Shell and Adapter Boundaries

- [x] Add `changebot-std` traits or modules for Git, package ecosystem, forge, scheduler, and Hermes clients without leaking those dependencies into `changebot-core`.
- [x] Add `changebot-core` workflow types for dependency updates, code review, CI failure triage, and security patching. Covers `r[architecture.workflow-model]`.
- [x] Add neutral review domain types for diff observations, review policy, review findings, comment drafts, and review publication effects. Covers `r[code-review.workflow]` and `r[code-review.findings-comments]`.
- [x] Add invalid-path tests for oversized diffs, unsupported inline-comment capabilities, and low-confidence findings. Covers `r[code-review.workflow]` and `r[code-review.findings-comments]`.
- [x] Add Hermes review response validation and CI repair-attempt exhaustion tests. Covers `r[code-review.hermes-assisted]` and `r[code-review.ci-failure-triage]`.
- [x] Implement the first ecosystem discovery adapter behind the shell boundary. Covers `r[dependency-updates.manifest-discovery]` with bounded Cargo manifest discovery, dependency extraction, lockfile relationship detection, and parser diagnostics.
- [x] Add bounded executable shell command planning for dependency update effects. Covers `r[architecture.imperative-shell-boundary]` and `r[dependency-updates.executable-update-effects]` with Git branch, Cargo update, check, and patch-series command descriptions surfaced through `apply --dry-run`.
- [x] Add structured execution preflight for executable shell command plans. Covers `r[dependency-updates.executable-update-effects]` with git/cargo availability checks, Git repository detection, clean-worktree validation before direct workspace mutations, deferred-effect blockers, isolated Git worktree setup/cleanup planning, and dry-run JSON preflight reporting.
- [x] Add bounded command execution runner for preflighted command plans. Covers `r[dependency-updates.executable-update-effects]` with setup/effect/cleanup phases, stdout/stderr byte caps, timeout handling, exit-status mapping, blocked-preflight refusal, and cleanup-on-failure behavior.
- [x] Add guarded apply execution for isolated worktree plans only. Covers `r[dependency-updates.executable-update-effects]` with `apply --execute` requiring `--isolated-worktree`, direct workspace mutation rejection, structured execution reports, bounded changed-file/diff-stat summaries captured before cleanup, and cleanup through the bounded command runner.
- [x] Add end-to-end isolated Cargo update execution coverage. Covers `r[dependency-updates.executable-update-effects.scenario.real-cargo-update]` with a local Git Cargo dependency fixture, real `cargo update --manifest-path ... --package ... --precise ...`, configured `cargo check` execution, lockfile mutation reporting before cleanup, and prepared forge-neutral change request draft evidence.
- [x] Prepare forge-neutral change request draft data from verified isolated execution reports without publishing provider-specific requests. Covers `r[dependency-updates.executable-update-effects]` with bounded changed-file/diff-stat evidence in `execution_report.change_request_drafts`.
- [x] Prepare deterministic Git commit metadata for verified isolated executions with change request drafts. Covers `r[dependency-updates.executable-update-effects.scenario.change-request-draft-evidence]` with commit id, branch name, subject, committed file count, and draft-level commit evidence before isolated worktree cleanup.
- [x] Implement one forge adapter contract test using neutral `ChangeRequest` behavior rather than GitHub-only names. Covers `r[forge-integration.neutral-model]` with an in-memory forge contract fixture for change requests, review comments/submissions, and unsupported capability failures.

## Phase 4: Hermes Orchestration

- [x] Add CLI commands for scan/plan/apply/report that can be run by Hermes cron. Covers `r[hermes-orchestration.cli-service-first]` with bounded root CLI command parsing, Cargo scan JSON output, plan JSON input/output, dry-run apply reports, and plan summaries.
- [x] Add a changebot operator skill or project policy file describing update grouping, review tone, verification expectations, and escalation rules. Covers `r[hermes-orchestration.skill-policy]` with `docs/operator-policy.md` and README guidance for Hermes cron usage.
- [x] Add Hermes prompt/response schema validation for release-note synthesis, risk assessment, diff review, failing-check repair, suggested patches, and change-request descriptions. Covers `r[hermes-orchestration.validated-effects]` with typed core response models, purpose/variant checks, bounds validation, and invalid-path tests.
- [x] Add Nickel-backed operator/runtime policy export and Rust CLI validation. Covers `r[hermes-orchestration.nickel-policy]` with typed Nickel contracts for bounds, grouping, forge capabilities, and review policy, plus `changebot config --input` and `plan --config` validation.
- [x] Decide whether a Hermes plugin is justified only after CLI + cron + skill workflows expose a concrete UX gap. Decision: deferred; documented in `docs/hermes-plugin-decision.md` with CLI/service coverage, plugin justification criteria, boundaries, and revisit triggers. Covers `r[hermes-orchestration.plugin-deferred]`.

## Phase 5: Verification

- [x] Run `cargo fmt --all`.
- [x] Run `cargo test -p changebot-core`.
- [x] Run `cargo test -p changebot-std`.
- [x] Run `cargo check --workspace --all-targets`.
- [x] Run `cargo clippy --workspace --all-targets -- -D warnings`.
- [x] Run `cargo nextest run --workspace`.
- [x] Run `nix flake check`.
