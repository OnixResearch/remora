## Why

Changebot can now execute an operator-provided Aspen Patch publisher command, but operators still need a concrete local wrapper that speaks the Changebot JSON protocol and calls Aspen's native Patch COB path. Without that wrapper, the execute seam is verified only against fixtures and every operator must rediscover the same JSON translation.

## What Changes

- Add a token-free-in-repo wrapper command that reads `AspenPatchCreateRequest` JSON on stdin.
- Invoke Aspen's native `aspen-cli patch create --json` path with repository id, title/body, and bridge-provided Aspen BLAKE3 base/head ids.
- Translate Aspen CLI JSON into `AspenPatchCreateResponse` JSON on stdout with bounded, secret-free diagnostics.
- Add a local smoke harness using a fake `aspen-cli` so CI verifies argv/stdin/stdout semantics without credentials or network.
- Document how to run Changebot `aspen-patch-execute` with the wrapper against a guarded local/disposable Aspen target.

## Non-Goals

- No live Aspen cluster mutation in CI.
- No token lookup, token printing, or credential file management in Changebot.
- No local Git SHA-1 to Aspen BLAKE3 inference; mapping evidence remains bridge-provided input.
- No Aspen Review COB comment/approval mapping.

## Verification

- Strict OpenSpec validation.
- Wrapper smoke test with fake Aspen CLI proving argv translation and response conversion.
- Existing Aspen Patch CLI tests remain green.
- Nix check wires the smoke harness for repo-level confidence.
