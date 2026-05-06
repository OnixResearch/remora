## Verification

Phase 2 core model slice verified on 2026-05-06:

```bash
cargo fmt --all
cargo test -p changebot-core provider_family_tests -- --nocapture
cargo check --workspace --all-targets
cargo clippy -p changebot-core --all-targets -- -D warnings
openspec validate add-native-aspen-and-http-forge-support --strict
git diff --check
```

Results:
- Provider-family, transport-kind, and object-id mapping DTOs compile in `changebot-core`.
- Core tests passed for HTTP-native, Aspen-native, and Git-only capability matrices.
- Aspen SHA-1 to BLAKE3 mapping validation passed positive and negative repository mismatch coverage.
- Workspace check passed after adding `ForgeKind::Aspen` exhaustiveness handling.
- Strict OpenSpec validation passed.
