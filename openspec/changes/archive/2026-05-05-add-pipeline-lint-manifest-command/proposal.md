## Why

Nickel now exports a bounded pipeline manifest and per-stage configs, but operators still need a shell harness or four manual `changebot config lint` invocations to validate the exported handoff in dependency order. That duplicates path wiring and makes cron/status automation parse several separate reports.

## What Changes

- Add a `changebot pipeline lint --manifest <pipeline-manifest.json>` command.
- Read only the explicit manifest and config paths it names.
- Run existing per-kind `config lint` semantics in manifest order.
- Emit one bounded structured report summarizing stage reports and stable diagnostics.

## Out of Scope

- Running Nickel, scanners, Tiger Style, external tools, reasoning CLIs, forge providers, or repository mutations.
- Replacing `changebot config lint`; this command composes it.
- Inferring config paths from ambient directories when the manifest omits them.

## Verification

- Positive live Nickel export + generated fixture smoke.
- Negative manifest/order/path/diagnostic tests.
- Rust focused tests, workspace checks, OpenSpec validation, nextest, and flake check.
