# Verification: add-service-cron-deployment-loop

Date: 2026-05-06

## Implemented evidence

- Added `docs/examples/review-schedule-systemd.md` with a copyable oneshot service and timer around `review-schedule --dry-run`, `review-schedule summarize`, and `review-schedule status`.
- Added `docs/examples/review-schedule-dry-run-config.json`, a token-free dry-run sample that keeps publication disabled, disables discovery, uses an explicit CR id, and names an intentionally unset token environment variable.
- Updated README and `docs/operator-policy.md` to point operators at cron, systemd, and dry-run sample config examples.
- Added `scripts/check-service-cron-deployment-loop.sh`, which validates docs discoverability, JSON/config lint, a live dry-run schedule invocation, summarize/status commands, and root artifact creation.
- Added Nix check `.#checks.x86_64-linux.service-cron-deployment-loop` to run the validation script against the built package binary.

## Verification commands

```bash
bash -n scripts/check-service-cron-deployment-loop.sh
python -m json.tool docs/examples/review-schedule-dry-run-config.json >/dev/null
git diff --check
CARGO_TARGET_DIR=target cargo build --bin changebot
CHANGEBOT_BIN=$PWD/target/debug/changebot ROOT=$PWD OUT_DIR=$PWD/target/service-cron-check scripts/check-service-cron-deployment-loop.sh
nix build .#checks.x86_64-linux.service-cron-deployment-loop --no-link -L
cargo test --lib review_schedule -- --nocapture
cargo clippy --workspace --all-targets -- -D warnings
openspec validate add-service-cron-deployment-loop --strict
openspec archive add-service-cron-deployment-loop --yes
openspec validate hermes-orchestration --strict
nix flake check -L
```

## Results

- Local service cron validation passed and wrote dry-run schedule report, rollup, index, and last-status artifacts under `target/service-cron-check/schedule-state`.
- Nix service cron check passed with the built `changebot` binary. The known remote builder warning for `ssh-ng://root@10.10.10.1` appeared before the local build continued successfully.
- Focused review schedule tests passed: 13 passed.
- Workspace clippy passed with `-D warnings`.
- Strict OpenSpec validation passed before archive; post-archive `openspec validate hermes-orchestration --strict` passed.
- Full `nix flake check -L` passed: 304 nextest tests, package tests, clippy, fmt, dogfood review gaps, dogfood operator stint, dogfood operator contracts, and the new service cron deployment loop check. The known remote builder warning for `ssh-ng://root@10.10.10.1` appeared before local builds completed successfully.
