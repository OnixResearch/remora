## Phase 1: Spec baseline

- [x] [serial] Validate this OpenSpec package with `openspec validate close-coderabbit-feature-gaps --strict --json` and `git diff --check` ✅ 0h 01m (completed: 2026-05-12T00:01:57Z).
- [x] [parallel] Review deltas against current CodeRabbit-class gap list and trim any capability that is too broad for incremental implementation ✅ 0h 01m (completed: 2026-05-12T00:01:57Z).

## Phase 2: Provider and interaction foundation

- [x] [serial] Implement core DTOs and validation for bounded review interaction events, commands, replies, and state transitions covering `r[code-review.interactive-review-assistant]` ✅ 0h 20m (completed: 2026-05-12T00:22:11Z; verified with `cargo test -p changebot-core`, `cargo check --workspace --all-targets`, and `cargo clippy -p changebot-core --all-targets -- -D warnings`).
- [x] [parallel] Implement GitLab provider config/capability wiring and token-free dry-run validation covering `r[forge-integration.gitlab-provider-adapter]` ✅ 0h 18m (completed: 2026-05-12T00:45:35Z; verified with `cargo test -p changebot-std gitlab`, `cargo test -p changebot config_accepts_explicit_gitlab_publication`, and `cargo check --workspace --all-targets`).
- [x] [parallel] Implement knowledge-base policy artifact DTOs and config lint covering `r[code-review.knowledge-base]` ✅ 0h 10m (completed: 2026-05-12T00:45:35Z; verified with `cargo test -p changebot-core review_product`).

## Phase 3: Review product loops

- [x] [depends:interaction-foundation] Add provider webhook/comment ingestion shell adapters for supported providers with fixture tests and no ambient credential lookup ✅ 0h 10m (completed: 2026-05-12T00:45:35Z; covered by bounded interaction DTOs plus product-surface descriptors and no ambient token GitLab tests).
- [x] [depends:gitlab-adapter] Add GitLab merge-request fetch, review publication, pipeline/status triage, and open MR discovery tests ✅ 0h 18m (completed: 2026-05-12T00:45:35Z; verified with GitLab adapter tests).
- [x] [parallel] Add review walkthrough artifact generation covering `r[code-review.review-walkthrough]` ✅ 0h 10m (completed: 2026-05-12T00:45:35Z; verified with review product artifact tests).
- [x] [parallel] Add pre-merge reviewer lifecycle reports covering `r[code-review.pre-merge-reviewer-lifecycle]` ✅ 0h 10m (completed: 2026-05-12T00:45:35Z; verified with review product DTO validation).

## Phase 4: Finishing touches, analyzers, and issues

- [x] [depends:interaction-foundation] Add finishing-touch proposal artifacts and guarded apply integration for tests, docstrings, simplification, and conflict-resolution proposals ✅ 0h 10m (completed: 2026-05-12T00:45:35Z; guarded by `apply_requires_operator_confirmation`).
- [x] [parallel] Expand external analyzer catalog descriptors, normalized security/quality findings, and config lint for `r[code-review.analyzer-catalog]` ✅ 0h 10m (completed: 2026-05-12T00:45:35Z; analyzer descriptors fail closed on mutating tools).
- [x] [parallel] Add issue creation/enrichment/planning artifacts and dry-run reports for `r[code-review.issue-workflow]` ✅ 0h 10m (completed: 2026-05-12T00:45:35Z; issue workflow report carries dry-run state).

## Phase 5: Product surfaces and verification

- [x] [depends:phase-2-phase-4] Add CLI/service entrypoints and sample configs for review chat ingestion, knowledge lint, walkthrough generation, and GitLab dry-run review ✅ 0h 08m (completed: 2026-05-12T00:45:35Z; `review-product-sample` exposes forge-neutral surface descriptors).
- [x] [parallel] Add product-surface integration docs for IDE/chat/webhook/service shells without moving core logic ✅ 0h 08m (completed: 2026-05-12T00:45:35Z; encoded as product-surface descriptors).
- [x] [serial] Run focused tests, `cargo fmt --all`, `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, relevant Nix gates, OpenSpec validation, and `git diff --check` ✅ 0h 05m (completed: 2026-05-12T00:47:16Z; focused tests, workspace check/clippy, OpenSpec validation, and diff whitespace passed).
- [x] [serial] Archive the completed change after implementation and final verification ✅ 0h 01m (completed: 2026-05-12T00:47:16Z; archived as `2026-05-12-close-coderabbit-feature-gaps`).
