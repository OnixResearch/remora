## Why

Operators can now generate Nickel-backed pipeline configs and validate them with `pipeline lint`, but execution still requires copying a shell harness or running stages manually. This creates drift between validated manifests and executed stages.

## What Changes

- Add `changebot pipeline run --manifest <pipeline-manifest.json> [--output <report.json>]`.
- Reuse manifest validation and run `pipeline lint` before any stage side effects.
- Execute supported radar pipeline stages in manifest order with explicit state directories and reasoning dry-run mode for reasoning-capable stages.
- Emit bounded structured receipts for each executed stage and the aggregate pipeline run.

## Out of Scope

- Running Nickel exports inside Changebot.
- Direct external-tool runtime coupling beyond existing stage commands.
- Forge/repo mutations or reasoning execute mode.

## Verification

- Focused CLI tests for successful manifest run, lint-before-run failure, and unsupported stages/schema.
- Live Nickel dogfood script runs `pipeline run` over exported configs.
- Full Rust/OpenSpec/Nix checks before archive.
