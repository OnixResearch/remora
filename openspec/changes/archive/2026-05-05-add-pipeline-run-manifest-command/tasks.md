## Implementation

- [x] Add manifest runner DTOs and `pipeline run` CLI dispatch.
- [x] Reuse manifest validation and lint each stage before executing that stage.
- [x] Execute extraction-radar, tigerstyle-radar, external-analysis, and radar-correlate in manifest order with deterministic state dirs and dry-run reasoning.
- [x] Emit bounded aggregate run reports with per-stage status, config path, state dir, and report artifact path.
- [x] Add focused success and failure tests.
- [x] Update Nickel dogfood script and operator docs.
- [x] Run focused and full verification.
- [x] Archive the OpenSpec change after verification.
