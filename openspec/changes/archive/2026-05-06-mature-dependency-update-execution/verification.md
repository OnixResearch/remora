# Verification

## Evidence

- Bounded planning models and candidate batch limits are covered by `changebot-core` planning tests including `bound_violation_produces_no_plan`, `security_update_isolated_from_routine_batch`, and major-update risk routing.
- Cargo manifest discovery limits and diagnostics are covered by `changebot-std` cargo tests including `discovery_fails_closed_when_manifest_limit_is_exceeded` and `malformed_cargo_manifest_is_reported_as_diagnostic`.
- Unsafe execution inputs are covered by command tests including `rejects_manifest_path_traversal`, `rejects_non_cargo_update_for_executable_branch`, `rejects_shell_metacharacters_in_check_commands`, `rejects_credential_bearing_push_remote`, and dirty/deferred preflight blockers.
- Isolated execution, commit evidence, cleanup, push evidence, and neutral draft preparation are covered by command tests including `isolated_plan_uses_git_worktree_and_allows_dirty_source`, `isolated_execution_runs_real_cargo_update_and_checks`, `isolated_execution_pushes_prepared_branch_when_requested`, and `isolated_patch_series_execution_prepares_manual_review_commit`.
- Publication readiness without provider credentials is covered by dry-run draft preparation plus publication tests including `publishes_prepared_draft_after_evidence`, `missing_commit_evidence_blocks_without_forge_call`, and `missing_check_evidence_blocks_without_forge_call`.

## Commands

- `cargo test -p changebot-core -p changebot-std` — pass: 65 core tests and 136 std tests.
- `cargo test --bin changebot cli::tests_common:: -- --nocapture` — pass; binary target compiled, no matching tests in that filter.
- `cargo clippy -p changebot-core -p changebot-std --all-targets -- -D warnings` — pass.
- `cargo nextest run -p changebot-core -p changebot-std` — pass: 201 tests.
- `openspec validate mature-dependency-update-execution --strict` — pass.
- `git diff --check` — pass.
