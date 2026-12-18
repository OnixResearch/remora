## Why

Changebot's production path is Clankers-first: Nickel operator configs already select `reasoning.cli = "clankers"`, and the separate Hermes CLI profile keeps a second command-template path alive that is no longer used by the intended operator workflow. Keeping the Hermes feature/path increases test matrix and config surface area without adding current operational value.

## What Changes

- Remove the selectable Hermes reasoning CLI profile and its Cargo feature path.
- Keep the legacy top-level `changebot hermes` command and `AskHermes` artifact names for serialized compatibility, but route concrete execution through the Clankers reasoning template only.
- Update Nickel contracts, flake/script checks, tests, and operator docs so `clankers` is the only supported `reasoning.cli` value.

## Capabilities

### Modified Capabilities
- `hermes-orchestration.validated-effects`: narrows supported concrete reasoning CLI profiles to Clankers while preserving neutral request/report compatibility.

## Impact

- **Files**: Cargo features, `changebot-std` reasoning profile/template code, CLI tests, Nickel schema/docs, flake checks, and operator docs.
- **APIs**: `reasoning.cli = "hermes"` becomes invalid; `changebot hermes` remains as the legacy-named reasoning request command.
- **Testing**: Cargo feature matrix, reasoning CLI unit tests, Nickel export/lint checks, and OpenSpec validation.
