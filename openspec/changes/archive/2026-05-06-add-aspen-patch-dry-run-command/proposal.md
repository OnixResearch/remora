## Why

Changebot now has a native Aspen provider shell, but operators still lack a token-free CLI smoke that proves an Aspen Patch COB publication request can be built from neutral ChangeRequest data and explicit Git SHA-1 -> Aspen BLAKE3 mapping evidence.

## What Changes

- Add a bounded `aspen-patch-dry-run` command that reads an Aspen publication input JSON and uses the recording Aspen publisher seam.
- Persist request/result artifacts for operator review without touching an Aspen daemon or requiring credentials.
- Add docs, sample input, tests, and a Nix check so the Aspen path stays dogfoodable.

## Impact

- **CLI:** new dry-run-only Aspen Patch command.
- **Docs/examples:** copyable token-free sample input and command.
- **Testing:** focused CLI tests, live binary smoke, strict OpenSpec validation, and optional Nix check.
