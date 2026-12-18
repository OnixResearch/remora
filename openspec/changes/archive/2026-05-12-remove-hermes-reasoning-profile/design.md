## Context

Changebot still preserves legacy `AskHermes` request/report names and the `changebot hermes` command for serialized compatibility, but production operator configs now route concrete reasoning through Clankers. The old selectable Hermes CLI profile kept a second command-template path, Cargo feature, and feature-matrix branch alive after the Tile schedule moved to direct Clankers/Codex plus Clankers fallback profiles.

## Goals / Non-Goals

**Goals:**
- Make `clankers` the only supported concrete `reasoning.cli` value.
- Remove the Hermes-specific Cargo feature and command-template branch.
- Preserve existing serialized `AskHermes`/report compatibility and the legacy command name.
- Keep unsupported profile rejection before token lookup, provider calls, or process execution.

**Non-Goals:**
- Rename public `changebot hermes` command or persisted `Hermes*` DTOs in this slice.
- Change Clankers provider/model/fallback routing semantics.
- Remove general neutral `Reasoning*` shell abstractions.

## Decisions

### 1. Narrow profile selection instead of renaming compatibility surfaces

**Choice:** Remove the `ReasoningCliProfile::Hermes` execution template and accept only `clankers` as a concrete profile, while leaving legacy request/report names intact.

**Rationale:** This removes the unused execution path without forcing a storage/API migration for existing artifacts and tests that intentionally still model saved `AskHermes` effects.

**Alternative:** Rename all legacy Hermes commands and DTOs now. Rejected because it would expand scope into artifact migration and operator UX churn unrelated to removing the execution path.

### 2. Delete the Cargo feature branch

**Choice:** Remove the `hermes` Cargo feature from root and `changebot-std` crates and simplify the feature-matrix check to verify no-default/all-features builds both default to Clankers.

**Rationale:** The old feature gate increased build matrix complexity while no longer protecting an intended production path.

**Alternative:** Keep the feature but leave it disabled by default. Rejected because disabled code would still need docs, tests, and template maintenance.

### 3. Make Nickel the operator contract boundary

**Choice:** Narrow Nickel `reasoning.cli` enum/contracts and operator docs to `clankers`.

**Rationale:** Operator config should fail before reaching Rust execution when a stale Hermes profile is present, matching the fail-closed side-effect boundary.

## Risks / Trade-offs

**Legacy naming confusion** → Mitigated by docs that explicitly distinguish legacy `changebot hermes`/`AskHermes` compatibility from concrete Clankers execution.

**Stale configs with `reasoning.cli = "hermes"`** → Mitigated by Nickel/Rust validation failure before token lookup or process execution.

**Fallback evidence change interaction** → Kept this slice focused on profile selection only; fallback attempt/result evidence remains in the separate active `add-reasoning-fallback-attempt-evidence` change.

## Validation Plan

- `cargo check -p changebot --no-default-features`
- `cargo check -p changebot --all-features`
- Focused reasoning CLI tests in `changebot-std` and root CLI.
- `scripts/check-reasoning-feature-matrix.sh` with an explicit built `CHANGEBOT_BIN`.
- `nix build .#checks.x86_64-linux.reasoning-feature-matrix --no-link -L`
- `openspec validate remove-hermes-reasoning-profile --strict`
- `openspec validate --all --strict`
