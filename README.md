# changebot

Forge-agnostic dependency update and code review automation powered by a Rust
functional core and Hermes-assisted shell orchestration.

## Operator policy

Hermes cron and other schedulers should load the repo-local operator policy in
[`docs/operator-policy.md`](docs/operator-policy.md) before running changebot. The
policy defines update grouping, review tone, verification expectations, and
escalation rules.

Typed runtime policy lives in Nickel under [`config/changebot/`](config/changebot/).
Export it to JSON before invoking the CLI:

```bash
nickel export config/changebot/default.ncl > /tmp/changebot-config.json
changebot config --input /tmp/changebot-config.json
changebot plan --input plan-input.json --config /tmp/changebot-config.json
```

See [`docs/configuration.md`](docs/configuration.md) for the boundary between
Nickel policy and Rust core validation.

## Hermes plugin status

Changebot is CLI/service-first. A Hermes plugin is deferred until real operator
runs expose a concrete first-class UX or integration gap. See
[`docs/hermes-plugin-decision.md`](docs/hermes-plugin-decision.md).

## Development

```bash
nix develop
cargo test -p changebot-core
cargo test -p changebot-std
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
nix flake check
```
