## Context

Manifest-driven pipeline execution already derives deterministic per-stage state directories and expected report paths. Resume mode lints every stage before deciding whether to execute or skip, but its completed-stage predicate is only `expected_report_path.is_file()`.

## Decision

Validate completed-stage evidence locally in the CLI before skipping:

1. Parse the expected report file as stage-specific JSON.
2. Require the report to contain the expected stage report shape.
3. Require the report file modification time to be at least as new as the stage config file, so config edits invalidate previous completion evidence.
4. If validation fails, treat the stage as incomplete and execute it normally instead of skipping.

## Non-Goals

- No cryptographic provenance model or artifact content digests in this slice.
- No Nickel execution or manifest regeneration in `pipeline run`.
- No forge/repository mutations beyond existing local stage artifact writes.

## Risks

- Filesystems with coarse mtime resolution can make freshness conservative. The implementation only rejects reports strictly older than their config.
- Existing malformed reports may now trigger re-execution rather than skip; that is intentional fail-safe behavior.
