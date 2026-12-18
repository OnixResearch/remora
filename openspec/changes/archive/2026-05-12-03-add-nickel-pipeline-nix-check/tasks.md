## Phase 1: Flake check

- [x] [serial] Add a named Nix check that runs the Nickel pipeline script using the package binary or explicit dev inputs.
- [x] [depends:nix-check] Ensure the check writes or copies inspectable generated artifacts to `$out` when successful.

## Phase 2: Docs and verification

- [x] [parallel] Document the new check name and credential-free behavior in README/config docs.
- [x] [parallel] Harden script environment handling if sandbox execution exposes path or binary lookup assumptions.
- [x] [depends:verification] Run the new Nix check, `openspec validate`, and diff checks.
