# Verification

## Commands

```bash
cargo fmt --all
cargo test --workspace aspen_patch_dry_run -- --nocapture
ROOT=/home/brittonr/git/changebot bash scripts/check-aspen-patch-dry-run.sh
openspec validate add-aspen-patch-dry-run-command --strict
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
git diff --check
```

## Result

All commands passed. The CLI unit tests exercised successful token-free Aspen Patch recording and fail-closed mapping validation. The smoke script built/running through the Changebot binary wrote bounded `aspen-patch-request.json` and `aspen-patch-result.json` artifacts without credential lookup or network access.
