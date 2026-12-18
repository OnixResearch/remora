## Why

Operators can now publish inline review comments across addition, context, range, and deletion-side anchors, but review-fetch artifacts do not summarize the observed anchor coverage. Without a bounded coverage artifact, operators must inspect raw review input JSON to understand why later comments did or did not land inline.

## What Changes

- Add a bounded review-fetch inline-anchor coverage artifact summarizing anchor counts by side and file.
- Persist the same coverage artifact in review orchestration when provider fetch is used.
- Keep the artifact neutral: provider name, repository, change request id, counts, and bounded file summaries only.

## Impact

- **Files**: `src/cli.rs`, docs, OpenSpec specs.
- **APIs**: CLI reports gain an `inline_anchor_coverage_path` for fetch/orchestrate artifact locations.
- **Testing**: focused CLI tests plus full cargo/OpenSpec/Nix verification.
