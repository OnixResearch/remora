## Why

The operator-stint dogfood seam now depends on a checked-in review-schedule JSON fixture and matching operator docs. That removed hidden shell JSON, but it still leaves three drift paths: the JSON can be hand-edited away from its intended safe dogfood shape, alternate fixtures can bypass the same assumptions, and docs/scripts can stop naming the fixture path that operators should run.

Nickel should own the human-authored fixture policy, Rust should own runtime contract validation, and Nix should make any drift impossible to merge unnoticed.

## What Changes

- Add a Nickel-authored dogfood review-schedule fixture source with explicit dogfood-only contracts.
- Generate or freshness-check the checked-in JSON fixture from the Nickel source.
- Extend Rust `config lint` with a review-schedule dogfood fixture profile that rejects production-only or unsafe fixture settings.
- Make the operator-stint dogfood script run the Rust fixture contract before scheduler execution, including for `SCHEDULE_CONFIG_SOURCE` overrides.
- Add Nix checks that validate Nickel contracts, JSON freshness, Rust lint, script dogfood, and operator-doc discoverability together.

## Capabilities

### Modified Capabilities
- `hermes-orchestration`: Nickel operator policy gains an explicit source-of-truth/freshness boundary for dogfood fixtures.
- `code-review`: Scheduled review dogfood fixtures gain stricter validation than production review-schedule configs.

## Impact

- **Files**: `config/changebot/*.ncl`, dogfood JSON fixture, CLI config-lint code/tests, dogfood shell script, docs, flake checks, and OpenSpec artifacts.
- **APIs**: Adds or extends `changebot config lint --kind review-schedule --profile dogfood-fixture`; existing review-schedule execution remains compatible.
- **Dependencies**: Uses Nickel through the existing Nix/dev-shell toolchain; Nickel stays outside `changebot-core`.
- **Testing**: Nickel typecheck/export, JSON freshness diff, Rust positive/negative config-lint tests, live dogfood script smoke, dogfood Nix checks, docs guardrail, OpenSpec validation, and `nix flake check -L`.
