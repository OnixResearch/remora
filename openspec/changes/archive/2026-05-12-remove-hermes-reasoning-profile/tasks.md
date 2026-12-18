## Phase 1: Remove the Hermes CLI profile

- [x] [serial] Remove the `hermes` Cargo feature path and selectable `ReasoningCliProfile::Hermes` template.
- [x] [depends:profile-removal] Keep `changebot hermes` as a legacy command name while concrete execution uses Clankers.
- [x] [depends:profile-removal] Update tests and feature-matrix checks so `clankers` is the only supported reasoning CLI profile.

## Phase 2: Contracts and docs

- [x] [depends:profile-removal] Narrow the Nickel `reasoning.cli` contract to `clankers`.
- [x] [depends:nickel-contract] Update operator docs to remove the Hermes CLI profile path while preserving legacy `AskHermes`/artifact compatibility notes.

## Phase 3: Verification

- [x] [depends:tests] Run focused Cargo tests/checks.
- [x] [depends:verification] Run OpenSpec validation and relevant Nix/script checks.
