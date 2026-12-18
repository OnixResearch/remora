## Why

Review-product, pipeline, and operator config contracts now advertise Nickel-only authority, but older dashboard-facing artifact families still rely on scattered Rust DTO/docs knowledge. Downstream dashboards should discover those contracts from one bounded Nickel-authored manifest instead of hardcoding artifact names or accepting parallel JSON Schema exports.

## What Changes

- Add a Nickel dashboard-contract manifest covering remaining dashboard-facing artifacts outside review-product, pipeline, and operator config.
- Add a bounded `changebot dashboard contracts` discovery receipt that points to the Nickel manifest/export command and carries the same Nickel-only authority.
- Add a script/Nix check that typechecks/exports the Nickel manifest, validates the CLI receipt, and rejects dashboard JSON Schema contract files.

## Impact

- Files: `config/changebot/`, `src/cli/`, `scripts/`, `flake.nix`, docs/tests.
- APIs: new read-only CLI command `dashboard contracts`.
- Testing: targeted CLI tests, Nickel/script/Nix check, OpenSpec validation, workspace checks.
