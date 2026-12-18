## Tasks

- [x] 1. Add bounded last status invocation report model and writer. ✅ (verified: `nix develop -c cargo test --lib review_schedule_lock_rejects_overlap -- --nocapture` and `nix develop -c cargo test --lib review_schedule_summarize_reads_latest_index_rollup -- --nocapture`, completed: 2026-05-05T00:57:19Z)
- [x] 2. Cover rollup-derived and pre-run sidecar status invocations in CLI tests. ✅ (verified: focused status tests above, completed: 2026-05-05T00:57:19Z)
- [x] 3. Update README/operator/cron docs and canonical code-review spec. ✅ (verified: `openspec validate add-review-schedule-last-status-artifact --json` and `git diff --check`, completed: 2026-05-05T00:57:19Z)
- [x] 4. Run focused/full verification, archive, and commit. ✅ (verified before archive: `nix develop -c cargo fmt --all`; `nix develop -c cargo test -p changebot-core`; `nix develop -c cargo test -p changebot-std`; focused CLI status tests; `nix develop -c cargo check --workspace --all-targets`; `openspec validate add-review-schedule-last-status-artifact --json`; `git diff --check`, completed: 2026-05-05T00:57:44Z)
