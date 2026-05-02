# depbot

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
