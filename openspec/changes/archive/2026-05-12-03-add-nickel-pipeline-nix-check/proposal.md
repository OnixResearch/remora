## Why

The Nickel pipeline script is a strong drift rail, but review-product has first-class flake checks while the pipeline script is easier to skip. Adding a dedicated Nix check makes the Nickel pipeline contract/generation/runtime handoff visible to CI and local release gates.

## What Changes

- **Nix check**: Add a flake check for `scripts/check-nickel-pipeline-configs.sh`.
- **Artifacts**: Preserve the generated pipeline demo outputs in the check output when useful for inspection.
- **Docs**: Document the check name and expected non-credentialed behavior.

## Capabilities

### Modified Capabilities
- `hermes-orchestration`: Pipeline Nickel generation and runtime validation become a standard local/CI verification rail.

## Impact

- **Files**: `flake.nix`, docs, possibly script environment handling.
- **APIs**: No runtime API changes.
- **Dependencies**: Nix check inputs include bash, Nickel, Python, and the Changebot package as needed.
- **Testing**: `nix build .#checks.x86_64-linux.<check-name> --no-link -L`.
