## Context

Commit `eab491c` added `changebot aspen-patch-execute`, which validates Changebot's Aspen mapping evidence and then delegates mutation to a bounded command publisher. Aspen already exposes native Patch COB creation through `aspen-cli patch create --json --repo ... --title ... --description ... --base ... --head ...`.

## Decisions

### 1. Wrapper invokes Aspen CLI instead of linking Aspen crates

**Choice:** Add a small repo-local Python wrapper around `aspen-cli patch create`.

**Rationale:** This keeps Changebot decoupled from Aspen's crate graph and preserves the existing command seam. Operators can point the wrapper at a pinned Aspen CLI binary via `ASPEN_CLI` while Changebot continues to enforce JSON protocol bounds.

**Rejected alternative:** Add Aspen as a Rust dependency in `changebot-std`. That would couple release cadence, features, and transitive dependencies before the API boundary has stabilized.

### 2. Credentials flow only through Aspen CLI environment/config

**Choice:** The wrapper does not accept token/ticket command-line flags. It inherits the operator environment for Aspen CLI, while tests use a fake CLI and no secrets.

**Rationale:** CLI args are easy to leak via process listings and reports. Environment-based Aspen CLI auth is already supported upstream and remains outside Changebot artifacts.

### 3. Wrapper uses Changebot's mapped Aspen BLAKE3 ids

**Choice:** `base_aspen_blake3` and `head_aspen_blake3` are passed to Aspen CLI as `--base` and `--head`.

**Rationale:** Changebot has already validated bridge mapping evidence before invoking the publisher command. The wrapper MUST NOT compute or guess mappings locally.

## Risks / Mitigations

- **Aspen CLI JSON shape drift:** smoke tests pin the accepted `id` field and fail closed if it is absent.
- **Credential leakage:** diagnostics redact common secret markers and the wrapper never echoes environment values.
- **Live target safety:** docs require guarded/disposable/local targets first; CI uses a fake CLI only.
