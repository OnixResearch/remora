## Context

Review-product template and dashboard discovery checks are flake-visible. The pipeline script currently has comparable value but is not exposed with a named check in the flake.

## Goals / Non-Goals

**Goals:**
- Add a deterministic flake check around the existing script.
- Use the package binary or dev-shell environment without requiring credentials.
- Copy generated outputs to `$out` for inspection if practical.

**Non-Goals:**
- Running the full workspace test suite inside this check.
- Adding live forge/provider integration.
- Changing pipeline behavior beyond check integration.

## Decisions

### 1. Wrap the existing script

**Choice:** Use `pkgs.runCommand` to call `scripts/check-nickel-pipeline-configs.sh` with explicit root/output environment.

**Rationale:** The script is already the canonical pipeline handoff rail; wrapping avoids duplicating logic.

**Alternative:** Reimplement the check in Nix. Rejected because it would drift from the operator script.

## Risks / Trade-offs

**Sandbox path assumptions** → Script should accept explicit output/root variables and avoid assuming mutable source paths.
