## Phase 1: Chain receipt

- [x] [serial] Define a bounded dashboard-contract-chain receipt shape with role, schema/version, authority, artifact path, and status fields.
- [x] [depends:receipt-shape] Compose existing review-product dashboard and Nickel pipeline checks into one token-free dogfood flow.

## Phase 2: Check/docs

- [x] [parallel] Add script or Nix check coverage for the chain flow and negative drift behavior where practical.
- [x] [parallel] Document the chain as operator/release evidence and explicitly exclude live provider dogfooding.
- [x] [depends:verification] Run the chain check, existing source checks, OpenSpec validation, and diff checks.
