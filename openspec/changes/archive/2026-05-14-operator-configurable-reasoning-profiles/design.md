## Context

Changebot currently supports `fallbacks = ["qwen36-local"]`, but the profile details are hardcoded in `src/cli/operator_review.rs`. A live Qwen-primary proof required a state-local wrapper/config outside normal operator policy. This makes a proven route hard to operate and hard to test without live services.

## Goals

- Make reasoning profile definitions explicit in operator config.
- Support Qwen as either primary or fallback by policy.
- Keep existing configs compatible.
- Add token-free fake profile coverage for artifact semantics.

## Non-Goals

- Adding a Hermes CLI execution profile.
- Moving untrusted reasoning validation into Nickel.
- Publishing comments from the Tile observer schedule.

## Decisions

1. **Catalog in operator policy**
   - Add `reasoning_profiles` as a bounded name-to-profile map in JSON/Nickel.
   - Add optional `profile` on `reasoning` objects.
   - Resolution overlays the named profile with explicit inline overrides, preserving current inline config behavior.

2. **Compatibility default**
   - Keep built-in `qwen36-local` as a fallback if no catalog entry is supplied.
   - Checked-in Nickel configs should declare the Qwen profile so the production path is visible.

3. **Token-free smoke**
   - Use fake local reasoner scripts in tests/Nix checks to exercise accepted and failed artifact paths.
   - Real Qwen/Codex remain live dogfood, not required for deterministic verification.
