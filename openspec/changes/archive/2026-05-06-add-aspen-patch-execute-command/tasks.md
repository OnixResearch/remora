## 1. Implementation

- [x] Add command-backed Aspen Patch publisher with bounded stdin/stdout/stderr handling.
- [x] Add `aspen-patch-execute --input --publisher-command --output-dir` CLI.
- [x] Add tests for success and fail-closed command behavior.
- [x] Update forge-integration spec.

## 2. Verification

- [x] `cargo fmt --check`
- [x] `cargo test -p changebot-std aspen -- --nocapture`
- [x] `cargo test -p changebot aspen_patch -- --nocapture`
- [x] `openspec validate add-aspen-patch-execute-command --strict`
