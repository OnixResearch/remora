## Phase 1: Spec foundation

- [x] Create OpenSpec package for Nickel/Rust/Nix dogfood fixture contract hardening.
- [x] Define source-of-truth boundary decisions and dogfood-only fixture invariants.

## Phase 2: Nickel-authored fixture source

- [x] Add `config/changebot/dogfood-review-schedule-config.ncl` as the Nickel-authored source for the dogfood review-schedule fixture.
- [x] Add or reuse Nickel contracts that reject unsafe dogfood fixture policy: publication enabled, discovery enabled, real token env names, overbroad queue sizes, missing dry-run-safe provider config, and wrong run/retention bounds.
- [x] Regenerate or freshness-check `config/changebot/dogfood-review-schedule-config.json` from Nickel export with stable output.
- [x] Add positive and negative Nickel fixture checks for the dogfood fixture contract.

## Phase 3: Rust runtime contract lint

- [x] Extend `changebot config lint` with `--kind review-schedule` for schedule config decoding through Rust-owned structs.
- [x] Add `--profile dogfood-fixture` or equivalent typed profile selection that enforces dogfood-only invariants separately from production schedule validation.
- [x] Add Rust tests for accepted default fixture and negative dogfood-profile cases: publication enabled, discovery enabled, real token env, multiple scheduled items, invalid bounds, and unsupported provider shape.
- [x] Ensure structured config-lint diagnostics include stable codes suitable for cron/operator routing.

## Phase 4: Shell, docs, and Nix gates

- [x] Update `scripts/check-operator-stint-dogfood.sh` to lint the copied schedule config with the dogfood fixture profile before invoking `review-schedule`.
- [x] Add a negative shell smoke proving an unsafe `SCHEDULE_CONFIG_SOURCE` fails before schedule execution and does not create normal schedule rollup artifacts.
- [x] Add a Nix check that typechecks Nickel, verifies JSON freshness, runs Rust fixture lint, runs the dogfood script, and checks operator-doc discoverability.
- [x] Add a docs guardrail or deterministic assertion that `docs/operator-policy.md` names the dogfood script, fixture path, `SCHEDULE_CONFIG_SOURCE`, and required artifact/status behavior.

## Phase 5: Verification and closeout

- [x] Run Nickel typecheck/export freshness checks.
- [x] Run focused Rust config-lint tests and any CLI smoke tests.
- [x] Run direct operator-stint dogfood script smoke with the default fixture.
- [x] Run the new Nix dogfood contract check and existing dogfood checks.
- [x] Run `openspec validate enforce-dogfood-fixture-contracts --strict --json`, `openspec validate --specs --json`, `git diff --check`, and `nix flake check -L`.
- [x] Update operator docs/skill references with the final command sequence and contract boundaries.
