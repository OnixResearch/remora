## Context

The existing Nickel-only pattern uses a Nickel manifest as the human-authored authority and Rust as the runtime DTO writer/validator. Review-product and pipeline already have discovery commands; remaining dashboard artifacts need a compact catalog for dashboards/cron.

## Decisions

### 1. Dashboard catalog is Nickel-authored

**Choice:** Add `config/changebot/dashboard-contracts.ncl` with `manifest.contract_authority` and bounded `dashboard_contracts` entries.
**Rationale:** Keeps operator-mergeable external contract policy in Nickel without adding parallel schemas.
**Alternative rejected:** Generate JSON Schema exports from Rust; rejected because the user selected Nickel-only contracts.

### 2. CLI discovery receipt mirrors existing surfaces

**Choice:** Add `changebot dashboard contracts` as a read-only receipt with manifest path, export command, entry count, and contract authority.
**Rationale:** Dashboards can discover the authority and catalog without hardcoded repo paths.

### 3. Check script enforces absence of JSON Schema contracts

**Choice:** Add a Nix-backed shell check that typechecks/exports Nickel, runs CLI discovery, compares authority/counts, and scans source for forbidden dashboard JSON Schema contract files.
**Rationale:** Prevents drift and parallel contract exports.

## Risks / Trade-offs

- Catalog entries can become stale if new dashboard artifacts are added without updating Nickel. Mitigation: check script and docs make the catalog the authoritative external surface.
- Runtime artifacts remain Rust-owned; Nickel declares external dashboard contract metadata only.
