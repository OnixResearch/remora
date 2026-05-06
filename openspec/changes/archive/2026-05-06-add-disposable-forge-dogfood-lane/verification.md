# Verification

- `cargo fmt --all`
- `cargo test -p changebot-core disposable_forge -- --nocapture`
- `cargo test --lib disposable_forge_dogfood -- --nocapture`
- `cargo build --bin changebot`
- `OUT_DIR=target/disposable-forge-dogfood-lane scripts/check-disposable-forge-dogfood-lane.sh`
- `cargo clippy -p changebot-core --all-targets -- -D warnings`
- `cargo clippy --lib -- -D warnings`
- `git diff --check`

The smoke harness is token-free. It exercises dry-run readiness through the dry-run forge client and execute mode without `--allow-provider-mutation`, which must block before any provider mutation and emit `publication-block.json`.

No live disposable provider credentials were available in this session, so no live change request was created.
