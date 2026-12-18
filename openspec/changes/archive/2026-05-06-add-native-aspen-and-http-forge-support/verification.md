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

Phase 3 Aspen provider shell slice verified on 2026-05-06:

```bash
cargo fmt --all
cargo test -p changebot-std aspen -- --nocapture
openspec validate add-native-aspen-and-http-forge-support --strict
git diff --check
```

Results:
- `changebot-std::aspen::AspenForgeClient` implements `ForgeClient` for draft ChangeRequest publication as Aspen Patch COB creation through a bounded `AspenPatchPublisher` seam.
- Aspen publication fails closed unless base/head Git SHA-1 evidence has explicit same-repository SHA-1 to Aspen BLAKE3 mapping evidence.
- Token-free `RecordingAspenPatchPublisher` fixture tests passed for successful Patch request generation, missing mapping rejection before mutation, wrong SHA-1 rejection, and non-Aspen repository rejection.
- Aspen result handles and diagnostics are bounded/redaction-safe in the serializable request/response seam.

Phase 4 HTTP provider parity/config-lint slice verified on 2026-05-06:

```bash
cargo fmt --all
cargo test --workspace config_lint -- --nocapture
cargo test -p changebot-core provider_family_tests -- --nocapture
cargo test -p changebot-std aspen -- --nocapture
cargo run --quiet -- config lint --kind forge-provider --input docs/examples/native-forge-http-provider.json
cargo run --quiet -- config lint --kind forge-provider --input docs/examples/native-forge-aspen-provider.json
cargo run --quiet -- config lint --kind forge-provider --input docs/examples/native-forge-git-only-provider.json
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
openspec validate add-native-aspen-and-http-forge-support --strict
git diff --check
```

Results:
- Added `forge-provider` config lint for neutral `ForgeProviderDescriptor` JSON.
- Token-free examples passed for HTTP API, Aspen, and Git-only provider families.
- Regression coverage passed for HTTP providers rejecting Aspen mapping requirements, preserving GitHub/Forgejo/Gitea as HTTP-native providers.
- Pipeline resume/report handling remains exhaustive for the new lint kind.
- Workspace check, clippy, strict OpenSpec validation, and whitespace checks passed.

Archive verification on 2026-05-06:

```bash
openspec archive add-native-aspen-and-http-forge-support --yes
openspec validate --specs --strict
```

Results:
- Canonical `forge-integration` spec updated.
- Archived change moved to `openspec/changes/archive/2026-05-06-add-native-aspen-and-http-forge-support`.
- Strict canonical spec validation passed for 5 specs.
