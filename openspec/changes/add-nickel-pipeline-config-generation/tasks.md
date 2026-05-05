## Phase 1: Specification Foundation

- [x] Define scope, source-of-truth decision, and Nickel typing/contract requirements for pipeline config generation.
- [x] Add delta requirements covering typed Nickel pipeline generation, derived stage exports, and Rust lint handoff validation.

## Phase 2: Nickel Schema and Fixtures

- [ ] Add Nickel pipeline schema/module with static type annotations and runtime contracts for roots, state paths, artifact roles, policies, external source kinds, digests, and bounds.
- [ ] Add positive pipeline preset fixture that exports extraction-radar, Tiger Style radar, external-analysis, radar-correlate configs, and a manifest/lint order.
- [ ] Add negative Nickel fixtures for absolute paths, empty ids, stale Tiger Style policy keys, unsupported external source, invalid digest, and invalid bounds.

## Phase 3: Rust/Dogfood Integration

- [ ] Add tests or scripts that run `nickel typecheck`, export generated JSON, and pass each exported config through `changebot config lint` in dependency order.
- [ ] Dogfood the generated configs with a live radar/external-analysis fixture and verify structured config-lint diagnostics remain stable on a deliberate mismatch.
- [ ] Document the operator workflow in README/operator docs, including why Nickel export is not a replacement for Rust lint.

## Phase 4: Verification and Closeout

- [ ] Run focused Nickel/export/lint checks.
- [ ] Run focused Rust tests, `cargo check`, `cargo clippy -D warnings`, `openspec validate --all --strict`, `git diff --check`, `cargo nextest`, and `nix flake check -L` as appropriate for the implementation slice.
- [ ] Archive the change, inspect canonical spec diffs for OpenSpec archive clobbering/EOF whitespace, update reusable skill references, commit, and push.
