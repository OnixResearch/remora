# Aspen Patch execute wrapper

`changebot aspen-patch-execute` can call a local publisher command. The repo ships `scripts/aspen-cli-patch-publisher.py`, a thin wrapper that reads Changebot's `AspenPatchCreateRequest` JSON on stdin and calls Aspen's native Patch COB CLI path:

```bash
aspen-cli --json --quiet patch create \
  --repo "$repository_id" \
  --title "$title" \
  --description "$body" \
  --base "$base_aspen_blake3" \
  --head "$head_aspen_blake3"
```

The wrapper returns `AspenPatchCreateResponse` JSON on stdout:

```json
{
  "patch_id": "...",
  "handle": "aspen://REPOSITORY_ID/patches/PATCH_ID",
  "diagnostic": "created by aspen-cli patch create"
}
```

## Guarded local run

Use a local or disposable Aspen target first. Keep credentials in Aspen's normal environment/config; do not put token or ticket values into Changebot inputs, docs, reports, or shell history.

```bash
export ASPEN_CLI=/path/to/aspen-cli
export ASPEN_TICKET="[REDACTED]"
export ASPEN_TOKEN="[REDACTED]"

changebot aspen-patch-execute \
  --input docs/examples/aspen-patch-dry-run-input.json \
  --publisher-command scripts/aspen-cli-patch-publisher.py \
  --output-dir /tmp/changebot-aspen-patch
```

The Changebot input must already contain bridge-provided Git SHA-1 to Aspen BLAKE3 mapping evidence. The wrapper uses `base_aspen_blake3` and `head_aspen_blake3` directly for the Patch COB base/head and never computes mappings locally.

## Token-free smoke test

CI uses a fake `aspen-cli` so the command contract is verified without network access or credentials:

```bash
cargo build --bin changebot
scripts/check-aspen-cli-patch-publisher.sh
```

This smoke test proves:

- Changebot invokes the wrapper through `aspen-patch-execute`.
- The wrapper invokes `aspen-cli --json --quiet patch create` with the expected Aspen BLAKE3 ids.
- The wrapper converts Aspen CLI JSON into Changebot's response JSON.
- Generated reports do not contain credential marker strings.
