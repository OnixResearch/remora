## Why

Changebot's dependency update execution currently has a concrete Cargo lane, but Nix flakes are common in the target repositories and need the same bounded discover/apply evidence path without adding a new forge provider.

## What Changes

- Add Nix flake manifest discovery for `flake.nix`/`flake.lock` observations.
- Translate Nix update candidates into bounded `nix flake update` executable commands.
- Extend scan/orchestrate discovery and preflight so Nix commands are explicit and fail closed when unavailable.

## Impact

- Specs: `dependency-updates`.
- Code: `changebot-std` discovery and command planning, CLI scan/orchestrate wiring.
- Tests: Nix flake discovery, executable command generation, unsupported ecosystem guard, OpenSpec validation.
