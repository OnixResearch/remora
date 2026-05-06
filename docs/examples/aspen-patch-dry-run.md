# Aspen Patch dry-run

`aspen-patch-dry-run` is the token-free smoke for Changebot's native Aspen provider path. It validates an Aspen repository, a neutral ChangeRequest draft, and explicit Git SHA-1 to Aspen BLAKE3 mapping evidence, then records the Aspen Patch request that would be sent to a real publisher.

The command does not contact an Aspen daemon, does not read tokens, and does not infer object mappings.

```sh
changebot aspen-patch-dry-run   --input docs/examples/aspen-patch-dry-run-input.json   --output-dir /tmp/changebot-aspen-patch-dry-run
```

Artifacts:

- `aspen-patch-request.json` — bounded native Patch creation request.
- `aspen-patch-result.json` — neutral draft ChangeRequest result with an `aspen://...` handle.

Use this lane before live Aspen integration work so mapping evidence and provider-family validation stay pinned without credentials.
