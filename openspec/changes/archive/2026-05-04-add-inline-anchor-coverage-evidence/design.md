## Context

`CodeReviewInput.diff.files[].inline_anchors` already carries neutral anchor evidence. The new slice should not change provider clients or core planning; it should summarize existing fetched input at the CLI artifact boundary.

## Decisions

### Coverage is a CLI artifact

**Choice:** Compute `InlineAnchorCoverageReport` in `src/cli.rs` from `CodeReviewInput`.
**Rationale:** Counts are operator evidence about an input artifact, not core planning logic.
**Alternative:** Add fields to `CodeReviewInput`; rejected because it duplicates derived data inside the review input.

### Bounded file summaries

**Choice:** Include total/left/right anchor counts and per-file counts using the already-bounded diff file vector.
**Rationale:** Operators can audit coverage without raw diff scanning, while preserving existing `RunBounds` caps.

## Risks / Trade-offs

- File summaries can grow with file count; this is bounded by `RunBounds.max_files_per_run` and serialization output caps.
- Coverage does not prove provider publish support; publication results remain the source of truth for actual inline vs fallback channels.
