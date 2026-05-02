# depbot

Forge-agnostic dependency update and code review automation powered by a Rust
functional core and Hermes-assisted shell orchestration.

## Operator policy

Hermes cron and other schedulers should load the repo-local operator policy in
[`docs/operator-policy.md`](docs/operator-policy.md) before running depbot. The
policy defines update grouping, review tone, verification expectations, and
escalation rules.

## Development

```bash
nix develop
cargo test -p depbot-core
cargo test -p depbot-std
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
nix flake check
```
