## ADDED Requirements

### Requirement: Nix Flake Dependency Updates [r[dependency-updates.nix-flake-updates]]

The system SHALL support Nix flakes as a bounded dependency update ecosystem alongside Cargo by discovering flake manifests, preserving lockfile observations, and translating selected Nix candidates into explicit shell command plans.

#### Scenario: Flake scan reports lock inputs [r[dependency-updates.nix-flake-updates.scenario.scan-lock-inputs]]

- GIVEN a repository contains `flake.nix` and `flake.lock`
- WHEN Changebot scans the repository
- THEN it reports a Nix manifest observation for `flake.nix`
- AND it records `flake.lock` as the lockfile
- AND it reports lock inputs as dependency declarations using bounded parser diagnostics for malformed lockfiles

#### Scenario: Nix update commands are explicit [r[dependency-updates.nix-flake-updates.scenario.executable-update]]

- GIVEN a Nix update candidate selected for a discovered flake input
- WHEN the shell builds executable update effects
- THEN it emits an explicit `nix flake update <input> --flake <flake-directory>` command
- AND the command is marked as mutating the workspace
- AND execution preflight checks that `nix` is available before running it

#### Scenario: Unsupported Nix paths fail closed [r[dependency-updates.nix-flake-updates.scenario.path-safety]]

- GIVEN a Nix update candidate with an absolute manifest path or parent traversal
- WHEN the shell builds executable command plans
- THEN it returns a structured policy error
- AND it does not produce a command that can mutate the workspace
