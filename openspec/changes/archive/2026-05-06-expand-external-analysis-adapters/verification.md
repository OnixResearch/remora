# Verification

Date: 2026-05-06

## Commands run

- `cargo fmt --all`
- `cargo test -p changebot-std external_analysis -- --nocapture`
  - Result: passed; 7 tests.
- `cargo test --lib external_analysis -- --nocapture`
  - Result: passed; 4 tests.
- `cargo run --quiet -- config lint --kind external-analysis --input docs/examples/external-analysis-adapters.json`
  - Result: passed.
- `python -m json.tool docs/examples/external-analysis-adapters.json >/dev/null`
  - Result: passed.
- `python -m json.tool docs/examples/external-analysis-adapter-artifact.json >/dev/null`
  - Result: passed.
- `cargo run --quiet -- external-analysis --config docs/examples/external-analysis-adapters.json --state-dir target/external-analysis-adapters-check`
  - Result: passed; verified `accepted_count=1`, `adapter_registry_count=2`, and `rejection_diagnostic_count=0` in generated artifacts.
- `cargo test -p changebot-core radar_correlation -- --nocapture`
  - Result: passed; 8 tests.
- `cargo test -p changebot-std radar_correlation -- --nocapture`
  - Result: passed; 11 tests.
- `cargo clippy -p changebot-core -p changebot-std --all-targets -- -D warnings`
  - Result: passed.
- `cargo clippy --lib -- -D warnings`
  - Result: passed.
- `openspec validate expand-external-analysis-adapters --strict`
  - Result: passed.
- `openspec archive expand-external-analysis-adapters --yes`
  - Result: passed; archived as `openspec/changes/archive/2026-05-06-expand-external-analysis-adapters/` and applied canonical `code-review` spec update.
- `openspec validate code-review --strict`
  - Result: passed after trimming archive-added trailing blank line.
- `git diff --check`
  - Result: passed.
- `nix flake check -L`
  - Result: passed; package, fmt, clippy, release cargo tests, nextest 306/306, dogfood review gaps/operator stint/operator contracts, and service-cron gate all passed. A non-blocking remote builder SSH warning for `10.10.10.1` appeared before local builds completed successfully.

## Closeout notes

- Added report-only adapter descriptors to the external-analysis import config and input/report receipts.
- Positive fixtures cover Vericoder and Tiger Style adapter descriptors.
- Negative fixtures reject authority-bearing adapter capabilities before reading artifacts.
- Adapter registry output includes per-tool counts, advisory labels, and rejection diagnostic counts without invoking external tools or mutating forge/provider state.
