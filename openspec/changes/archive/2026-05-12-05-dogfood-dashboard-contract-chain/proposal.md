## Why

Recent slices added multiple dashboard-facing contract and discovery rails: review-product template/summary, dashboard discovery, pipeline Nickel-only authority, and prospective pipeline contract discovery. A compact dogfood chain would prove these pieces still join under a real saved Changebot fixture rather than only isolated unit checks.

## What Changes

- **Integrated dogfood**: Add or extend a token-free script/check that runs the saved Changebot review/dashboard fixture plus pipeline contract validation and summarizes the joined contract evidence.
- **Evidence artifact**: Write a bounded dashboard-contract-chain receipt for operator review.
- **Docs**: Document the chain as release/operator evidence, not as live provider dogfooding.

## Capabilities

### Modified Capabilities
- `code-review`: Review-product dashboard discovery remains verifiable from saved fixture artifacts.
- `hermes-orchestration`: Pipeline and review-product contract rails can be exercised together without credentials.

## Impact

- **Files**: `scripts/`, `docs/examples/`, `flake.nix` if exposed as a check, docs.
- **APIs**: Optional new check artifact, no runtime mutation.
- **Dependencies**: Existing Nickel/Python/Changebot tooling.
- **Testing**: Script smoke and optional Nix check.
