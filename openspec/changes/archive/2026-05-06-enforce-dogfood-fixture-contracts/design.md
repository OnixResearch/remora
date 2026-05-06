## Context

Changebot already has repo-local Nickel operator config patterns and Rust validation for exported config. The new operator-stint dogfood seam intentionally runs without forge side effects by copying `config/changebot/dogfood-review-schedule-config.json` into an artifact directory, running `review-schedule --dry-run`, and joining schedule status with operator-stint receipts.

The remaining risk is not a missing runtime behavior; it is source-of-truth drift. A manually-edited JSON fixture, an unsafe alternate fixture, or stale docs can silently invalidate the dogfood proof. The fix should harden the boundary rather than add more prose.

## Goals / Non-Goals

**Goals:**

- Make the dogfood fixture Nickel-authored and contract-checked before JSON export.
- Keep Rust as the authoritative runtime validator for schedule config semantics.
- Add a dogfood-specific Rust lint profile that is stricter than production config validation.
- Ensure alternate fixture sources pass the same contract before the shell dogfood path runs.
- Make Nix check Nickel freshness, Rust lint, script execution, and operator-doc discoverability in one reproducible gate.

**Non-Goals:**

- Do not make Nickel a dependency of `changebot-core`.
- Do not move runtime schedule semantics or untrusted reasoning response validation into Nickel.
- Do not enable publication, provider discovery, token lookup, or network calls for this fixture.
- Do not require production review-schedule configs to obey dogfood-only limits such as exactly one planned item.

## Decisions

### 1. Nickel owns human-authored dogfood fixture policy

**Choice:** Add a Nickel source such as `config/changebot/dogfood-review-schedule-config.ncl` and treat the JSON fixture as generated/freshness-checked output.

**Rationale:** Nickel is the right boundary for modular human policy, defaults, contracts, and documentation metadata. Keeping the JSON generated makes hand-edited drift mechanically visible.

**Alternative:** Keep editing JSON directly and add more Python assertions to the shell script. Rejected because it keeps the highest-risk policy invisible to the authoring layer and duplicates schema knowledge in shell/Python.

### 2. Rust owns runtime contract authority

**Choice:** Extend `changebot config lint` with `--kind review-schedule` and `--profile dogfood-fixture` so the exported JSON is decoded into the same bounded Rust structs that `review-schedule` consumes, then checked with dogfood-only invariants.

**Rationale:** Nickel contracts can prove authoring shape, but Rust must remain the source of truth for serialized DTOs, enum values, bounds, and fail-closed execution preconditions. This keeps FCIS boundaries intact.

**Alternative:** Trust Nickel export alone. Rejected because Nickel and Rust would become two possible schemas and fixture safety could pass authoring checks while failing or changing at runtime.

### 3. Dogfood profile is stricter than production schedule validation

**Choice:** The dogfood profile MUST require publication disabled, discovery disabled, no real token env, exactly one bounded scheduled repository/change-request pair, `max_runs_per_invocation = 1`, bounded retention, summary fail-on defaults that do not mask status selectors, and dry-run-safe provider config.

**Rationale:** Production configs may legitimately publish or discover open change requests. The fixture exists to prove local operator/scheduler status without side effects, so valid production behavior must still be invalid in this profile.

**Alternative:** Add one generic `review-schedule` lint only. Rejected because generic lint cannot distinguish safe fixture invariants from valid production operations.

### 4. The shell script cannot bypass contracts

**Choice:** `scripts/check-operator-stint-dogfood.sh` MUST run `changebot config lint --kind review-schedule --profile dogfood-fixture` on the copied config before `review-schedule --dry-run`.

**Rationale:** `SCHEDULE_CONFIG_SOURCE` is useful for explicit alternate fixtures, but every alternate must pass the same dogfood fixture contract. The copied artifact remains the exact config that was validated and executed.

**Alternative:** Lint only the default checked-in fixture in Nix. Rejected because direct operator use of `SCHEDULE_CONFIG_SOURCE` would bypass the safety rail.

### 5. Nix is the merge gate

**Choice:** Add a Nix check that typechecks Nickel, exports JSON to a temp file, diffs it against the checked-in fixture, runs Rust config lint, runs the operator-stint dogfood script, and verifies operator docs mention the fixture/script/override surface.

**Rationale:** The desired property is not just correct code; it is impossible-to-ignore drift detection across source, generated config, runtime contracts, shell behavior, and docs.

## Risks / Trade-offs

**Nickel/Rust duplicate-schema drift** → Mitigate by classifying this fixture as `nickel-authored` but requiring every exported JSON to pass Rust `config lint` before use.

**Overconstraining production configs** → Mitigate with an explicit `dogfood-fixture` profile instead of changing normal review-schedule validation.

**Generated JSON churn** → Mitigate with stable Nickel export formatting and a freshness check that shows exact diffs.

**Tool availability in Nix** → Mitigate by wiring Nickel through the flake check environment and keeping direct script usage compatible with already-built `changebot` binaries.

## Validation Plan

- `nickel typecheck config/changebot/dogfood-review-schedule-config.ncl`
- `nickel export config/changebot/dogfood-review-schedule-config.ncl` and diff against `config/changebot/dogfood-review-schedule-config.json`
- Rust tests for accepted fixture config and negative cases: publication enabled, discovery enabled, real token env, unbounded repository/change-request counts, missing dry-run-safe provider config, and wrong run bounds
- `changebot config lint --kind review-schedule --profile dogfood-fixture --input config/changebot/dogfood-review-schedule-config.json`
- Direct `scripts/check-operator-stint-dogfood.sh` smoke with the default fixture
- Negative smoke with an alternate unsafe fixture proving the script fails before `review-schedule`
- `nix build .#checks.x86_64-linux.dogfood-operator-stint --no-link -L`
- New Nix contract/freshness check
- `openspec validate enforce-dogfood-fixture-contracts --strict --json`
- `nix flake check -L`
